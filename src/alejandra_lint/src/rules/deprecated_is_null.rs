//! `deprecated-is-null`: `isNull x` is deprecated, write `x == null`.

use rnix::ast;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;
use crate::scope;

/// `builtins.isNull`
pub(super) fn check_select(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(select) = ast::Select::cast(node.clone()) else {
        return Vec::new();
    };
    let is_builtins = matches!(
        select.expr(),
        Some(ast::Expr::Ident(ident))
            if ident.ident_token().is_some_and(|token| token.text() == "builtins")
    );
    let mut attrs = select.attrpath().into_iter().flat_map(|path| path.attrs());
    let first = attrs.next();
    let is_is_null = first
        .as_ref()
        .and_then(scope::static_name)
        .is_some_and(|(name, _)| name == "isNull")
        && attrs.next().is_none();
    if is_builtins && is_is_null && select.default_expr().is_none() {
        return vec![report(node)];
    }
    Vec::new()
}

/// `isNull`, when nothing defines it in the file: it is the builtin
pub(super) fn check_ident(
    node: &SyntaxNode,
    analysis: &scope::Analysis,
) -> Vec<Diagnostic> {
    let Some(ident) = ast::Ident::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(token) = ident.ident_token() else { return Vec::new() };
    if token.text() != "isNull" {
        return Vec::new();
    }
    // `builtins.isNull` is reported once, by `check_select`, and the
    // attribute names are not variables
    if node.parent().is_some_and(|parent| {
        matches!(
            parent.kind(),
            SyntaxKind::NODE_ATTRPATH | SyntaxKind::NODE_INHERIT
        )
    }) {
        return Vec::new();
    }
    if analysis.bindings.iter().any(|binding| binding.name == "isNull") {
        return Vec::new();
    }
    vec![report(node)]
}

fn report(node: &SyntaxNode) -> Diagnostic {
    diagnostic(
        "deprecated-is-null",
        node.text_range(),
        "`isNull` is deprecated, write `x == null`".to_string(),
        None,
    )
}
