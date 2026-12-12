//! The JSON-RPC messages that the server sends. Pure functions.

use serde_json::json;
use serde_json::Value;

use super::diagnostics::diagnostics;

pub(super) fn response(id: &Value, result: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":result})
}

pub(super) fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message },
    })
}

/// The answer to `initialize`: what the server can do.
pub(super) fn initialize_result() -> Value {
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
    })
}

/// The problems of a document, for the editor to show.
pub(super) fn publish_diagnostics(
    uri: &str,
    version: Option<i64>,
    text: &str,
) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "textDocument/publishDiagnostics",
        "params": {
            "uri": uri,
            "version": version,
            "diagnostics": diagnostics(text),
        },
    })
}
