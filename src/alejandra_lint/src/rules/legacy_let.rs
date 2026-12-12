//! `legacy-let`: `let { body = ...; }` is deprecated syntax.

use rnix::ast;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(legacy) = ast::LegacyLet::cast(node.clone()) else {
        return Vec::new();
    };
    let range = legacy
        .let_token()
        .map_or(node.text_range(), |token| token.text_range());
    vec![diagnostic(
        "legacy-let",
        range,
        "`let { body = ...; }` is deprecated, use `let ... in` or `rec`"
            .to_string(),
        None,
    )]
}
