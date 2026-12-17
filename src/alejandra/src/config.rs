use serde::Deserialize;

/// Configuration used by the formatter
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Config {
    /// Indentation to use
    #[serde(default)]
    pub indentation: Indentation,

    /// Whether to put spaces around brackets
    #[serde(default)]
    pub space_around_brackets: bool,

    /// Whether a `let ... in` on many lines starts on a line of its own,
    /// indented one level more than the expression it belongs to, instead
    /// of hanging at the end of the previous line (`a = let`)
    #[serde(default)]
    pub let_on_new_line: bool,

    /// Whether to keep attribute sets written on one line on one line
    #[serde(default)]
    pub preserve_one_line_attr_sets: bool,

    /// Whether to ignore the line breaks of the input where they only hint
    /// the layout: a list, or a set with one item, that has no comments is
    /// written on one line, and a line break after `=` is not kept. Empty
    /// lines and comments are kept
    #[serde(default)]
    pub strict: bool,

    /// Maximum width of a line, in characters. When an expression written
    /// on one line would be wider, it is written on many lines. With no
    /// value (the default), an expression is written on one line when its
    /// input has no line breaks, however wide it is
    #[serde(default)]
    pub max_width: Option<usize>,

    /// Whether `then` ends the line of `if`, with each branch on the
    /// next lines, indented, and `else` at the level of `if`
    #[serde(default)]
    pub if_then_on_one_line: bool,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[non_exhaustive]
/// Indentation options
pub enum Indentation {
    /// Four spaces
    FourSpaces,
    /// Tabs
    Tabs,
    #[default]
    /// Two spaces
    TwoSpaces,
}
