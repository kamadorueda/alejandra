//! `fetch-fake-hash`: a fetcher with a placeholder hash does not pin the
//! download.

use rowan::ast::AstNode;

use super::fetchers::is_fake_hash;
use super::fetchers::set_attribute;
use super::fetchers::Call;
use super::fetchers::HASH_ATTRIBUTES;
use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

pub(super) fn check(call: &Call) -> Vec<Diagnostic> {
    let Some(set) = &call.set else { return Vec::new() };

    let mut diagnostics = Vec::new();
    for name in HASH_ATTRIBUTES {
        let Some(value) = set_attribute(set, name) else { continue };
        if is_fake_hash(&value) {
            diagnostics.push(diagnostic(
                "fetch-fake-hash",
                value.syntax().text_range(),
                format!(
                    "`{name}` of `{}` is a placeholder, the download is not \
                     pinned",
                    call.name
                ),
                None,
            ));
        }
    }
    diagnostics
}
