//! What the comments of the code say. Shared by the rules that do not
//! report names that a comment mentions, and that do not fix next to one.

use rnix::SyntaxKind;
use rnix::SyntaxNode;

pub(super) fn has_comment(node: &SyntaxNode) -> bool {
    node.descendants_with_tokens()
        .any(|element| element.kind() == SyntaxKind::TOKEN_COMMENT)
}

/// A comment right before or right after the node would be left orphaned.
pub(super) fn has_adjacent_comment(node: &SyntaxNode) -> bool {
    let is_comment = |element: Option<rnix::SyntaxElement>| {
        element
            .is_some_and(|element| element.kind() == SyntaxKind::TOKEN_COMMENT)
    };

    let mut previous = node.prev_sibling_or_token();
    while previous
        .as_ref()
        .is_some_and(|element| element.kind() == SyntaxKind::TOKEN_WHITESPACE)
    {
        previous = previous.and_then(|element| element.prev_sibling_or_token());
    }
    let mut next = node.next_sibling_or_token();
    while next
        .as_ref()
        .is_some_and(|element| element.kind() == SyntaxKind::TOKEN_WHITESPACE)
    {
        next = next.and_then(|element| element.next_sibling_or_token());
    }
    is_comment(previous) || is_comment(next)
}

/// Is `name` a word of a comment of the code?
pub(super) fn mentioned_in_comments(source: &str, name: &str) -> bool {
    let name = name.to_lowercase();
    let name = name.as_str();
    let is_word = |text: &str, start: usize, end: usize| {
        let word_character = |character: char| {
            character.is_alphanumeric()
                || character == '_'
                || character == '-'
                || character == '\''
        };
        !text[..start].chars().next_back().is_some_and(word_character)
            && !text[end..].chars().next().is_some_and(word_character)
    };

    rnix::tokenize(source).into_iter().any(|(kind, text)| {
        let text = text.to_lowercase();
        kind == SyntaxKind::TOKEN_COMMENT
            && text
                .match_indices(name)
                .any(|(index, _)| is_word(&text, index, index + name.len()))
    })
}

/// A comment that says "debug" right before the definition.
pub(super) fn under_debug_comment(definition: &SyntaxNode) -> bool {
    let mut previous = definition.prev_sibling_or_token();
    while let Some(element) = previous {
        match element.kind() {
            SyntaxKind::TOKEN_WHITESPACE => {
                if element.to_string().matches('\n').count() > 1 {
                    return false;
                }
            }
            SyntaxKind::TOKEN_COMMENT => {
                if element.to_string().to_lowercase().contains("debug") {
                    return true;
                }
            }
            SyntaxKind::NODE_ATTRPATH_VALUE | SyntaxKind::NODE_INHERIT => {}
            _ => return false,
        }
        previous = element.prev_sibling_or_token();
    }
    false
}

/// Files that a tool writes: edits would be lost.
/// The header comment says so.
pub(super) fn is_generated(source: &str) -> bool {
    let mut header = String::new();
    for (kind, text) in rnix::tokenize(source) {
        match kind {
            SyntaxKind::TOKEN_COMMENT => header.push_str(text),
            SyntaxKind::TOKEN_WHITESPACE => {}
            _ => break,
        }
        header.push('\n');
    }
    let header = header.to_lowercase();
    ["generated", "do not edit", "don't edit", "do not modify"]
        .iter()
        .any(|phrase| header.contains(phrase))
}
