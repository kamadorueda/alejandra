//! `alejandra check`: the format check and the linter, in one command.
//!
//! It runs `alejandra --check` and `alejandra lint` on the same files,
//! one after the other, and shows the output of both.
//! Exit code: 0 if both are clean, 1 if one of them had an error,
//! 2 if there are files to format or lint problems.

use std::process::Command;
use std::process::Stdio;

use clap::ArgAction;
use clap::Parser;

/// Check the format and lint the same files.
///
/// Runs `alejandra --check` and `alejandra lint`, one after the other.
/// It does not change files.
#[derive(Debug, Parser)]
#[clap(
    name = "alejandra check",
    after_help = concat!(
        "Alejandra check will exit with status code:\n",
        "  0, if the format is right and there are no lint problems.\n",
        "  1, if there was an error.\n",
        "  2, if a file requires formatting, or there is a lint problem.",
    ),
    term_width = 80,
    version
)]
struct CheckArgs {
    /// Files or directories to check.
    #[clap(multiple_values = true, required = true)]
    include: Vec<String>,

    /// Files or directories to exclude.
    #[clap(long, short, multiple_occurrences = true)]
    exclude: Vec<String>,

    /// Also read the files that .gitignore files ignore.
    #[clap(long)]
    no_gitignore: bool,

    /// Path to the format config file (for the format check).
    #[clap(long, short)]
    config: Option<String>,

    /// Number of threads to spawn.
    #[clap(long, short)]
    threads: Option<u8>,

    /// Print less. Repeat for even less.
    #[clap(long, short, action = ArgAction::Count)]
    quiet: u8,
}

/// The arguments for the format check and for the linter.
fn split_arguments(args: &CheckArgs) -> (Vec<String>, Vec<String>) {
    let mut common = Vec::new();
    for exclude in &args.exclude {
        common.push("--exclude".to_owned());
        common.push(exclude.clone());
    }
    if args.no_gitignore {
        common.push("--no-gitignore".to_owned());
    }
    if let Some(threads) = args.threads {
        common.push("--threads".to_owned());
        common.push(threads.to_string());
    }
    for _ in 0..args.quiet {
        common.push("--quiet".to_owned());
    }
    let mut format = common.clone();
    if let Some(config) = &args.config {
        format.push("--config".to_owned());
        format.push(config.clone());
    }
    format.extend(args.include.iter().cloned());
    let mut lint = common;
    lint.extend(args.include.iter().cloned());
    (format, lint)
}

fn run(executable: &std::path::Path, arguments: &[String]) -> i32 {
    match Command::new(executable)
        .args(arguments)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
    {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => {
            eprintln!("alejandra check: cannot run {executable:?}: {error}");
            1
        }
    }
}

/// Combines the exit codes: an error (1) wins over "problems" (2).
fn combine(codes: &[i32]) -> i32 {
    if codes.iter().any(|code| *code != 0 && *code != 2) {
        1
    } else if codes.contains(&2) {
        2
    } else {
        0
    }
}

pub(crate) fn main(arguments: Vec<String>) -> ! {
    // A usage error must exit with 1: the code 2 means "problems found".
    let args = match CheckArgs::try_parse_from(
        std::iter::once("alejandra check".to_owned()).chain(arguments),
    ) {
        Ok(args) => args,
        Err(error) => {
            let _ = error.print();
            std::process::exit(if error.use_stderr() { 1 } else { 0 });
        }
    };
    if args.include.iter().any(|path| path == "-") {
        eprintln!("alejandra check: cannot read from stdin");
        std::process::exit(1);
    }
    let (format, lint) = split_arguments(&args);
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("alejandra check: cannot find itself: {error}");
            std::process::exit(1);
        }
    };

    // A file named `lint` or `check` would be taken as a command:
    // the format step always gets `--check` first, so nothing changes.
    let mut format_arguments = vec!["--check".to_owned()];
    format_arguments.extend(format);
    let mut lint_arguments = vec!["lint".to_owned()];
    lint_arguments.extend(lint);

    let format_code = run(&executable, &format_arguments);
    let lint_code = run(&executable, &lint_arguments);
    std::process::exit(combine(&[format_code, lint_code]));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn combine_codes() {
        assert_eq!(combine(&[0, 0]), 0);
        assert_eq!(combine(&[2, 0]), 2);
        assert_eq!(combine(&[0, 2]), 2);
        assert_eq!(combine(&[2, 2]), 2);
        assert_eq!(combine(&[1, 2]), 1);
        assert_eq!(combine(&[0, 1]), 1);
    }

    #[test]
    fn split_options() {
        let args = CheckArgs::parse_from([
            "check",
            "-c",
            "a.toml",
            "-e",
            "x",
            "--no-gitignore",
            "src",
        ]);
        let (format, lint) = split_arguments(&args);
        assert_eq!(
            format,
            strings(&[
                "--exclude",
                "x",
                "--no-gitignore",
                "--config",
                "a.toml",
                "src"
            ])
        );
        assert_eq!(lint, strings(&["--exclude", "x", "--no-gitignore", "src"]));
    }
}
