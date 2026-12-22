//! `alejandra check`: the format check and the linter, in one command.
//!
//! With `--format text` it runs `alejandra fmt --check` and `alejandra lint`
//! on the same files, one after the other, and shows the output of both.
//! With another format it does both in this process, to print one document.
//! Exit code: 0 if both are clean, 1 if one of them had an error,
//! 2 if there are files to format or lint problems.

use std::process::Command;
use std::process::Stdio;

use crate::args::CheckArgs;
use crate::args::LintFormat;
use crate::report;
use crate::report::FileResult;
use crate::report::Problem;
use crate::verbosity::Verbosity;

/// The name of the format problem in `--format json`, `github` and `sarif`.
const FORMATTING_RULE: &str = "formatting";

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

/// Whether the file requires formatting, or why that cannot be known.
fn requires_format(
    path: &str,
    config: alejandra::config::Config,
) -> Result<bool, String> {
    match alejandra::format::in_fs(path.to_owned(), config, false) {
        alejandra::format::Status::Changed(changed) => Ok(changed),
        alejandra::format::Status::Error(error) => Err(error),
    }
}

/// Both checks in one process, and one document on stdout.
fn combined(args: &CheckArgs) -> ! {
    let verbosity = match args.quiet {
        0 => Verbosity::Everything,
        1 => Verbosity::NoInfo,
        _ => Verbosity::NoErrors,
    };
    // The messages about the config are informational: stdout is the report.
    let config = crate::fmt::resolve_config(args.config.as_deref(), verbosity);
    let threads =
        args.threads.map_or_else(num_cpus::get_physical, Into::<usize>::into);
    let paths = crate::find::nix_files(
        &args.include.iter().map(String::as_str).collect::<Vec<_>>(),
        &args.exclude,
        !args.no_gitignore,
    );

    let mut results: Vec<FileResult> =
        crate::lint::lint_paths(paths, false, threads.max(1));
    for result in &mut results {
        if result.error.is_some() {
            continue;
        }
        match requires_format(&result.path, config) {
            Ok(false) => {}
            Ok(true) => result.problems.insert(0, Problem {
                rule:    FORMATTING_RULE,
                message: "File requires formatting with alejandra".to_owned(),
                line:    1,
                column:  1,
                fixable: true,
            }),
            Err(error) => result.error = Some(error),
        }
    }

    let mut rules = vec![FORMATTING_RULE];
    rules.extend_from_slice(alejandra_lint::RULES);
    print!("{}", report::render(args.format, &rules, &results));
    let (errors, problems) = crate::lint::report_errors(&results, verbosity);

    std::process::exit(if errors > 0 {
        1
    } else if problems > 0 {
        2
    } else {
        0
    });
}

pub(crate) fn main(args: CheckArgs) -> ! {
    if args.include.iter().any(|path| path == "-") {
        eprintln!("alejandra check: cannot read from stdin");
        std::process::exit(1);
    }
    if !matches!(args.format, LintFormat::Text) {
        combined(&args);
    }
    let (format, lint) = split_arguments(&args);
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("alejandra check: cannot find itself: {error}");
            std::process::exit(1);
        }
    };

    let mut format_arguments = vec!["fmt".to_owned(), "--check".to_owned()];
    format_arguments.extend(format);
    let mut lint_arguments = vec!["lint".to_owned()];
    lint_arguments.extend(lint);

    let format_code = run(&executable, &format_arguments);
    let lint_code = run(&executable, &lint_arguments);
    std::process::exit(combine(&[format_code, lint_code]));
}
