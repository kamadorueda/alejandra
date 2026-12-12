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
}

const CASES: &[TestCase] = &[
    TestCase { args: &["--help"], stdin: None },
    TestCase { args: &["--version"], stdin: None },
    //
    TestCase { args: &[], stdin: None },
    // changed
    TestCase { args: &[], stdin: Some("[]") },
    TestCase { args: &["--quiet"], stdin: Some("[]") },
    TestCase { args: &["--quiet", "--quiet"], stdin: Some("[]") },
    // check unchanged
    TestCase { args: &["--check"], stdin: Some("[]\n") },
    TestCase { args: &["--check", "--quiet"], stdin: Some("[]\n") },
    TestCase { args: &["--check", "--quiet", "--quiet"], stdin: Some("[]\n") },
    // check changed
    TestCase { args: &["--check"], stdin: Some("[\t]") },
    TestCase { args: &["--check", "--quiet"], stdin: Some("[\t]") },
    TestCase { args: &["--check", "--quiet", "--quiet"], stdin: Some("[\t]") },
    // check error
    TestCase { args: &[], stdin: Some("[") },
    TestCase { args: &["--quiet"], stdin: Some("[") },
    TestCase { args: &["--quiet", "--quiet"], stdin: Some("[") },
    // check error with a position
    TestCase { args: &[], stdin: Some("{\n  a = 1\n  b = 2;\n}\n") },
    // nothing to format
    TestCase { args: &[".", "--exclude", "."], stdin: None },
    TestCase { args: &[".", "--exclude", ".", "--quiet"], stdin: None },
    TestCase {
        args:  &["--exclude", ".", "--quiet", "--quiet", "--", "."],
        stdin: None,
    },
    // explicit stdin
    TestCase { args: &["-"], stdin: Some("[\t]") },
    TestCase { args: &["--check", "-"], stdin: Some("[\t]") },
    TestCase { args: &["--check", "-", "-qq"], stdin: Some("[]\n") },
    TestCase { args: &["-", "-qq"], stdin: Some("{") },
    // directories with exclusions
    TestCase {
        args:  &["--check", "tests/inputs", "-e", "tests/inputs/error.nix"],
        stdin: None,
    },
    TestCase {
        args:  &[
            "--check",
            "tests/inputs",
            "-e",
            "tests/inputs/error.nix",
            "-e",
            "tests/inputs/changed.nix",
        ],
        stdin: None,
    },
    TestCase {
        args:  &[
            "--check",
            "tests/inputs/changed.nix",
            "tests/inputs/error.nix",
            "-qq",
        ],
        stdin: None,
    },
    //
    TestCase { args: &["--check", "tests/inputs/changed.nix"], stdin: None },
    TestCase {
        args:  &["--check", "tests/inputs/changed.nix", "--quiet"],
        stdin: None,
    },
    TestCase {
        args:  &["-c", "tests/inputs/changed.nix", "-e", "tests/changed.nix"],
        stdin: None,
    },
    TestCase {
        args:  &[
            "-c",
            "tests/inputs/changed.nix",
            "-q",
            "-e",
            "tests/changed.nix",
        ],
        stdin: None,
    },
    TestCase {
        args:  &["--check", "tests/inputs/changed.nix", "-qq"],
        stdin: None,
    },
    TestCase { args: &["-c", "tests/inputs/unchanged.nix"], stdin: None },
    TestCase {
        args:  &["--check", "tests/inputs/unchanged.nix", "-q"],
        stdin: None,
    },
    TestCase {
        args:  &["--check", "tests/inputs/unchanged.nix", "-qq"],
        stdin: None,
    },
    // .gitignore: ignored files are skipped, unless named or --no-gitignore
    TestCase { args: &["--check", "tests/gitignore"], stdin: None },
    TestCase {
        args:  &["--check", "tests/gitignore", "--no-gitignore"],
        stdin: None,
    },
    TestCase {
        args:  &["--check", "tests/gitignore/ignored.nix"],
        stdin: None,
    },
    TestCase {
        args:  &["--check", "tests/gitignore/ignored-dir"],
        stdin: None,
    },
    TestCase { args: &["--check", "tests/inputs/error.nix"], stdin: None },
    TestCase {
        args:  &["--check", "tests/inputs/error.nix", "-q"],
        stdin: None,
    },
    TestCase {
        args:  &["--check", "tests/inputs/error.nix", "-qq"],
        stdin: None,
    },
    TestCase {
        args:  &[
            "--check",
            "tests/inputs/unchanged.nix",
            "--config",
            "../../alejandra.toml",
            "--threads",
            "1",
        ],
        stdin: None,
    },
    TestCase {
        args:  &[
            "--check",
            "tests/inputs/unchanged.nix",
            "--config",
            "tests/configs/empty_config.toml",
            "-t",
            "1",
        ],
        stdin: None,
    },
    TestCase {
        args:  &[
            "--check",
            "tests/inputs/unchanged.nix",
            "--config",
            "tests/configs/wrong_key.toml",
        ],
        stdin: None,
    },
    // Deprecated alias of --config
    TestCase {
        args:  &[
            "--check",
            "tests/inputs/unchanged.nix",
            "--experimental-config",
            "tests/configs/empty_config.toml",
        ],
        stdin: None,
    },
    // the `fmt` command is the same as no command
    TestCase { args: &["fmt", "--help"], stdin: None },
    TestCase { args: &["fmt"], stdin: Some("[\t]") },
    TestCase { args: &["fmt", "--check"], stdin: Some("[\t]") },
    TestCase {
        args:  &[
            "fmt",
            "--check",
            "tests/inputs",
            "-e",
            "tests/inputs/error.nix",
        ],
        stdin: None,
    },
    // other commands
    TestCase { args: &["lsp", "--help"], stdin: None },
];

#[test]
fn cases() {
    let should_update = std::env::var("UPDATE").is_ok();

    let output_path = PathBuf::new().join("tests").join("output.txt");

    let mut output_got = String::new();

    for case in CASES {
        output_got.push_str("===\n");
        output_got.push_str(&format!("args: {:?}\n", case.args));

        let mut child = Command::new("cargo")
            .env("ALEJANDRA_THREADS", "1")
            .env("ALEJANDRA_NO_TELEMETRY", "1")
            .args(["run", "--quiet", "--"])
            .args(case.args)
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
            output_got
                .push_str(&format!("stdout:\n{}\n", indent_and_clean(&stdout)));
        }

        let stderr = String::from_utf8(output.stderr).expect("invalid utf-8");
        if !stderr.is_empty() {
            output_got
                .push_str(&format!("stderr:\n{}\n", indent_and_clean(&stderr)));
        }

        output_got
            .push_str(&format!("exit code: {:?}\n", output.status.code()));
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
