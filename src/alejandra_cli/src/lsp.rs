//! `alejandra lsp`: a Language Server Protocol server over stdio.

use std::collections::HashMap;
use std::io::BufRead;
use std::io::Write;

use serde_json::json;
use serde_json::Value;

/// Converts a byte offset into a zero-based (line, character) position,
/// where the character counts UTF-16 code units, as the protocol wants.
fn offset_to_position(text: &str, offset: usize) -> (usize, usize) {
    let offset = offset.min(text.len());
    let before = &text[..offset];
    let line = before.matches('\n').count();
    let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
    let character = before[line_start..].encode_utf16().count();
    (line, character)
}

/// Converts a zero-based (line, character) position, with UTF-16 characters,
/// into a byte offset. Positions past the end of a line or of the text are
/// clamped, as the protocol asks.
fn position_to_offset(text: &str, line: usize, character: usize) -> usize {
    let mut line_start = 0;
    for _ in 0..line {
        match text[line_start..].find('\n') {
            Some(newline) => line_start += newline + 1,
            None => return text.len(),
        }
    }
    let line_end =
        text[line_start..].find('\n').map_or(text.len(), |n| line_start + n);
    let mut units = 0;
    for (index, c) in text[line_start..line_end].char_indices() {
        if units >= character {
            return line_start + index;
        }
        units += c.len_utf16();
    }
    line_end
}

fn position(text: &str, offset: usize) -> Value {
    let (line, character) = offset_to_position(text, offset);
    json!({ "line": line, "character": character })
}

fn range(text: &str, start: usize, end: usize) -> Value {
    json!({ "start": position(text, start), "end": position(text, end) })
}

fn text_edit(text: &str, start: usize, end: usize, new_text: &str) -> Value {
    json!({ "range": range(text, start, end), "newText": new_text })
}

fn diagnostics(text: &str) -> Vec<Value> {
    // A file that does not parse has no diagnostics; the editor already
    // shows the syntax errors.
    alejandra_lint::lint(text)
        .unwrap_or_default()
        .iter()
        .map(|d| {
            json!({
                "range": range(text, d.start, d.end),
                "severity": 2,
                "code": d.rule,
                "source": "alejandra",
                "message": d.message,
            })
        })
        .collect()
}

fn code_actions(uri: &str, text: &str, params: &Value) -> Vec<Value> {
    let get = |pointer: &str| {
        params.pointer(pointer).and_then(Value::as_u64).map(|n| n as usize)
    };
    let (Some(sl), Some(sc), Some(el), Some(ec)) = (
        get("/range/start/line"),
        get("/range/start/character"),
        get("/range/end/line"),
        get("/range/end/character"),
    ) else {
        return Vec::new();
    };
    let start = position_to_offset(text, sl, sc);
    let end = position_to_offset(text, el, ec);

    alejandra_lint::lint(text)
        .unwrap_or_default()
        .iter()
        .filter(|d| d.start <= end && start <= d.end.max(d.start))
        .filter_map(|d| {
            let edits: Vec<Value> = d
                .fix
                .as_ref()?
                .iter()
                .map(|e| text_edit(text, e.start, e.end, &e.text))
                .collect();
            Some(json!({
                "title": format!("Fix `{}`: {}", d.rule, d.message),
                "kind": "quickfix",
                "diagnostics": [{
                    "range": range(text, d.start, d.end),
                    "severity": 2,
                    "code": d.rule,
                    "source": "alejandra",
                    "message": d.message,
                }],
                "edit": { "changes": { uri: edits } },
            }))
        })
        .collect()
}

fn formatting(uri: &str, text: &str) -> Result<Value, String> {
    let (status, formatted) = alejandra::format::in_memory(
        uri.to_string(),
        text.to_string(),
        alejandra::config::Config::default(),
    );
    match status {
        alejandra::format::Status::Error(error) => Err(error),
        _ if formatted == text => Ok(json!([])),
        _ => Ok(json!([text_edit(text, 0, text.len(), &formatted)])),
    }
}

fn read_message(input: &mut impl BufRead) -> Option<Value> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse::<usize>().ok();
            }
        }
    }
    let mut body = vec![0; length?];
    input.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

fn write_message(output: &mut impl Write, message: &Value) {
    let body = message.to_string();
    let _ = write!(output, "Content-Length: {}\r\n\r\n{body}", body.len());
    let _ = output.flush();
}

fn respond(output: &mut impl Write, id: &Value, result: Value) {
    write_message(output, &json!({"jsonrpc":"2.0","id":id,"result":result}));
}

