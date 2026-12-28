//! `# alejandra-sort`: sorts the items of an attribute set.
//!
//! Put the comment first in the set, before the first item:
//!
//! ```nix
//! {
//!   # alejandra-sort
//!   b = 1;
//!   a = 2;
//! }
//! ```
//!
//! The items are sorted by their attribute path (an `inherit` by its text).
//! The set must have no other comment, so no comment is separated from the
//! item that it describes. The blank lines stay where they are.

const PRAGMA: &str = "alejandra-sort";

fn is_item(element: &rnix::SyntaxElement) -> bool {
    matches!(
        element.kind(),
        rnix::SyntaxKind::NODE_ATTRPATH_VALUE
            | rnix::SyntaxKind::NODE_INHERIT
            | rnix::SyntaxKind::NODE_INHERIT_FROM
    )
}

fn key(element: &rnix::SyntaxElement) -> String {
    let node = element.as_node().unwrap();

    if node.kind() == rnix::SyntaxKind::NODE_ATTRPATH_VALUE {
        node.first_child().map_or_else(
            || node.text().to_string(),
            |path| path.text().to_string(),
        )
    } else {
        node.text().to_string()
    }
}

/// Sorts, in place, the items of `children` (the children of an attribute
/// set, in order) if the set asks for it.
pub(crate) fn sort_attr_set_items(children: &mut [rnix::SyntaxElement]) {
    let comments = children
        .iter()
        .filter(|element| element.kind() == rnix::SyntaxKind::TOKEN_COMMENT)
        .collect::<Vec<_>>();

    let [comment] = comments.as_slice() else { return };

    if comment.as_token().unwrap().text().trim_start_matches('#').trim()
        != PRAGMA
    {
        return;
    }

    let slots: Vec<usize> = children
        .iter()
        .enumerate()
        .filter(|(_, element)| is_item(element))
        .map(|(index, _)| index)
        .collect();

    let comment_index = children
        .iter()
        .position(|element| element.kind() == rnix::SyntaxKind::TOKEN_COMMENT)
        .unwrap();

    // The comment is before every item
    if slots.len() < 2 || slots[0] < comment_index {
        return;
    }

    let mut items: Vec<rnix::SyntaxElement> =
        slots.iter().map(|&index| children[index].clone()).collect();
    items.sort_by_key(key);

    for (slot, item) in slots.into_iter().zip(items) {
        children[slot] = item;
    }
}
