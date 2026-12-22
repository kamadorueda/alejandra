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
    // Fixtures in `tests/inputs_check` copied to a temporary directory
    // before running. `{tmp}` in the args is that directory, and the
    // content of the copied files is recorded after running.
    files: &'static [&'static str],
}

const CASES: &[TestCase] = &[
    TestCase { args: &["check", "--help"], stdin: None, files: &[] },
    // clean
    TestCase {
        args:  &["check", "tests/inputs_check/ok"],
        stdin: None,
        files: &[],
    },
    // needs formatting
    TestCase {
        args:  &["check", "tests/inputs_check/needs_format"],
        stdin: None,
        files: &[],
    },
    // lint problem
    TestCase {
        args:  &["check", "tests/inputs_check/lint"],
        stdin: None,
        files: &[],
    },
    // parse error
    TestCase {
        args:  &["check", "tests/inputs_check/parse_error"],
        stdin: None,
        files: &[],
    },
    // needs formatting and lint problem: the exit codes combine to 2
    TestCase {
        args:  &["check", "tests/inputs_check/both"],
        stdin: None,
        files: &[],
    },
    // an error in one of them wins over problems in the other
    TestCase {
        args:  &[
            "check",
            "--config",
            "tests/configs/wrong_key.toml",
            "tests/inputs_check/lint",
        ],
        stdin: None,
        files: &[],
    },
    // the options go to both commands
    TestCase {
        args:  &[
            "check",
            "--quiet",
            "--threads",
            "1",
            "--no-gitignore",
            "--exclude",
            "tests/inputs_check/lint",
            "--config",
            "tests/configs/empty_config.toml",
            "tests/inputs_check/ok",
            "tests/inputs_check/lint",
        ],
        stdin: None,
        files: &[],
    },
    // one document for both checks
    TestCase {
        args:  &["check", "--format", "github", "tests/inputs_check/both"],
        stdin: None,
        files: &[],
    },
    TestCase {
        args:  &["check", "--format", "json", "tests/inputs_check/both"],
        stdin: None,
        files: &[],
    },
    TestCase {
        args:  &["check", "--format", "sarif", "tests/inputs_check/both"],
        stdin: None,
        files: &[],
    },
    TestCase {
        args:  &["check", "--format", "json", "tests/inputs_check/ok"],
        stdin: None,
        files: &[],
    },
    TestCase {
        args:  &["check", "--format", "json", "tests/inputs_check/parse_error"],
        stdin: None,
        files: &[],
    },
    // bad options
    TestCase { args: &["check", "--wat"], stdin: None, files: &[] },
    TestCase { args: &["check", "-"], stdin: None, files: &[] },
];

#[test]
fn cases() {
    let should_update = std::env::var("UPDATE").is_ok();

    let output_path = PathBuf::new().join("tests").join("output_check.txt");

    let mut output_got = String::new();

    for (index, case) in CASES.iter().enumerate() {
        output_got.push_str("===\n");
        output_got.push_str(&format!("args: {:?}\n", case.args));

        let tmp = std::env::temp_dir().join(format!(
            "alejandra-check-cli-{}-{index}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let tmp_str = tmp.to_str().unwrap();
        for file in case.files {
            std::fs::copy(
                PathBuf::new().join("tests").join("inputs_check").join(file),
                tmp.join(file),
            )
            .unwrap();
        }

        let mut child = Command::new(env!("CARGO_BIN_EXE_alejandra"))
            .env("ALEJANDRA_THREADS", "1")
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