fn respond_error(
    output: &mut impl Write,
    id: &Value,
    code: i64,
    message: &str,
) {
    write_message(
        output,
        &json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": message },
        }),
    );
}

fn publish(
    output: &mut impl Write,
    uri: &str,
    version: Option<i64>,
    text: &str,
) {
    write_message(
        output,
        &json!({
            "jsonrpc": "2.0",
            "method": "textDocument/publishDiagnostics",
            "params": {
                "uri": uri,
                "version": version,
                "diagnostics": diagnostics(text),
            },
        }),
    );
}

/// Runs the server until `exit`. Returns the process exit code.
fn run(input: &mut impl BufRead, output: &mut impl Write) -> i32 {
    let mut documents: HashMap<String, String> = HashMap::new();
    let mut shutdown = false;

    while let Some(message) = read_message(input) {
        let method = message.get("method").and_then(Value::as_str);
        let params = message.get("params").unwrap_or(&Value::Null);
        let id = message.get("id");
        let uri = params
            .pointer("/textDocument/uri")
            .and_then(Value::as_str)
            .unwrap_or_default();

        let Some(method) = method else { continue };

        let Some(id) = id else {
            // Notifications
            match method {
                "textDocument/didOpen" => {
                    let text = params
                        .pointer("/textDocument/text")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let version = params
                        .pointer("/textDocument/version")
                        .and_then(Value::as_i64);
                    documents.insert(uri.to_string(), text.to_string());
                    publish(output, uri, version, text);
                }
                "textDocument/didChange" => {
                    // Full sync: the last change holds the whole text.
                    let text = params
                        .get("contentChanges")
                        .and_then(Value::as_array)
                        .and_then(|changes| changes.last())
                        .and_then(|change| change.get("text"))
                        .and_then(Value::as_str);
                    if let Some(text) = text {
                        let version = params
                            .pointer("/textDocument/version")
                            .and_then(Value::as_i64);
                        documents.insert(uri.to_string(), text.to_string());
                        publish(output, uri, version, text);
                    }
                }
                "textDocument/didClose" => {
                    documents.remove(uri);
                    publish(output, uri, None, "");
                }
                "exit" => return if shutdown { 0 } else { 1 },
                _ => {}
            }
            continue;
        };

        match method {
            "initialize" => respond(
                output,
                id,
                json!({
                    "capabilities": {
                        "textDocumentSync": { "openClose": true, "change": 1 },
                        "codeActionProvider": {
                            "codeActionKinds": ["quickfix"],
                        },
                        "documentFormattingProvider": true,
                    },
                    "serverInfo": {
                        "name": "alejandra",
                        "version": env!("CARGO_PKG_VERSION"),
                    },
                }),
            ),
            "shutdown" => {
                shutdown = true;
                respond(output, id, Value::Null);
            }
            "textDocument/codeAction" => {
                let actions = documents
                    .get(uri)
                    .map(|text| code_actions(uri, text, params))
                    .unwrap_or_default();
                respond(output, id, Value::Array(actions));
            }
            "textDocument/formatting" => match documents.get(uri) {
                None => respond(output, id, Value::Null),
                Some(text) => match formatting(uri, text) {
                    Ok(edits) => respond(output, id, edits),
                    Err(error) => respond_error(output, id, -32803, &error),
                },
            },
            _ => respond_error(output, id, -32601, "Method not found"),
        }
    }

    // The client went away without `exit`.
    1
}

pub(crate) fn main() -> ! {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let code = run(&mut stdin.lock(), &mut stdout.lock());
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_positions() {
        let text = "ab\ncd\n";
        assert_eq!(offset_to_position(text, 0), (0, 0));
        assert_eq!(offset_to_position(text, 4), (1, 1));
        assert_eq!(offset_to_position(text, 6), (2, 0));
        assert_eq!(position_to_offset(text, 1, 1), 4);
        assert_eq!(position_to_offset(text, 9, 0), text.len());
        assert_eq!(position_to_offset(text, 0, 99), 2);
    }

    #[test]
    fn non_ascii_positions_count_utf16_units() {
        // é is 2 bytes / 1 unit, 😀 is 4 bytes / 2 units
        let text = "x\n\"é😀\" y\n";
        let y = text.find('y').unwrap();
        assert_eq!(offset_to_position(text, y), (1, 6));
        assert_eq!(position_to_offset(text, 1, 6), y);
        // Inside the surrogate pair: rounds to the next character
        assert_eq!(position_to_offset(text, 1, 3), text.find('"').unwrap() + 7);
        let emoji = text.find('😀').unwrap();
        assert_eq!(offset_to_position(text, emoji), (1, 2));
    }
}
