use std::io::BufRead as _;
use std::io::BufReader;
use std::io::Read as _;
use std::io::Write as _;
use std::process::ChildStdin;
use std::process::ChildStdout;
use std::process::Command;
use std::process::Stdio;

use serde_json::json;
use serde_json::Value;

fn send(stdin: &mut ChildStdin, message: Value) {
    let body = message.to_string();
    write!(stdin, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
    stdin.flush().unwrap();
}

fn receive(stdout: &mut BufReader<ChildStdout>) -> Value {
    let mut length = 0;
    loop {
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some(value) = line.strip_prefix("Content-Length: ") {
            length = value.parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    stdout.read_exact(&mut body).unwrap();
    serde_json::from_slice(&body).unwrap()
}

#[test]
fn diagnostics_code_actions_and_shutdown() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_alejandra"))
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let uri = "file:///test.nix";

    send(
        &mut stdin,
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
    );
    let response = receive(&mut stdout);
    assert_eq!(response["id"], 1);
    assert_eq!(
        response["result"]["capabilities"]["textDocumentSync"]["change"],
        1
    );
    send(
        &mut stdin,
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
    );

    send(
        &mut stdin,
        json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
            "textDocument":{"uri":uri,"languageId":"nix","version":1,
                "text":"let a = 1; in 2"}}}),
    );
    let published = receive(&mut stdout);
    assert_eq!(published["method"], "textDocument/publishDiagnostics");
    assert!(published.to_string().contains("unused-binding"));
    assert_eq!(published["params"]["diagnostics"][0]["source"], "alejandra");

    send(
        &mut stdin,
        json!({"jsonrpc":"2.0","id":2,"method":"textDocument/codeAction","params":{
            "textDocument":{"uri":uri},
            "range":{"start":{"line":0,"character":4},"end":{"line":0,"character":5}},
            "context":{"diagnostics":[]}}}),
    );
    let actions = receive(&mut stdout);
    assert_eq!(actions["id"], 2);
    let edits = &actions["result"][0]["edit"]["changes"][uri];
    assert!(!edits.as_array().unwrap().is_empty());

    send(
        &mut stdin,
        json!({"jsonrpc":"2.0","id":3,"method":"textDocument/formatting","params":{
            "textDocument":{"uri":uri},"options":{"tabSize":2,"insertSpaces":true}}}),
    );
    let formatted = receive(&mut stdout);
    assert!(formatted["result"][0]["newText"]
        .as_str()
        .unwrap()
        .contains("let"));

    send(&mut stdin, json!({"jsonrpc":"2.0","id":4,"method":"foo/bar"}));
    assert_eq!(receive(&mut stdout)["error"]["code"], -32601);

    send(&mut stdin, json!({"jsonrpc":"2.0","id":5,"method":"shutdown"}));
    assert_eq!(receive(&mut stdout)["id"], 5);
    send(&mut stdin, json!({"jsonrpc":"2.0","method":"exit"}));
    assert_eq!(child.wait().unwrap().code(), Some(0));
}
