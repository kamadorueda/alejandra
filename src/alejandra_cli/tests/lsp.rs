//! Each `tests/inputs_lsp/<case>.json` is a list of messages that a client
//! sends to `alejandra lsp`. The messages that the server sends back, and
//! its exit code, are recorded in `tests/output_lsp.txt`
//! (update with `UPDATE=1`).

use std::io::BufRead as _;
use std::io::BufReader;
use std::io::Read as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;

use pretty_assertions::assert_eq;
use serde_json::Value;

fn frame(message: &Value) -> String {
    let body = message.to_string();
    format!("Content-Length: {}\r\n\r\n{body}", body.len())
}

/// The messages in `output`, with the framing removed.
fn unframe(output: &[u8]) -> Vec<Value> {
    let mut reader = BufReader::new(output);
    let mut messages = Vec::new();
    loop {
        let mut length = 0;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap() == 0 {
                return messages;
            }
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            if let Some(value) = line.strip_prefix("Content-Length: ") {
                length = value.parse().unwrap();
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        messages.push(serde_json::from_slice(&body).unwrap());
    }
}

#[test]
fn cases() {
    let should_update = std::env::var("UPDATE").is_ok();

    let inputs_path = PathBuf::new().join("tests").join("inputs_lsp");
    let output_path = PathBuf::new().join("tests").join("output_lsp.txt");

    let mut inputs: Vec<PathBuf> = std::fs::read_dir(&inputs_path)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    inputs.sort();

    let mut output_got = String::new();

    for input in inputs {
        let name = input.file_name().unwrap().to_str().unwrap();
        output_got.push_str("===\n");
        output_got.push_str(&format!("input: {name}\n"));

        let messages: Vec<Value> =
            serde_json::from_str(&std::fs::read_to_string(&input).unwrap())
                .unwrap();
        let stdin_data: String = messages.iter().map(frame).collect();

        let mut child = Command::new(env!("CARGO_BIN_EXE_alejandra"))
            .env("ALEJANDRA_NO_TELEMETRY", "1")
            .arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("command failed");

        // The server can exit before it reads everything (after `exit`)
        let mut stdin = child.stdin.take().unwrap();
        let writer = std::thread::spawn(move || {
            let _ = stdin.write_all(stdin_data.as_bytes());
        });
        let output = child.wait_with_output().expect("child command failed");
        writer.join().unwrap();

        for message in unframe(&output.stdout) {
            output_got.push_str(&format!(
                "message:\n{}\n",
                serde_json::to_string_pretty(&message)
                    .unwrap()
                    .lines()
                    .map(|line| format!("  {line}\n"))
                    .collect::<String>()
                    .trim_end()
            ));
        }

        let stderr = String::from_utf8(output.stderr).expect("invalid utf-8");
        if !stderr.is_empty() {
            output_got.push_str(&format!("stderr:\n{stderr}\n"));
        }

        output_got
            .push_str(&format!("exit code: {:?}\n", output.status.code()));
    }

    if should_update {
        std::fs::File::create(&output_path)
            .unwrap()
            .write_all(output_got.as_bytes())
            .unwrap();
    }

    let output_expected = std::fs::read_to_string(&output_path).unwrap();

    assert_eq!(output_expected, output_got);
}
