//! Builds the diagnostics that the rules return.

use rnix::TextRange;

use crate::diagnostic::Diagnostic;
use crate::diagnostic::Edit;

/// The byte offsets of a range.
pub(super) fn span(range: TextRange) -> (usize, usize) {
    (usize::from(range.start()), usize::from(range.end()))
}

pub(super) fn diagnostic(
    rule: &'static str,
    range: TextRange,
    message: String,
    fix: Option<Vec<Edit>>,
) -> Diagnostic {
    let (start, end) = span(range);
    Diagnostic { rule, message, start, end, fix }
}
