//! `unquoted-uri`: `http://example.com` without quotes is deprecated syntax.

use rnix::NodeOrToken;
use rnix::SyntaxKind;
use rnix::SyntaxNode;

use super::report::diagnostic;
use super::report::span;
use crate::diagnostic::Diagnostic;
use crate::diagnostic::Edit;

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(token) = node
        .children_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .find(|token| token.kind() == SyntaxKind::TOKEN_URI)
    else {
        return Vec::new();
    };
    let text = token.text();
    let fix = (!text.contains(['"', '\\', '$'])).then(|| {
        let (start, end) = span(token.text_range());
        vec![Edit { start, end, text: format!("\"{text}\"") }]
    });
    vec![diagnostic(
        "unquoted-uri",
        token.text_range(),
        "unquoted URLs are deprecated, put the URL in a string".to_string(),
        fix,
    )]
}
