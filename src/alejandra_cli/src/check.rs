//! `alejandra check`: the format check and the linter, in one command.
//!
//! It runs `alejandra --check` and `alejandra lint` on the same files,
//! one after the other, and shows the output of both.
//! Exit code: 0 if both are clean, 1 if one of them had an error,
//! 2 if there are files to format or lint problems.

use std::process::Command;
use std::process::Stdio;

const HELP: &str = "\
Alejandra check: check the format and lint the same files.

USAGE:
    alejandra check [OPTIONS] [INCLUDE]...

OPTIONS:
    -e, --exclude <PATH>   Skip a file or directory (can be repeated)
        --no-gitignore     Do not skip files that .gitignore ignores
    -c, --config <PATH>    Format config file (for the format check)
    -t, --threads <N>      Number of threads
    -q, --quiet            Print less (repeat for even less)
    -h, --help             Print this help

Alejandra check will exit with status code:
  0, if the format is right and there are no lint problems.
  1, if there was an error.
  2, if a file requires formatting, or there is a lint problem.
";

/// Splits `arguments` into the part for the format check
/// and the part for the linter.
fn split_arguments(
    arguments: &[String],
) -> Result<(Vec<String>, Vec<String>), String> {
    let mut format = Vec::new();
    let mut lint = Vec::new();
    let mut index = 0;
    while index < arguments.len() {
        let argument = &arguments[index];
        let takes_value = matches!(
            argument.as_str(),
            "-e" | "--exclude" | "-c" | "--config" | "-t" | "--threads"
        );
        let for_lint = matches!(
            argument.as_str(),
            "-e" | "--exclude" | "-t" | "--threads"
        );
        let for_format = matches!(
            argument.as_str(),
            "-e" | "--exclude" | "-c" | "--config" | "-t" | "--threads"
        );
        if takes_value {
            let value = arguments
                .get(index + 1)
                .ok_or_else(|| format!("{argument} needs a value"))?;
            if for_format {
                format.push(argument.clone());
                format.push(value.clone());
            }
            if for_lint {
                lint.push(argument.clone());
                lint.push(value.clone());
            }
            index += 2;
            continue;
        }
        match argument.as_str() {
            "--no-gitignore" | "-q" | "--quiet" | "-qq" => {
                format.push(argument.clone());
                lint.push(argument.clone());
            }
            "-" => {
                return Err("check cannot read from stdin".to_owned());
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown option: {other}"));
            }
            _ => {
                format.push(argument.clone());
                lint.push(argument.clone());
            }
        }
        index += 1;
    }
    Ok((format, lint))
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
    if arguments.iter().any(|a| a == "-h" || a == "--help") {
        print!("{HELP}");
        std::process::exit(0);
    }
    let (format, lint) = match split_arguments(&arguments) {
        Ok(split) => split,
        Err(message) => {
            eprintln!("alejandra check: {message}");
            std::process::exit(1);
        }
    };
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
        let (format, lint) = split_arguments(&strings(&[
            "-c",
            "a.toml",
            "-e",
            "x",
            "--no-gitignore",
            "src",
        ]))
        .unwrap();
        assert_eq!(
            format,
            strings(&["-c", "a.toml", "-e", "x", "--no-gitignore", "src"])
        );
        assert_eq!(lint, strings(&["-e", "x", "--no-gitignore", "src"]));
        assert!(split_arguments(&strings(&["--wat"])).is_err());
        assert!(split_arguments(&strings(&["-e"])).is_err());
    }
}
