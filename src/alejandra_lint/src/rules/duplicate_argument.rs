//! `duplicate-argument`: `{ a, a }:` and `a@{ a }:`. Nix refuses a function
//! that has the same argument name twice.

use std::collections::HashSet;

use rnix::ast;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(lambda) = ast::Lambda::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(ast::Param::Pattern(pattern)) = lambda.param() else {
        return Vec::new();
    };

    let mut idents = Vec::new();
    for entry in pattern.pat_entries() {
        idents.extend(entry.ident());
    }
    if let Some(bind) = pattern.pat_bind() {
        idents.extend(bind.ident());
    }
    // In the order of the code, the `@name` can be first
    idents.sort_by_key(|ident| ident.syntax().text_range().start());

    let mut seen = HashSet::new();
    let mut diagnostics = Vec::new();
    for ident in idents {
        let Some(token) = ident.ident_token() else { continue };
        if !seen.insert(token.text().to_string()) {
            diagnostics.push(diagnostic(
                "duplicate-argument",
                token.text_range(),
                format!(
                    "the argument `{}` is written twice, Nix refuses this",
                    token.text()
                ),
                None,
            ));
        }
    }
    diagnostics
}
