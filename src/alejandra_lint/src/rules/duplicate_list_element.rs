//! `duplicate-list-element`: `[ a b a ]`, a name that is in the list twice.

use std::collections::HashSet;

use rnix::ast;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(list) = ast::List::cast(node.clone()) else {
        return Vec::new();
    };
    // A list with strings is data or the arguments of a command, as
    // `[ "Flag" colors.base08 colors.base08 "--flag" ]`, where a name can
    // be repeated on purpose
    if list.items().any(|item| matches!(item, ast::Expr::Str(_))) {
        return Vec::new();
    }
    let mut names: Vec<(String, rnix::TextRange)> = Vec::new();
    for item in list.items() {
        // Names, like the packages of a list. `true` and `null` are data
        let text = match &item {
            ast::Expr::Ident(_) => item.syntax().to_string(),
            ast::Expr::Select(select) if select.default_expr().is_none() => {
                item.syntax().to_string()
            }
            _ => continue,
        };
        if text.contains("${")
            || matches!(text.as_str(), "true" | "false" | "null")
        {
            continue;
        }
        names.push((text, item.syntax().text_range()));
    }

    // One name that is written twice. A list where more names are repeated
    // (colors, a table, a pattern such as `[ a b a b ]`) is data, where a
    // repeated name is on purpose
    let repeated: HashSet<&String> = names
        .iter()
        .map(|(name, _)| name)
        .filter(|name| {
            names.iter().filter(|(other, _)| &other == name).count() > 1
        })
        .collect();
    let [name] = repeated.into_iter().collect::<Vec<_>>()[..] else {
        return Vec::new();
    };
    let positions: Vec<_> =
        names.iter().filter(|(other, _)| other == name).collect();
    let [_, (_, range)] = positions[..] else { return Vec::new() };

    vec![diagnostic(
        "duplicate-list-element",
        *range,
        format!("`{name}` is already in this list"),
        None,
    )]
}
