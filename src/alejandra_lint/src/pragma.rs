//! `# alejandra: ignore rule-name, other-rule` silences rules.
//!
//! Put the comment on the line before the problem, or at the end of its line.

use crate::diagnostic::Diagnostic;

const MARKER: &str = "alejandra: ignore";

/// The rule names of a pragma comment, if the line has one.
fn ignored_rules(line: &str, whole_line_only: bool) -> Vec<String> {
    let trimmed = line.trim_start();
    let comment = if whole_line_only {
        if !trimmed.starts_with('#') {
            return Vec::new();
        }
        trimmed
    } else {
        match line.find('#') {
            Some(index) => &line[index..],
            None => return Vec::new(),
        }
    };

    // The marker may follow other words, but it has to start the comment
    let Some(rest) =
        comment.trim_start_matches('#').trim_start().strip_prefix(MARKER)
    else {
        return Vec::new();
    };
    rest.split(|character: char| character == ',' || character.is_whitespace())
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect()
}

pub(crate) fn filter(
    source: &str,
    diagnostics: Vec<Diagnostic>,
) -> Vec<Diagnostic> {
    let lines: Vec<&str> = source.split('\n').collect();
    diagnostics
        .into_iter()
        .filter(|diagnostic| {
            let (line, _) = diagnostic.line_and_column(source);
            let same = lines.get(line - 1).copied().unwrap_or("");
            let before = if line >= 2 {
                lines.get(line - 2).copied().unwrap_or("")
            } else {
                ""
            };
            let mut ignored = ignored_rules(same, false);
            ignored.extend(ignored_rules(before, true));
            !ignored.iter().any(|name| name == diagnostic.rule)
        })
        .collect()
}
