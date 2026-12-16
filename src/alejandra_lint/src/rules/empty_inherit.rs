//! `empty-inherit`: `inherit;` defines nothing.

use rnix::ast;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::edits::remove_statement;
use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

pub(super) fn check(source: &str, node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(inherit) = ast::Inherit::cast(node.clone()) else {
        return Vec::new();
    };
    if inherit.attrs().next().is_some() {
        return Vec::new();
    }
    let range = inherit
        .inherit_token()
        .map_or(node.text_range(), |token| token.text_range());
    vec![diagnostic(
        "empty-inherit",
        range,
        "this `inherit` has no names, so it defines nothing".to_string(),
        remove_statement(source, node),
    )]
}
