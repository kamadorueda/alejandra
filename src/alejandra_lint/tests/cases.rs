//! Table-driven tests. Every `tests/cases/<group>/<case>` folder has:
//!
//! - `in.nix`: the code to lint.
//! - `problems.txt`: the expected diagnostics, one per line, `line:column:
//!   rule: message` (empty if there are none).
//! - `out.nix`: the result of `fix`, only if `fix` changes the code.
//! - `error.txt`: instead of the two above, the error for code that does not
//!   parse.
//!
//! Run with `UPDATE=1` to write the expected files.

use std::io::Write;
use std::path::PathBuf;

use alejandra_lint::fix;
use alejandra_lint::lint;
use pretty_assertions::assert_eq;

/// Every case folder, sorted by name.
fn all_cases() -> Vec<PathBuf> {
    let cases_path = PathBuf::new().join("tests").join("cases");

    let mut all = Vec::new();
    for group in std::fs::read_dir(&cases_path).unwrap() {
        for case in std::fs::read_dir(group.unwrap().path()).unwrap() {
            all.push(case.unwrap().path());
        }
    }
    all.sort();
    all
}

fn problems(source: &str) -> String {
    lint(source)
        .unwrap()
        .iter()
        .map(|diagnostic| {
            let (line, column) = diagnostic.line_and_column(source);
            format!(
                "{line}:{column}: {}: {}\n",
                diagnostic.rule, diagnostic.message
            )
        })
        .collect()
}

fn write(path: &PathBuf, content: &str) {
    std::fs::File::create(path).unwrap().write_all(content.as_bytes()).unwrap();
}

fn parses(source: &str) -> bool {
    rnix::Root::parse(source).errors().is_empty()
}

#[test]
fn cases() {
    let should_update = std::env::var("UPDATE").is_ok();

    for case_path in all_cases() {
        let content_in =
            std::fs::read_to_string(case_path.join("in.nix")).unwrap();
        let path_error = case_path.join("error.txt");

        // Code that does not parse
        if path_error.exists() {
            let error_got = lint(&content_in).unwrap_err();
            if should_update {
                write(&path_error, &format!("{error_got}\n"));
            }
            let error_expected = std::fs::read_to_string(&path_error).unwrap();
            assert_eq!(
                error_expected.trim_end(),
                error_got,
                "Test case `{case_path:?}` failed"
            );
            assert_eq!(
                fix(&content_in).unwrap_err(),
                error_got,
                "Test case `{case_path:?}` failed"
            );
            continue;
        }

        // The problems
        let path_problems = case_path.join("problems.txt");
        let problems_got = problems(&content_in);
        if should_update {
            write(&path_problems, &problems_got);
        }
        assert_eq!(
            std::fs::read_to_string(&path_problems).unwrap(),
            problems_got,
            "Test case `{case_path:?}` failed"
        );

        // The fix: no `out.nix` means that nothing changes
        let path_out = case_path.join("out.nix");
        let content_got = fix(&content_in).unwrap().0;
        if should_update {
            if content_got == content_in {
                let _ = std::fs::remove_file(&path_out);
            } else {
                write(&path_out, &content_got);
            }
        }
        let content_out = if path_out.exists() {
            std::fs::read_to_string(&path_out).unwrap()
        } else {
            content_in.clone()
        };
        assert_eq!(
            content_out, content_got,
            "Test case `{case_path:?}` failed"
        );
    }
}

#[test]
fn fixes_keep_the_code_valid_and_are_stable() {
    for case_path in all_cases() {
        if case_path.join("error.txt").exists() {
            continue;
        }
        let content_in =
            std::fs::read_to_string(case_path.join("in.nix")).unwrap();
        let (content_fixed, _) = fix(&content_in).unwrap();

        assert_eq!(
            parses(&content_in),
            parses(&content_fixed),
            "Fix broke the code of `{case_path:?}`"
        );
        // Fixing again changes nothing
        assert_eq!(
            fix(&content_fixed).unwrap().0,
            content_fixed,
            "Fix is not stable in `{case_path:?}`"
        );
    }
}
