//! Positions of the protocol: zero-based lines, characters in UTF-16 code
//! units. Pure functions.

use serde_json::json;
use serde_json::Value;

/// Converts a byte offset into a zero-based (line, character) position,
/// where the character counts UTF-16 code units, as the protocol wants.
fn offset_to_position(text: &str, offset: usize) -> (usize, usize) {
    let offset = offset.min(text.len());
    let before = &text[..offset];
    let line = before.matches('\n').count();
    let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
    let character = before[line_start..].encode_utf16().count();
    (line, character)
}

/// Converts a zero-based (line, character) position, with UTF-16 characters,
/// into a byte offset. Positions past the end of a line or of the text are
/// clamped, as the protocol asks.
pub(super) fn position_to_offset(
    text: &str,
    line: usize,
    character: usize,
) -> usize {
    let mut line_start = 0;
    for _ in 0..line {
        match text[line_start..].find('\n') {
            Some(newline) => line_start += newline + 1,
            None => return text.len(),
        }
    }
    let line_end =
        text[line_start..].find('\n').map_or(text.len(), |n| line_start + n);
    let mut units = 0;
    for (index, c) in text[line_start..line_end].char_indices() {
        if units >= character {
            return line_start + index;
        }
        units += c.len_utf16();
    }
    line_end
}

fn position(text: &str, offset: usize) -> Value {
    let (line, character) = offset_to_position(text, offset);
    json!({ "line": line, "character": character })
}

/// A `Range` of the protocol from byte offsets.
pub(super) fn range(text: &str, start: usize, end: usize) -> Value {
    json!({ "start": position(text, start), "end": position(text, end) })
}

/// A `TextEdit` of the protocol from byte offsets.
pub(super) fn text_edit(
    text: &str,
    start: usize,
    end: usize,
    new_text: &str,
) -> Value {
    json!({ "range": range(text, start, end), "newText": new_text })
}
