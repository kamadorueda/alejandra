//! The rules.
//!
//! A rule is in this directory only if it flags a real issue at least 95% of
//! the time. See `LINT.md`.
//!
//! One file per rule, or per group of rules that read the same thing (the
//! `fetch_*` rules read a call with `fetchers.rs`). A rule is a pure
//! function: it reads the syntax tree (and the source, and the scope
//! analysis) and returns diagnostics. The other files have what the rules
//! share: `comments.rs`, `edits.rs`, `fetchers.rs`, `literals.rs`,
//! `report.rs`.

mod comments;
mod deprecated_is_null;
mod deprecated_to_path;
mod double_negation;
mod duplicate_argument;
mod duplicate_attribute;
mod duplicate_list_element;
mod edits;
mod empty_inherit;
mod empty_let_in;
mod fetch_fake_hash;
mod fetch_git_no_rev;
mod fetch_no_hash;
mod fetch_weak_hash;
mod fetchers;
mod identical_operands;
mod invalid_interpolation;
mod invalid_operand;
mod legacy_let;
mod literals;
mod non_bool_condition;
mod overridden_attribute;
mod recursive_binding;
mod redundant_with;
mod report;
mod unapplied_function_in_list;
mod undefined_variable;
mod unquoted_uri;
mod unused_argument;
mod unused_binding;
mod unused_with;
mod useless_rec;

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
    "unused-with",
    "useless-rec",
    "double-negation",
    "identical-operands",
    "deprecated-is-null",
    "recursive-binding",
    "duplicate-list-element",
    "empty-inherit",
    "duplicate-argument",
    "non-bool-condition",
    "redundant-with",
    "overridden-attribute",
    "unapplied-function-in-list",
    "invalid-interpolation",
    "invalid-operand",
];

pub(crate) fn run(root: &SyntaxNode) -> Vec<Diagnostic> {
    let source = root.to_string();
    let analysis = scope::analyze(root);

    let mut diagnostics = Vec::new();
    let generated = comments::is_generated(&source);
    if !generated {
        diagnostics.extend(unused_binding::check(&source, &analysis));
        diagnostics.extend(unused_argument::check(&source, &analysis));
    }
    diagnostics.extend(undefined_variable::check(&analysis));
    if !generated {
        diagnostics.extend(unused_with::check(&analysis));
    }

    for node in root.descendants() {
        // Files that a tool writes are not edited by people
        let people = !generated;
        match node.kind() {
            SyntaxKind::NODE_ATTR_SET => {
                diagnostics.extend(duplicate_attribute::check(&node));
                diagnostics.extend(recursive_binding::check(&node));
                if people {
                    diagnostics.extend(useless_rec::check(&node, &analysis));
                }
            }
            SyntaxKind::NODE_LET_IN => {
                diagnostics.extend(duplicate_attribute::check(&node));
                diagnostics.extend(recursive_binding::check(&node));
                diagnostics.extend(empty_let_in::check(&node));
            }
            SyntaxKind::NODE_LEGACY_LET => {
                diagnostics.extend(duplicate_attribute::check(&node));
                diagnostics.extend(recursive_binding::check(&node));
                diagnostics.extend(legacy_let::check(&node));
            }
            SyntaxKind::NODE_BIN_OP if people => {
                diagnostics.extend(identical_operands::check_operands(&node));
                diagnostics.extend(overridden_attribute::check(&node));
                diagnostics.extend(non_bool_condition::check(&node));
                diagnostics.extend(invalid_operand::check(&node, &analysis));
            }
            SyntaxKind::NODE_UNARY_OP if people => {
                diagnostics.extend(double_negation::check(&node));
                diagnostics.extend(non_bool_condition::check(&node));
                diagnostics.extend(invalid_operand::check(&node, &analysis));
            }
            SyntaxKind::NODE_INTERPOL | SyntaxKind::NODE_DYNAMIC => {
                diagnostics
                    .extend(invalid_interpolation::check(&node, &analysis));
            }
            SyntaxKind::NODE_IDENT if people => {
                diagnostics
                    .extend(deprecated_is_null::check_ident(&node, &analysis));
            }
            SyntaxKind::NODE_LIST if people => {
                diagnostics.extend(duplicate_list_element::check(&node));
                diagnostics.extend(unapplied_function_in_list::check(
                    &node, &analysis,
                ));
            }
            SyntaxKind::NODE_WITH if people => {
                diagnostics.extend(redundant_with::check(&node));
            }
            SyntaxKind::NODE_LAMBDA if people => {
                diagnostics.extend(duplicate_argument::check(&node));
            }
            SyntaxKind::NODE_INHERIT if people => {
                diagnostics.extend(empty_inherit::check(&source, &node));
            }
            SyntaxKind::NODE_IF_ELSE | SyntaxKind::NODE_ASSERT => {
                diagnostics.extend(non_bool_condition::check(&node));
            }
            SyntaxKind::NODE_LITERAL => {
                diagnostics.extend(unquoted_uri::check(&node));
            }
            SyntaxKind::NODE_SELECT => {
                diagnostics.extend(deprecated_to_path::check(&node));
                diagnostics.extend(deprecated_is_null::check_select(&node));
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
