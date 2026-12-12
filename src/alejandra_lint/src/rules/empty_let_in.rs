//! `empty-let-in`: `let in x` is `x`.

use rnix::ast;
use rnix::ast::HasEntry;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use super::report::span;
use crate::diagnostic::Diagnostic;
use crate::diagnostic::Edit;

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(let_in) = ast::LetIn::cast(node.clone()) else {
        return Vec::new();
    };
    if let_in.entries().next().is_some() {
        return Vec::new();
    }
    let Some(body) = let_in.body() else { return Vec::new() };

    // Comments in the `let ... in` part (not in the body) would be lost
    let body_range = body.syntax().text_range();
    let comment_outside = node.descendants_with_tokens().any(|element| {
        element.kind() == SyntaxKind::TOKEN_COMMENT
            && !body_range.contains_range(element.text_range())
    });
    let fix = (!comment_outside).then(|| {
        let (start, end) = span(node.text_range());
        vec![Edit { start, end, text: body.syntax().to_string() }]
    });

    let range = let_in
        .let_token()
        .map_or(node.text_range(), |token| token.text_range());
    vec![diagnostic(
        "empty-let-in",
        range,
        "this `let` defines nothing".to_string(),
        fix,
    )]
}
