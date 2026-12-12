//! The state of the server (the open documents) and the dispatch of the
//! requests and notifications. I/O.

use std::collections::HashMap;
use std::io::BufRead;
use std::io::Write;

use serde_json::Value;

use super::code_actions::code_actions;
use super::formatting::formatting;
use super::messages;
use super::transport::read_message;
use super::transport::write_message;

fn publish(
    output: &mut impl Write,
    uri: &str,
    version: Option<i64>,
    text: &str,
) {
    write_message(output, &messages::publish_diagnostics(uri, version, text));
}

/// Runs the server until `exit`. Returns the process exit code.
pub(super) fn run(input: &mut impl BufRead, output: &mut impl Write) -> i32 {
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

        let reply = match method {
            "initialize" => {
                messages::response(id, messages::initialize_result())
            }
            "shutdown" => {
                shutdown = true;
                messages::response(id, Value::Null)
            }
            "textDocument/codeAction" => {
                let actions = documents
                    .get(uri)
                    .map(|text| code_actions(uri, text, params))
                    .unwrap_or_default();
                messages::response(id, Value::Array(actions))
            }
            "textDocument/formatting" => match documents.get(uri) {
                None => messages::response(id, Value::Null),
                Some(text) => match formatting(uri, text) {
                    Ok(edits) => messages::response(id, edits),
                    Err(error) => messages::error(id, -32803, &error),
                },
            },
            _ => messages::error(id, -32601, "Method not found"),
        };
        write_message(output, &reply);
    }

    // The client went away without `exit`.
    1
}
