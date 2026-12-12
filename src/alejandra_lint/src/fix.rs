use crate::diagnostic::Diagnostic;
use crate::diagnostic::Edit;

/// How many rounds of fixes to apply at most.
/// A fix can make another problem visible,
/// for example: removing the last binding of a `let` leaves `let in`.
const MAX_ROUNDS: usize = 20;

fn parses(source: &str) -> bool {
    rnix::Root::parse(source).errors().is_empty()
}

fn apply(source: &str, mut edits: Vec<&Edit>) -> String {
    edits.sort_by_key(|edit| std::cmp::Reverse(edit.start));
    let mut fixed = source.to_string();
    for edit in edits {
        fixed.replace_range(edit.start..edit.end, &edit.text);
    }
    fixed
}

/// Diagnostics with a fix, that do not overlap each other.
fn independent(diagnostics: &[Diagnostic]) -> Vec<&Diagnostic> {
    let mut chosen: Vec<&Diagnostic> = Vec::new();
    let mut busy: Vec<(usize, usize)> = Vec::new();
    for diagnostic in diagnostics {
        let Some(edits) = &diagnostic.fix else { continue };
        let ranges: Vec<(usize, usize)> = edits
            .iter()
            .map(|edit| (edit.start, edit.end.max(edit.start + 1)))
            .collect();
        let overlaps = ranges.iter().any(|(start, end)| {
            busy.iter().any(|(busy_start, busy_end)| {
                start < busy_end && busy_start < end
            })
        });
        if !overlaps {
            busy.extend(ranges);
            chosen.push(diagnostic);
        }
    }
    chosen
}

/// Applies the fixes of every rule that has one.
///
/// Returns the new code and how many problems were fixed.
/// A fix that would leave code that does not parse is not applied.
pub fn fix(source: &str) -> Result<(String, usize), String> {
    let mut current = source.to_string();
    let mut fixed_count = 0;

    for _ in 0..MAX_ROUNDS {
        let diagnostics = crate::lint(&current)?;
        let chosen = independent(&diagnostics);
        if chosen.is_empty() {
            break;
        }

        let all: Vec<&Edit> =
            chosen.iter().flat_map(|d| d.fix.iter().flatten()).collect();
        let candidate = apply(&current, all);
        let (next, applied) = if parses(&candidate) {
            (candidate, chosen.len())
        } else {
            // Keep only the fixes that are fine on their own
            let mut next = current.clone();
            let mut applied = 0;
            for diagnostic in chosen {
                let edits: Vec<&Edit> =
                    diagnostic.fix.iter().flatten().collect();
                // Offsets are from `current`: apply on `current`, one by one
                let single = apply(&current, edits);
                if parses(&single) && applied == 0 {
                    // Only one at a time can be trusted: stop after it
                    next = single;
                    applied = 1;
                    break;
                }
            }
            (next, applied)
        };

        if applied == 0 || next == current {
            break;
        }
        fixed_count += applied;
        current = next;
    }

    Ok((current, fixed_count))
}
