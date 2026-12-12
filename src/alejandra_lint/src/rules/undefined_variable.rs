//! `undefined-variable`: a name that nothing defines.

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;
use crate::scope;

pub(super) fn check(analysis: &scope::Analysis) -> Vec<Diagnostic> {
    analysis
        .undefined
        .iter()
        .map(|(name, range)| {
            diagnostic(
                "undefined-variable",
                *range,
                format!("`{name}` is not defined"),
                None,
            )
        })
        .collect()
}
