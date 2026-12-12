//! The lint problems of a document, as `Diagnostic`s of the protocol.
//! Pure functions.

use serde_json::json;
use serde_json::Value;

use super::position::range;

/// One problem as a `Diagnostic` of the protocol.
pub(super) fn diagnostic(
    text: &str,
    problem: &alejandra_lint::Diagnostic,
) -> Value {
    json!({
        "range": range(text, problem.start, problem.end),
        "severity": 2,
        "code": problem.rule,
        "source": "alejandra",
        "message": problem.message,
    })
}

pub(super) fn diagnostics(text: &str) -> Vec<Value> {
    // A file that does not parse has no diagnostics; the editor already
    // shows the syntax errors.
    alejandra_lint::lint(text)
        .unwrap_or_default()
        .iter()
        .map(|problem| diagnostic(text, problem))
        .collect()
}
