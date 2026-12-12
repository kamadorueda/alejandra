//! The rules.
//!
//! A rule is in this directory only if it flags a real issue at least 95% of
//! the time. See `docs/linter.md`.
//!
//! One file per rule, or per group of rules that read the same thing (the
//! `fetch_*` rules read a call with `fetchers.rs`). A rule is a pure
//! function: it reads the syntax tree (and the source, and the scope
//! analysis) and returns diagnostics. The other files have what the rules
//! share: `comments.rs`, `edits.rs`, `fetchers.rs`, `report.rs`.

mod comments;
mod deprecated_to_path;
mod duplicate_attribute;
mod edits;
mod empty_let_in;
mod fetch_fake_hash;
mod fetch_git_no_rev;
mod fetch_no_hash;
mod fetch_weak_hash;
mod fetchers;
mod legacy_let;
mod report;
mod undefined_variable;
mod unquoted_uri;
mod unused_argument;
mod unused_binding;

use rnix::SyntaxKind;
use rnix::SyntaxNode;

use crate::diagnostic::Diagnostic;
use crate::scope;

/// The names of all the rules.
pub const RULES: &[&str] = &[
    "unused-binding",
    "unused-argument",
    "undefined-variable",
    "duplicate-attribute",
    "empty-let-in",
    "unquoted-uri",
    "legacy-let",
    "deprecated-to-path",
    "fetch-fake-hash",
    "fetch-weak-hash",
    "fetch-no-hash",
    "fetch-git-no-rev",
];

pub(crate) fn run(root: &SyntaxNode) -> Vec<Diagnostic> {
    let source = root.to_string();
    let analysis = scope::analyze(root);

    let mut diagnostics = Vec::new();
    if !comments::is_generated(&source) {
        diagnostics.extend(unused_binding::check(&source, &analysis));
        diagnostics.extend(unused_argument::check(&source, &analysis));
    }
    diagnostics.extend(undefined_variable::check(&analysis));

    for node in root.descendants() {
        match node.kind() {
            SyntaxKind::NODE_ATTR_SET
            | SyntaxKind::NODE_LET_IN
            | SyntaxKind::NODE_LEGACY_LET => {
                diagnostics.extend(duplicate_attribute::check(&node));
            }
            _ => {}
        }
        match node.kind() {
            SyntaxKind::NODE_LET_IN => {
                diagnostics.extend(empty_let_in::check(&node));
            }
            SyntaxKind::NODE_LITERAL => {
                diagnostics.extend(unquoted_uri::check(&node));
            }
            SyntaxKind::NODE_LEGACY_LET => {
                diagnostics.extend(legacy_let::check(&node));
            }
            SyntaxKind::NODE_SELECT => {
                diagnostics.extend(deprecated_to_path::check(&node));
            }
            SyntaxKind::NODE_APPLY => {
                if let Some(call) = fetchers::Call::parse(&node, &analysis) {
                    diagnostics.extend(fetch_fake_hash::check(&call));
                    diagnostics.extend(fetch_weak_hash::check(&call));
                    diagnostics.extend(fetch_no_hash::check(&call));
                    diagnostics.extend(fetch_git_no_rev::check(&call));
                }
            }
            _ => {}
        }
    }

    diagnostics
}
