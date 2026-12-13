//! `double-negation`: `!!x` is `x`.

use rnix::ast;
use rnix::ast::UnaryOpKind;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(unary) = ast::UnaryOp::cast(node.clone()) else {
        return Vec::new();
    };
    if unary.operator() != Some(UnaryOpKind::Invert) {
        return Vec::new();
    }
    // `!!!x` is one problem, at its first `!`
    let mut parent = node.parent();
    while parent
        .as_ref()
        .is_some_and(|parent| parent.kind() == SyntaxKind::NODE_PAREN)
    {
        parent = parent.and_then(|parent| parent.parent());
    }
    if parent
        .and_then(ast::UnaryOp::cast)
        .is_some_and(|parent| parent.operator() == Some(UnaryOpKind::Invert))
    {
        return Vec::new();
    }
    let Some(inner) = unary.expr() else { return Vec::new() };
    let Some(ast::Expr::UnaryOp(inner)) = Some(peel(inner)) else {
        return Vec::new();
    };
    if inner.operator() != Some(UnaryOpKind::Invert) {
        return Vec::new();
    }
    vec![diagnostic(
        "double-negation",
        node.text_range(),
        "`!!x` is `x`, remove both `!`".to_string(),
        None,
    )]
}

/// `(x)` is `x`
fn peel(expr: ast::Expr) -> ast::Expr {
    match expr {
        ast::Expr::Paren(paren) => match paren.expr() {
            Some(inner) => peel(inner),
            None => ast::Expr::Paren(paren),
        },
        other => other,
    }
}
