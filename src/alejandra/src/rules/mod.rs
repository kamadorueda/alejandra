pub(crate) mod apply;
pub(crate) mod attr_set;
pub(crate) mod bin_op;
pub(crate) mod dynamic;
pub(crate) mod if_else;
pub(crate) mod inherit;
pub(crate) mod key_value;
pub(crate) mod lambda;
pub(crate) mod let_in;
pub(crate) mod list;
pub(crate) mod paren;
pub(crate) mod pat_bind;
pub(crate) mod pat_entry;
pub(crate) mod pattern;
pub(crate) mod root;
pub(crate) mod scoped;
pub(crate) mod string;

pub(crate) fn default(
    _: &crate::builder::BuildCtx,
    node: &rnix::SyntaxNode,
) -> Vec<crate::builder::Step> {
    node.children_with_tokens().map(crate::builder::Step::Format).collect()
}

/// Like `default`, but removes the spaces around dots: `a . b` -> `a.b`.
/// A newline next to a dot is kept, the user decides there.
/// The space in `1 .a` or `./a .b` is kept too: without it the dot joins
/// the number or the path.
pub(crate) fn dotted(
    _: &crate::builder::BuildCtx,
    node: &rnix::SyntaxNode,
) -> Vec<crate::builder::Step> {
    let elements: Vec<rnix::SyntaxElement> =
        node.children_with_tokens().collect();

    let is_dot = |element: Option<&rnix::SyntaxElement>| {
        element.is_some_and(|element| {
            element.kind() == rnix::SyntaxKind::TOKEN_DOT
        })
    };

    elements
        .iter()
        .enumerate()
        .filter(|(index, element)| {
            // The space after the number, path or URI is needed
            (*index == 1 && joins_a_dot(&elements[0]))
                || element.kind() != rnix::SyntaxKind::TOKEN_WHITESPACE
                || element.to_string().contains('\n')
                || !(is_dot(elements.get(index.wrapping_sub(1)))
                    || is_dot(elements.get(index + 1)))
        })
        .map(|(_, element)| {
            if element.kind() == rnix::SyntaxKind::TOKEN_WHITESPACE {
                // No trailing spaces before a kept newline
                let text = element.to_string();
                // Only the space that is needed gets here without a newline
                // next to a dot
                if !text.contains('\n') && joins_a_dot(&elements[0]) {
                    return crate::builder::Step::Whitespace;
                }
                if let Some(newline) = text.find('\n') {
                    let blanks =
                        text[..newline].trim_start_matches([' ', '\t']).len();
                    return crate::builder::Step::Token(
                        rnix::SyntaxKind::TOKEN_WHITESPACE,
                        text[newline - blanks..].to_string(),
                    );
                }
            }
            crate::builder::Step::Format(element.clone())
        })
        .collect()
}

/// Whether a `.` written right after `element` becomes part of it: `1.` is
/// a float (`rnix` reads `0.` as one too), and paths and unquoted URIs may
/// contain dots.
fn joins_a_dot(element: &rnix::SyntaxElement) -> bool {
    match element.kind() {
        rnix::SyntaxKind::NODE_PATH_ABS
        | rnix::SyntaxKind::NODE_PATH_HOME
        | rnix::SyntaxKind::NODE_PATH_REL => true,
        rnix::SyntaxKind::NODE_LITERAL => {
            let text = element.to_string();

            text.contains(':') || text.chars().all(|c| c.is_ascii_digit())
        }
        _ => false,
    }
}
