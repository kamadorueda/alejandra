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

    /// Whether a `//` or `++` whose first operand is a set, a list or a
    /// string on many lines starts on the line of `=`, with the operators at
    /// the level of the key, instead of being indented one level more
    #[serde(default)]
    pub concat_without_indent: bool,

    /// Whether the arguments of a function application written on many
    /// lines are indented one level more than the function
    #[serde(default)]
    pub indent_arguments: bool,

    /// Whether the `;` of a value that starts on a line of its own, below
    /// `=`, goes on a line of its own at the level of the key
    #[serde(default)]
    pub semicolon_on_new_line: bool,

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
