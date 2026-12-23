//! Edits that remove code. Shared by the rules with a fix.

use rnix::ast;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rnix::TextRange;
use rowan::ast::AstNode;

use super::comments::has_adjacent_comment;
use super::comments::has_comment;
use super::report::span;
use crate::diagnostic::Edit;

/// Removes a statement (`a = 1;`, `inherit a;`) and the line it is on.
/// Not when it holds a comment, or has one next to it.
pub(super) fn remove_statement(
    source: &str,
    node: &SyntaxNode,
) -> Option<Vec<Edit>> {
    if has_comment(node) || has_adjacent_comment(node) {
        return None;
    }
    let (start, end) = span(node.text_range());

    let line_start = source[..start].rfind('\n').map_or(0, |index| index + 1);
    let line_end =
        source[end..].find('\n').map_or(source.len(), |index| end + index);
    let alone = source[line_start..start].trim().is_empty()
        && source[end..line_end].trim().is_empty();

    let (start, end) = if alone {
        // The whole line, including its line break
        (line_start, (line_end + 1).min(source.len()))
    } else {
        // Inline: the statement and the spaces after it
        let spaces = source[end..]
            .find(|character: char| character != ' ')
            .unwrap_or(source.len() - end);
        (start, end + spaces)
    };

    Some(vec![Edit { start, end, text: String::new() }])
}

/// Removes one name of `inherit a b c;`, or the whole statement.
pub(super) fn remove_inherit_name(
    source: &str,
    inherit: &SyntaxNode,
    name_range: TextRange,
) -> Option<Vec<Edit>> {
    let inherit_ast = ast::Inherit::cast(inherit.clone())?;
    if inherit_ast.attrs().count() <= 1 {
        return remove_statement(source, inherit);
    }

    // The name and the spaces after it, or before it if it is the last name
    let (start, end) = span(name_range);
    let spaces_after = source[end..]
        .find(|character: char| !character.is_whitespace())
        .unwrap_or(0);
    let next_is_name = !source[end + spaces_after..].starts_with(';');
    if next_is_name {
        if source[end..end + spaces_after].contains('\n') {
            return None;
        }
        return Some(vec![Edit {
            start,
            end: end + spaces_after,
            text: String::new(),
        }]);
    }
    let spaces_before =
        start - source[..start].trim_end_matches([' ', '\t']).len();
    if source[start - spaces_before..start].contains('\n') {
        return None;
    }
    Some(vec![Edit { start: start - spaces_before, end, text: String::new() }])
}

/// Removes `a,` or `, a` from a pattern. Only when the pattern has `...`,
/// otherwise callers that pass `a` would stop working.
pub(super) fn remove_pattern_entry(
    source: &str,
    lambda: &SyntaxNode,
    entry: &SyntaxNode,
) -> Option<Vec<Edit>> {
    let lambda = ast::Lambda::cast(lambda.clone())?;
    let pattern = match lambda.param()? {
        ast::Param::Pattern(pattern) => pattern,
        ast::Param::IdentParam(_) => return None,
    };
    pattern.ellipsis_token()?;
    if has_adjacent_comment(entry)
        || pattern
            .syntax()
            .children_with_tokens()
            .any(|element| element.kind() == SyntaxKind::TOKEN_COMMENT)
    {
        return None;
    }

    let (start, end) = span(entry.text_range());
    // Is a comma after it? Then remove the entry, the comma and the spaces.
    let after = source[end..].trim_start();
    if let Some(rest) = after.strip_prefix(',') {
        let comma_end = source.len() - rest.len();
        let spaces = source[comma_end..]
            .find(|character: char| !character.is_whitespace())
            .unwrap_or(0);
        return Some(vec![Edit {
            start,
            end: comma_end + spaces,
            text: String::new(),
        }]);
    }
    // The last name: remove the comma before it
    let before = source[..start].trim_end();
    before.ends_with(',').then(|| {
        vec![Edit { start: before.len() - 1, end, text: String::new() }]
    })
}

/// Removes `x@` or `@x` from a pattern.
pub(super) fn remove_pattern_bind(
    source: &str,
    bind: &SyntaxNode,
) -> Option<Vec<Edit>> {
    if has_comment(bind) || has_adjacent_comment(bind) {
        return None;
    }
    let (start, end) = span(bind.text_range());
    let spaces_after = source[end..]
        .find(|character: char| !character.is_whitespace())
        .unwrap_or(0);
    // `x@{ a }` and `{ a }@x`: remove with the spaces on the inner side
    let before = source[..start].trim_end();
    if before.ends_with('}') {
        Some(vec![Edit { start: before.len(), end, text: String::new() }])
    } else {
        Some(vec![Edit { start, end: end + spaces_after, text: String::new() }])
    }
}
