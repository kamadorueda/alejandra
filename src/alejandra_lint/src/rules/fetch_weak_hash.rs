//! `fetch-weak-hash`: a fetcher pinned with md5 or sha1.

use rowan::ast::AstNode;

use super::fetchers::is_fake_hash;
use super::fetchers::plain_string;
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
        // A placeholder is reported by `fetch-fake-hash`
        if is_fake_hash(&value) {
            continue;
        }
        let Some(text) = plain_string(&value) else { continue };
        let weak = matches!(*name, "md5" | "sha1")
            || text.starts_with("md5-")
            || text.starts_with("sha1-");
        // `md5` and `sha1` are weak, but the empty text is a
        // placeholder and was reported
        if weak && !text.is_empty() {
            diagnostics.push(diagnostic(
                "fetch-weak-hash",
                value.syntax().text_range(),
                format!(
                    "`{}` is pinned with a weak hash (md5 or sha1), use \
                     sha256 or sha512",
                    call.name
                ),
                None,
            ));
        }
    }
    diagnostics
}
