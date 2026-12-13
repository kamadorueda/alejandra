//! `unused-with`: a `with` that no name of its body can come from.

use rnix::ast;
use rnix::ast::HasEntry;
use rnix::SyntaxKind;
use rowan::ast::AstNode;

use super::report::diagnostic;
use super::report::span;
use crate::diagnostic::Diagnostic;
use crate::diagnostic::Edit;
use crate::scope;

pub(super) fn check(analysis: &scope::Analysis) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for scope in analysis.withs.iter().filter(|scope| !scope.used) {
        let Some(with) = ast::With::cast(scope.node.clone()) else { continue };
        let Some(body) = with.body() else { continue };

        // `with pkgs; [ ]` is a list that waits for its first element
        let waits = match &body {
            ast::Expr::List(list) => list.items().next().is_none(),
            ast::Expr::AttrSet(set) => set.entries().next().is_none(),
            _ => false,
        };
        if waits {
            continue;
        }

        // `with a; body` is `body`. A comment in the `with a;` part would be
        // lost
        let (start, _) = span(scope.node.text_range());
        let (body_start, _) = span(body.syntax().text_range());
        let comment_in_header =
            scope.node.descendants_with_tokens().any(|element| {
                element.kind() == SyntaxKind::TOKEN_COMMENT
                    && usize::from(element.text_range().start()) < body_start
            });
        let fix = (!comment_in_header).then(|| {
            vec![Edit { start, end: body_start, text: String::new() }]
        });

        let range = with
            .with_token()
            .map_or(scope.node.text_range(), |token| token.text_range());
        diagnostics.push(diagnostic(
            "unused-with",
            range,
            "no name of this `with` is used, remove it".to_string(),
            fix,
        ));
    }

    diagnostics
}
