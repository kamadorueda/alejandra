//! `redundant-with`: `with a; with a; body`. The second `with` adds nothing.

use rnix::ast;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use super::report::span;
use crate::diagnostic::Diagnostic;
use crate::diagnostic::Edit;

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

/// The `with` that has `node` as its whole body, if there is one.
/// Nothing is between the two, so no name changes its meaning.
fn parent_with(node: &SyntaxNode) -> Option<ast::With> {
    let mut parent = node.parent()?;
    while parent.kind() == SyntaxKind::NODE_PAREN {
        parent = parent.parent()?;
    }
    let with = ast::With::cast(parent)?;
    let body = peel(with.body()?);
    (body.syntax() == node).then_some(with)
}

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(inner) = ast::With::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(outer) = parent_with(node) else { return Vec::new() };
    let (Some(inner_ns), Some(outer_ns), Some(body)) =
        (inner.namespace(), outer.namespace(), inner.body())
    else {
        return Vec::new();
    };
    let (inner_ns, outer_ns) = (peel(inner_ns), peel(outer_ns));
    if !is_name(&inner_ns)
        || inner_ns.syntax().to_string() != outer_ns.syntax().to_string()
    {
        return Vec::new();
    }

    // A comment in the `with a;` part would be lost
    let (start, _) = span(node.text_range());
    let (body_start, _) = span(body.syntax().text_range());
    let comment_in_header = node.descendants_with_tokens().any(|element| {
        element.kind() == SyntaxKind::TOKEN_COMMENT
            && usize::from(element.text_range().start()) < body_start
    });
    let fix = (!comment_in_header)
        .then(|| vec![Edit { start, end: body_start, text: String::new() }]);

    let range = inner
        .with_token()
        .map_or(node.text_range(), |token| token.text_range());
    vec![diagnostic(
        "redundant-with",
        range,
        "the `with` around this one has the same names, remove this one"
            .to_string(),
        fix,
    )]
}
