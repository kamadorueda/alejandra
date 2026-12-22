//! `duplicate-list-element`: `[ a b a ]`, a name that is in the list twice.

use std::collections::HashSet;

use rnix::ast;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(list) = ast::List::cast(node.clone()) else {
        return Vec::new();
    };
    // In a list of two or three elements the position or the count often
    // matters, as in a pair, the types of a tuple or an expected value
    if list.items().count() < 4 {
        return Vec::new();
    }
    // A list with strings, numbers, `null` or booleans is data or the
    // arguments of a command, as `[ "Flag" colors.base08 colors.base08 ]`,
    // where a name can be repeated on purpose
    if list.items().any(|item| is_value(&item)) {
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
        if text.contains("${") {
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
    let [(_, first), (_, range)] = positions[..] else {
        return Vec::new();
    };
    // A comment on a line of its own between the two splits the list into
    // groups, and each group can name all that it needs
    if has_comment_line_between(node, *first, *range) {
        return Vec::new();
    }

    vec![diagnostic(
        "duplicate-list-element",
        *range,
        format!("`{name}` is already in this list"),
        None,
    )]
}

/// A string, a number, `null`, `true` or `false`.
fn is_value(item: &ast::Expr) -> bool {
    match item {
        ast::Expr::Str(_) | ast::Expr::Literal(_) => true,
        ast::Expr::Ident(_) => matches!(
            item.syntax().to_string().as_str(),
            "true" | "false" | "null"
        ),
        _ => false,
    }
}

/// Whether `list` has, between `first` and `second`, a comment that starts
/// its line. A comment after an element belongs to that element.
fn has_comment_line_between(
    list: &SyntaxNode,
    first: rnix::TextRange,
    second: rnix::TextRange,
) -> bool {
    list.children_with_tokens()
        .filter_map(|child| child.into_token())
        .filter(|token| token.kind() == SyntaxKind::TOKEN_COMMENT)
        .filter(|token| {
            let range = token.text_range();
            range.start() >= first.end() && range.end() <= second.start()
        })
        .any(|comment| {
            comment.prev_token().is_some_and(|before| {
                before.kind() == SyntaxKind::TOKEN_WHITESPACE
                    && before.text().contains('\n')
            })
        })
}
