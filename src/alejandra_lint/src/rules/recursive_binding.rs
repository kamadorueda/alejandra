//! `recursive-binding`: `a = a;` in a `let` or `rec` set reads itself, which
//! is an infinite recursion.

use rnix::ast;
use rnix::ast::HasEntry;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let entries: Vec<ast::Entry> =
        if let Some(let_in) = ast::LetIn::cast(node.clone()) {
            let_in.entries().collect()
        } else if let Some(set) = ast::AttrSet::cast(node.clone()) {
            if set.rec_token().is_none() {
                return Vec::new();
            }
            set.entries().collect()
        } else {
            return Vec::new();
        };

    let mut diagnostics = Vec::new();
    for entry in entries {
        let ast::Entry::AttrpathValue(attrpath_value) = entry else {
            continue;
        };
        let Some(attrpath) = attrpath_value.attrpath() else { continue };
        let mut attrs = attrpath.attrs();
        let (Some(ast::Attr::Ident(name)), None) = (attrs.next(), attrs.next())
        else {
            continue;
        };
        let Some(ast::Expr::Ident(value)) = attrpath_value.value() else {
            continue;
        };
        let (Some(name), Some(value_token)) =
            (name.ident_token(), value.ident_token())
        else {
            continue;
        };
        if name.text() == value_token.text() {
            diagnostics.push(diagnostic(
                "recursive-binding",
                attrpath_value.syntax().text_range(),
                format!(
                    "`{0} = {0};` reads itself, it is an infinite recursion",
                    name.text()
                ),
                None,
            ));
        }
    }
    diagnostics
}
