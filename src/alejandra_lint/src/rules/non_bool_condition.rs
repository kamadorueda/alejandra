//! `non-bool-condition`: a string, number, path, list, set or function that
//! is written where Nix needs a boolean (`if "false" then`). Nix stops with a
//! type error.

use rnix::ast;
use rnix::ast::BinOpKind;
use rnix::ast::UnaryOpKind;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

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

/// The type of an expression that is never a boolean, when the code shows it.
fn type_name(expr: &ast::Expr) -> Option<&'static str> {
    Some(match expr {
        ast::Expr::Str(_) => "a string",
        ast::Expr::PathAbs(_)
        | ast::Expr::PathRel(_)
        | ast::Expr::PathHome(_)
        | ast::Expr::PathSearch(_) => "a path",
        ast::Expr::List(_) => "a list",
        ast::Expr::AttrSet(_) => "a set",
        ast::Expr::Lambda(_) => "a function",
        ast::Expr::Literal(literal) => match literal.kind() {
            ast::LiteralKind::Integer(_) => "a number",
            ast::LiteralKind::Float(_) => "a number",
            ast::LiteralKind::Uri(_) => "a string",
        },
        _ => return None,
    })
}

fn check_condition(expr: Option<ast::Expr>) -> Vec<Diagnostic> {
    let Some(expr) = expr else { return Vec::new() };
    let expr = peel(expr);
    match type_name(&expr) {
        Some(name) => vec![diagnostic(
            "non-bool-condition",
            expr.syntax().text_range(),
            format!("this is {name}, but Nix needs a boolean here"),
            None,
        )],
        None => Vec::new(),
    }
}

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    match node.kind() {
        SyntaxKind::NODE_IF_ELSE => ast::IfElse::cast(node.clone())
            .map_or_else(Vec::new, |if_else| {
                check_condition(if_else.condition())
            }),
        SyntaxKind::NODE_ASSERT => ast::Assert::cast(node.clone())
            .map_or_else(Vec::new, |assert| {
                check_condition(assert.condition())
            }),
        SyntaxKind::NODE_UNARY_OP => {
            let Some(unary) = ast::UnaryOp::cast(node.clone()) else {
                return Vec::new();
            };
            if unary.operator() == Some(UnaryOpKind::Invert) {
                check_condition(unary.expr())
            } else {
                Vec::new()
            }
        }
        SyntaxKind::NODE_BIN_OP => {
            let Some(binary) = ast::BinOp::cast(node.clone()) else {
                return Vec::new();
            };
            if matches!(
                binary.operator(),
                Some(BinOpKind::And | BinOpKind::Or | BinOpKind::Implication)
            ) {
                let mut found = check_condition(binary.lhs());
                found.extend(check_condition(binary.rhs()));
                found
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}
