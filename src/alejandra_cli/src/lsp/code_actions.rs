//! The fixes of the problems that touch a range, as `CodeAction`s of the
//! protocol. Pure functions.

use serde_json::json;
use serde_json::Value;

use super::diagnostics::diagnostic;
use super::position::position_to_offset;
use super::position::text_edit;

pub(super) fn code_actions(
    uri: &str,
    text: &str,
    params: &Value,
) -> Vec<Value> {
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
                "diagnostics": [diagnostic(text, d)],
                "edit": { "changes": { uri: edits } },
            }))
        })
        .collect()
}
