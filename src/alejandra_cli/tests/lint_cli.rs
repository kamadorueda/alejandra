use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;

use pretty_assertions::assert_eq;

#[derive(Debug)]
struct TestCase {
    args:  &'static [&'static str],
    stdin: Option<&'static str>,
    // Fixtures in `tests/inputs_lint` copied to a temporary directory
    // before running. `{tmp}` in the args is that directory, and the
    // content of the copied files is recorded after running.
    files: &'static [&'static str],
}

const CASES: &[TestCase] = &[
    TestCase { args: &["lint", "--help"], stdin: None, files: &[] },
    TestCase { args: &["lint", "--list-rules"], stdin: None, files: &[] },
    // clean
    TestCase {
        args:  &["lint", "-"],
        stdin: Some("{ lib, ... }: lib.id 1\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "tests/inputs_lint/clean.nix"],
        stdin: None,
        files: &[],
    },
    // problems
    TestCase {
        args:  &["lint", "tests/inputs_lint/unused_binding.nix"],
        stdin: None,
        files: &[],
    },
    TestCase {
        args:  &["lint", "-"],
        stdin: Some("let a = 1; in 2\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "-q"],
        stdin: Some("let a = 1; in 2\n"),
        files: &[],
    },
    // parse errors
    TestCase { args: &["lint", "-"], stdin: Some("{ a = ; }"), files: &[] },
    TestCase {
        args:  &["lint", "tests/inputs_lint/parse_error.nix"],
        stdin: None,
        files: &[],
    },
    // formats
    TestCase {
        args:  &["lint", "-", "--format", "json", "-q"],
        stdin: Some("x\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "json", "-q"],
        stdin: Some("1\n"),
        files: &[],
    },
    TestCase {
        args:  &[
            "lint",
            "tests/inputs_lint/undefined.nix",
            "--format",
            "json",
            "-q",
        ],
        stdin: None,
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "github", "-q"],
        stdin: Some("x\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "sarif", "-q"],
        stdin: Some("x\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "sarif", "-q"],
        stdin: Some("1\n"),
        files: &[],
    },
    // formats with unicode (columns count characters, not bytes)
    TestCase {
        args:  &["lint", "-", "-q"],
        stdin: Some("[ \"ñandú 🦀\" x ]\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "json", "-q"],
        stdin: Some("[ \"ñandú 🦀\" x ]\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "github", "-q"],
        stdin: Some("[ \"ñandú 🦀\" x ]\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "sarif", "-q"],
        stdin: Some("[ \"ñandú 🦀\" x ]\n"),
        files: &[],
    },
    // formats with CRLF line endings
    TestCase {
        args:  &["lint", "-", "-q"],
        stdin: Some("let\r\n  a = 1;\r\nin\r\nx\r\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "json", "-q"],
        stdin: Some("let\r\n  a = 1;\r\nin\r\nx\r\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "github", "-q"],
        stdin: Some("let\r\n  a = 1;\r\nin\r\nx\r\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "sarif", "-q"],
        stdin: Some("let\r\n  a = 1;\r\nin\r\nx\r\n"),
        files: &[],
    },
    // a path with characters that formats have to escape
    TestCase {
        args:  &["lint", "tests/inputs_lint/odd", "--format", "json", "-q"],
        stdin: None,
        files: &[],
    },
    TestCase {
        args:  &["lint", "tests/inputs_lint/odd", "--format", "github", "-q"],
        stdin: None,
        files: &[],
    },
    TestCase {
        args:  &["lint", "tests/inputs_lint/odd", "--format", "sarif", "-q"],
        stdin: None,
        files: &[],
    },
    // a file that does not parse is an error in every format
    TestCase {
        args:  &["lint", "-", "--format", "json", "-q"],
        stdin: Some("{ a = ; }"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "-", "--format", "github"],
        stdin: Some("{ a = ; }"),
        files: &[],
    },
    // --fix keeps CRLF and unicode
    TestCase {
        args:  &["lint", "--fix", "-q", "{tmp}/crlf_fixable.nix"],
        stdin: None,
        files: &["crlf_fixable.nix"],
    },
    // pragmas
    TestCase {
        args:  &["lint", "-", "-q"],
        stdin: Some("# alejandra: ignore undefined-variable\nx\n"),
        files: &[],
    },
    TestCase {
        args:  &["lint", "tests/inputs_lint/pragma.nix", "-q"],
        stdin: None,
        files: &[],
    },
    // files and directories with exclusions
    TestCase {
        args:  &["lint", "tests/inputs_lint/dir", "-q"],
        stdin: None,
        files: &[],
    },
    TestCase {
        args:  &[
            "lint",
            "tests/inputs_lint/dir",
            "-q",
            "-e",
            "tests/inputs_lint/dir/bad.nix",
        ],
        stdin: None,
        files: &[],
    },
    // --fix writes the files
    TestCase {
        args:  &["lint", "--fix", "{tmp}/fixable.nix"],
        stdin: None,
        files: &["fixable.nix"],
    },
    // --fix keeps the problems that have no fix
    TestCase {
        args:  &["lint", "--fix", "-q", "{tmp}/nofix.nix"],
        stdin: None,
        files: &["nofix.nix"],
    },
    // a first argument that is not `lint` is a file, as always
    TestCase {
        args:  &["--check", "-q", "-"],
        stdin: Some("[]\n"),
        files: &[],
    },
];

#[test]
fn cases() {
    let should_update = std::env::var("UPDATE").is_ok();

    let output_path = PathBuf::new().join("tests").join("output_lint.txt");

    let mut output_got = String::new();

    for (index, case) in CASES.iter().enumerate() {
        output_got.push_str("===\n");
        output_got.push_str(&format!("args: {:?}\n", case.args));

        let tmp = std::env::temp_dir()
            .join(format!("alejandra-lint-cli-{}-{index}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let tmp_str = tmp.to_str().unwrap();
        for file in case.files {
            std::fs::copy(
                PathBuf::new().join("tests").join("inputs_lint").join(file),
                tmp.join(file),
            )
            .unwrap();
        }

        let mut child = Command::new(env!("CARGO_BIN_EXE_alejandra"))
            .env("ALEJANDRA_THREADS", "1")
            .env("ALEJANDRA_NO_TELEMETRY", "1")
            .args(case.args.iter().map(|arg| arg.replace("{tmp}", tmp_str)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("command failed");

        if let Some(stdin) = case.stdin {
            output_got.push_str(&format!("stdin: {:?}\n", stdin));

            child
                .stdin
                .take()
                .unwrap()
                .write_all(stdin.as_bytes())
                .expect("unable to write to child stdin");
        }

        let output = child.wait_with_output().expect("child command failed");

        let stdout = String::from_utf8(output.stdout).expect("invalid utf-8");
        if !stdout.is_empty() {
            output_got.push_str(&format!(
                "stdout:\n{}\n",
                indent_and_clean(&stdout.replace(tmp_str, "<tmp>"))
            ));
        }

        let stderr = String::from_utf8(output.stderr).expect("invalid utf-8");
        if !stderr.is_empty() {
            output_got.push_str(&format!(
                "stderr:\n{}\n",
                indent_and_clean(&stderr.replace(tmp_str, "<tmp>"))
            ));
        }

        output_got
            .push_str(&format!("exit code: {:?}\n", output.status.code()));

        for file in case.files {
            let content = std::fs::read_to_string(tmp.join(file)).unwrap();
            output_got.push_str(&format!(
                "file {}:\n{}\n",
                file,
                indent_and_clean(&content)
            ));
        }

        std::fs::remove_dir_all(&tmp).unwrap();
    }

    if should_update {
        std::fs::File::create(&output_path)
            .unwrap()
            .write_all(output_got.as_bytes())
            .unwrap();
    }

    let output_expected = std::fs::read_to_string(&output_path).unwrap();

    assert_eq!(output_expected, output_got);
}

fn indent_and_clean(data: &str) -> String {
    data.lines().filter(|line| !line.starts_with(['👏', '🤟', '⭐'])).fold(
        String::new(),
        |mut output, line| {
            let _ = writeln!(output, "  {}", line);
            output
        },
    )
}
