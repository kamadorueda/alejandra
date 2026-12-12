/// A replacement of a part of the source code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    /// Byte offset where the replaced text starts.
    pub start: usize,
    /// Byte offset where the replaced text ends.
    pub end:   usize,
    /// The new text.
    pub text:  String,
}

/// A problem found in the code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// Name of the rule that found the problem.
    pub rule:    &'static str,
    /// What is wrong, in one sentence.
    pub message: String,
    /// Byte offset where the problem starts.
    pub start:   usize,
    /// Byte offset where the problem ends.
    pub end:     usize,
    /// How to fix it, if it can be fixed without changing what the code does.
    pub fix:     Option<Vec<Edit>>,
}

impl Diagnostic {
    /// The line and column (both from 1) where the problem starts.
    /// The column counts characters, not bytes.
    pub fn line_and_column(&self, source: &str) -> (usize, usize) {
        let before = &source[..self.start];
        let line = before.matches('\n').count() + 1;
        let column = match before.rfind('\n') {
            Some(newline) => before[newline + 1..].chars().count() + 1,
            None => before.chars().count() + 1,
        };
        (line, column)
    }
}
