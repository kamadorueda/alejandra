//! The formatting of a document, as `TextEdit`s of the protocol.
//! Pure functions.

use serde_json::json;
use serde_json::Value;

use super::position::text_edit;

pub(super) fn formatting(uri: &str, text: &str) -> Result<Value, String> {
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
