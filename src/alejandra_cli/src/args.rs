//! The command line: every option of every command, and nothing else.
//!
//! This file has no behavior. It only describes the arguments for clap, so
//! the commands (`cli.rs`, `lint.rs`, `check.rs`, `lsp.rs`) can be read
//! without them.
//!
//! `alejandra [OPTIONS] [INCLUDE]...` formats, and it is the same as
//! `alejandra fmt [OPTIONS] [INCLUDE]...`. To format a file or directory
//! named like a command (`fmt`, `lint`, `check`, `lsp`), write `./lint`.

use clap::value_parser;
use clap::ArgAction;
use clap::Args;
use clap::Parser;
use clap::Subcommand;
use clap::ValueEnum;

const FORMAT_AFTER_HELP: &str = concat!(
    "Commands (run `alejandra <command> --help` for the options):\n",
    "  fmt     Format Nix files. The default: `alejandra .` is the same.\n",
    "  lint    Find problems in Nix code.\n",
    "  check   Check the format and lint, in one command, for CI.\n",
    "  lsp     Run the language server (stdio).\n",
    "\n",
    "Alejandra will exit with status code:\n",
    "  1, if any error occurs.\n",
    "  2, if --check was used and any file requires formatting.\n",
    "  0, otherwise.\n",
    "\n",
    "Anonymous usage count:\n",
    "Alejandra sends one anonymous count when a run finishes: the job\n",
    "(format or check), the Alejandra version, your OS family, and how\n",
    "many files were processed. It never sends file names, paths, code,\n",
    "your user name, hostname or any identifier, and it stores no IP\n",
    "address. It sends nothing inside a Nix build, in CI, or when the\n",
    "network is down, and it never slows or fails a run. Turn it off with\n",
    "ALEJANDRA_NO_TELEMETRY=1 or DO_NOT_TRACK=1.",
);

/// The Uncompromising Nix Code Formatter.
#[derive(Debug, Parser)]
#[clap(
    name = "Alejandra",
    after_help = FORMAT_AFTER_HELP,
    args_conflicts_with_subcommands = true,
    disable_help_subcommand = true,
    subcommand_precedence_over_arg = true,
    term_width = 80,
    version,
)]
pub(crate) struct Cli {
    #[clap(flatten)]
    pub format: FormatArgs,

    #[clap(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Formats Nix code. It is the default when no command is given.
    ///
    /// `alejandra fmt [OPTIONS] [INCLUDE]...` is the same as
    /// `alejandra [OPTIONS] [INCLUDE]...`.
    #[clap(hide = true, version, term_width = 80, after_help = FORMAT_AFTER_HELP)]
    Fmt(FormatArgs),

    /// Finds problems in Nix code.
    ///
    /// Alejandra reports a problem only when it is almost sure that it is a
    /// real one, so there are few rules and nothing to configure.
    /// To silence a rule write `# alejandra: ignore rule-name` on the line
    /// before the problem, or at the end of its line.
    #[clap(
        hide = true,
        version,
        term_width = 80,
        after_help = concat!(
            "Alejandra lint will exit with status code:\n",
            "  1, if any error occurs (for example, a file that does not parse).\n",
            "  2, if any problem is found.\n",
            "  0, otherwise.",
        ),
    )]
    Lint(LintArgs),

    /// Check the format and lint the same files.
    ///
    /// Runs `alejandra fmt --check` and `alejandra lint`, one after the other.
    /// It does not change files.
    #[clap(
        hide = true,
        version,
        term_width = 80,
        after_help = concat!(
            "Alejandra check will exit with status code:\n",
            "  0, if the format is right and there are no lint problems.\n",
            "  1, if there was an error.\n",
            "  2, if a file requires formatting, or there is a lint problem.",
        ),
    )]
    Check(CheckArgs),

    /// Starts a language server (LSP) on stdin and stdout.
    #[clap(hide = true, version, term_width = 80)]
    Lsp,
}

#[derive(Debug, Args)]
pub(crate) struct FormatArgs {
    /// Files or directories, or a single "-" (or leave empty) to format stdin.
    #[clap(multiple_values = true)]
    pub include: Vec<String>,

    /// Files or directories to exclude from formatting.
    #[clap(long, short, multiple_occurrences = true)]
    pub exclude: Vec<String>,

    /// Also format the files that .gitignore files ignore. By default they
    /// are skipped, unless named directly.
    #[clap(long)]
    pub no_gitignore: bool,

    /// Check if the input is already formatted and disable writing in-place
    /// the modified content.
    #[clap(long, short)]
    pub check: bool,

    /// Path to a config file. If not provided, it'll default to
    /// `alejandra.toml` in the current directory. If not found, it'll use the
    /// default style.
    #[clap(long, env = "ALEJANDRA_CONFIG")]
    pub config: Option<String>,

    /// Deprecated alias of --config.
    #[clap(long, hide = true, conflicts_with = "config")]
    pub experimental_config: Option<String>,

    /// Number of formatting threads to spawn. Defaults to the number of
    /// physical CPUs.
    #[clap(
        long, short,
        env = "ALEJANDRA_THREADS",
        value_parser = value_parser!(u8).range(1..),
    )]
    pub threads: Option<u8>,

    /// Use once to hide informational messages,
    /// twice to hide error messages.
    #[clap(long, short, action = ArgAction::Count)]
    pub quiet: u8,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub(crate) enum LintFormat {
    /// One line per problem: `path:line:column: rule: message`.
    Text,
    /// A JSON list, for tools.
    Json,
    /// Annotations that GitHub Actions show on the changed lines.
    Github,
    /// SARIF 2.1.0, for GitHub code scanning and other security tools.
    Sarif,
}

#[derive(Debug, Args)]
pub(crate) struct LintArgs {
    /// Files or directories, or a single "-" (or leave empty) to read stdin.
    #[clap(multiple_values = true)]
    pub include: Vec<String>,

    /// Files or directories to exclude.
    #[clap(long, short, multiple_occurrences = true)]
    pub exclude: Vec<String>,

    /// Also read the files that .gitignore files ignore. By default they
    /// are skipped, unless named directly.
    #[clap(long)]
    pub no_gitignore: bool,

    /// Fix the problems that have a fix, and write the files in-place.
    #[clap(long)]
    pub fix: bool,

    /// How to print the problems.
    #[clap(long, value_enum, default_value = "text")]
    pub format: LintFormat,

    /// Print the names of all rules, and exit.
    #[clap(long)]
    pub list_rules: bool,

    /// Number of threads to spawn. Defaults to the number of physical CPUs.
    #[clap(
        long, short,
        env = "ALEJANDRA_THREADS",
        value_parser = value_parser!(u8).range(1..),
    )]
    pub threads: Option<u8>,

    /// Use once to hide informational messages,
    /// twice to hide error messages.
    #[clap(long, short, action = ArgAction::Count)]
    pub quiet: u8,
}

#[derive(Debug, Args)]
pub(crate) struct CheckArgs {
    /// Files or directories to check.
    #[clap(multiple_values = true, required = true)]
    pub include: Vec<String>,

    /// Files or directories to exclude.
    #[clap(long, short, multiple_occurrences = true)]
    pub exclude: Vec<String>,

    /// Also read the files that .gitignore files ignore.
    #[clap(long)]
    pub no_gitignore: bool,

    /// Path to the format config file (for the format check).
    #[clap(long, short)]
    pub config: Option<String>,

    /// Number of threads to spawn.
    #[clap(long, short)]
    pub threads: Option<u8>,

    /// Print less. Repeat for even less.
    #[clap(long, short, action = ArgAction::Count)]
    pub quiet: u8,
}
