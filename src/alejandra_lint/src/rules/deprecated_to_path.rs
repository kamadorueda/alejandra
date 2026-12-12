//! `deprecated-to-path`: `builtins.toPath` is deprecated.

use rnix::ast;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;
use crate::scope;

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(select) = ast::Select::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(ast::Expr::Ident(ident)) = select.expr() else {
        return Vec::new();
    };
    if ident.ident_token().is_none_or(|token| token.text() != "builtins") {
        return Vec::new();
    }
    let Some(attrpath) = select.attrpath() else { return Vec::new() };
    let Some(first) = attrpath.attrs().next() else { return Vec::new() };
    if scope::static_name(&first).is_some_and(|(name, _)| name == "toPath") {
        return vec![diagnostic(
            "deprecated-to-path",
            first.syntax().text_range(),
            "`builtins.toPath` is deprecated".to_string(),
            None,
        )];
    }
    Vec::new()
}
