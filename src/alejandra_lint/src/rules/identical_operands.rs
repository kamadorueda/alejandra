//! `identical-operands`: both sides of `a && a`, `a || a` or `a -> a` are the
//! same name. One of them is a mistake.

use rnix::ast;
use rnix::ast::BinOpKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

/// A name or a selection of names, which has no side effects.
fn is_name(expr: &ast::Expr) -> bool {
    match expr {
        ast::Expr::Ident(_) => true,
        ast::Expr::Select(select) => {
            select.default_expr().is_none()
                && select.expr().is_some_and(|inner| is_name(&inner))
        }
        _ => false,
    }
}

fn same_code(a: &ast::Expr, b: &ast::Expr) -> bool {
    a.syntax().to_string() == b.syntax().to_string()
}

pub(super) fn check_operands(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(binary) = ast::BinOp::cast(node.clone()) else {
        return Vec::new();
    };
    if !matches!(
        binary.operator(),
        Some(BinOpKind::And | BinOpKind::Or | BinOpKind::Implication)
    ) {
        return Vec::new();
    }
    let (Some(lhs), Some(rhs)) = (binary.lhs(), binary.rhs()) else {
        return Vec::new();
    };
    if is_name(&lhs) && same_code(&lhs, &rhs) {
        return vec![diagnostic(
            "identical-operands",
            node.text_range(),
            "both sides of the operator are the same, one of them is a mistake"
                .to_string(),
            None,
        )];
    }
    Vec::new()
}
