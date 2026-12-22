//! `invalid-interpolation`: a value written in `${}` that Nix can never turn
//! into a string (`"${1}"`, `./a/${null}`).

use rnix::ast;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::literals::peel;
use super::literals::type_of;
use super::literals::Type;
use super::report::diagnostic;
use crate::diagnostic::Diagnostic;
use crate::scope::Analysis;

/// `${x}` as the name of an attribute that a set defines. Nix skips the
/// attribute when the name is `null`.
fn names_a_definition(node: &SyntaxNode) -> bool {
    node.parent()
        .and_then(|attrpath| attrpath.parent())
        .is_some_and(|entry| entry.kind() == SyntaxKind::NODE_ATTRPATH_VALUE)
}

pub(super) fn check(node: &SyntaxNode, analysis: &Analysis) -> Vec<Diagnostic> {
    // In a string or path, or the name of an attribute
    let (expr, is_name) = match node.kind() {
        SyntaxKind::NODE_INTERPOL => {
            (ast::Interpol::cast(node.clone()).and_then(|i| i.expr()), false)
        }
        _ => (ast::Dynamic::cast(node.clone()).and_then(|d| d.expr()), true),
    };
    let Some(expr) = expr else { return Vec::new() };
    let expr = peel(expr);
    let Some(found) = type_of(expr.clone(), analysis) else {
        return Vec::new();
    };

    let is_error = match found {
        Type::Number => true,
        Type::Null => !(is_name && names_a_definition(node)),
        // A string, a path, and a set that has `outPath` or `__toString`
        other => other.is_never_a_string(),
    };
    if !is_error {
        return Vec::new();
    }
    let message = if is_name {
        format!("this is {}, but Nix needs a name here", found.name())
    } else {
        format!(
            "this is {}, which Nix cannot put in a string or path",
            found.name()
        )
    };

    vec![diagnostic(
        "invalid-interpolation",
        expr.syntax().text_range(),
        message,
        None,
    )]
}
