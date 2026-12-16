//! `# alejandra: ignore rule-name, other-rule` silences rules.
//!
//! Put the comment on the line before the problem, or at the end of its line.
//! Only comments count: a `#` inside a string is not a comment.

use rnix::SyntaxKind;
use rnix::SyntaxNode;

use crate::diagnostic::Diagnostic;

const MARKER: &str = "alejandra: ignore";

/// The rule names of a comment, if it is a pragma.
fn pragma_rules(comment: &str) -> Option<Vec<String>> {
    // The marker may follow other `#`, but it has to start the comment
    let rest =
        comment.trim_start_matches('#').trim_start().strip_prefix(MARKER)?;
    Some(
        rest.split(|character: char| {
            character == ',' || character.is_whitespace()
        })
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect(),
    )
}

/// A pragma, found in a comment of the syntax tree
/// (and not in a string that has a `#`).
struct Pragma {
    /// Line (from 1) where the comment is.
    line:        usize,
    /// Nothing but whitespace is before the comment in its line.
    on_own_line: bool,
    rules:       Vec<String>,
}

fn pragmas(source: &str, root: &SyntaxNode) -> Vec<Pragma> {
    root.descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| token.kind() == SyntaxKind::TOKEN_COMMENT)
        .filter_map(|token| {
            let rules = pragma_rules(token.text())?;
            let start = usize::from(token.text_range().start());
            let before = &source[..start];
            let line_start = before.rfind('\n').map_or(0, |index| index + 1);
            Some(Pragma {
                line: before.matches('\n').count() + 1,
                on_own_line: before[line_start..].trim().is_empty(),
                rules,
            })
        })
        .collect()
}

pub(crate) fn filter(
    source: &str,
    root: &SyntaxNode,
    diagnostics: Vec<Diagnostic>,
) -> Vec<Diagnostic> {
    let pragmas = pragmas(source, root);
    if pragmas.is_empty() {
        return diagnostics;
    }
    diagnostics
        .into_iter()
        .filter(|diagnostic| {
            let (line, _) = diagnostic.line_and_column(source);
            !pragmas.iter().any(|pragma| {
                let reaches = pragma.line == line
                    || (pragma.on_own_line && pragma.line + 1 == line);
                reaches
                    && pragma.rules.iter().any(|name| name == diagnostic.rule)
            })
        })
        .collect()
}
