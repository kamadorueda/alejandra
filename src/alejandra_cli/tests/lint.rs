use std::io::Write as _;
use std::process::Command;
use std::process::Stdio;

use pretty_assertions::assert_eq;

struct Run {
    code:   i32,
    stdout: String,
    stderr: String,
}

fn lint(args: &[&str], stdin: Option<&str>) -> Run {
    let mut command = Command::new(env!("CARGO_BIN_EXE_alejandra"));
    command.arg("lint").args(args);
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    {
        let mut pipe = child.stdin.take().unwrap();
        if let Some(stdin) = stdin {
            pipe.write_all(stdin.as_bytes()).unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    Run {
        code:   output.status.code().unwrap(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("alejandra-lint-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn clean_code_exits_with_0() {
    let run = lint(&["-"], Some("{ lib, ... }: lib.id 1\n"));
    assert_eq!(run.code, 0);
    assert_eq!(run.stdout, "");
    assert!(run.stderr.contains("No problems found"));
}

#[test]
fn problems_exit_with_2() {
    let run = lint(&["-"], Some("let a = 1; in 2\n"));
    assert_eq!(run.code, 2);
    assert_eq!(
        run.stdout,
        "<stdin>:1:5: unused-binding: `a` is defined in a `let` but never \
         used (fixable)\n"
    );
    assert!(run.stderr.contains("Found 1 problem."));
}

#[test]
fn quiet_hides_the_summary() {
    let run = lint(&["-", "-q"], Some("let a = 1; in 2\n"));
    assert_eq!(run.code, 2);
    assert_eq!(run.stderr, "");
}

#[test]
fn code_that_does_not_parse_exits_with_1() {
    let run = lint(&["-"], Some("{ a = ; }"));
    assert_eq!(run.code, 1);
    assert!(run.stderr.contains("<stdin>"));
}

#[test]
fn json_format() {
    let run = lint(&["-", "--format", "json", "-q"], Some("x\n"));
    assert_eq!(run.code, 2);
    assert_eq!(
        run.stdout,
        "[{\"path\":\"<stdin>\",\"line\":1,\"column\":1,\"rule\":\"\
         undefined-variable\",\"message\":\"`x` is not \
         defined\",\"fixable\":false}]\n"
    );

    let run = lint(&["-", "--format", "json", "-q"], Some("1\n"));
    assert_eq!(run.code, 0);
    assert_eq!(run.stdout, "[]\n");
}

#[test]
fn github_format() {
    let run = lint(&["-", "--format", "github", "-q"], Some("x\n"));
    assert_eq!(
        run.stdout,
        "::warning file=<stdin>,line=1,col=1,title=undefined-variable::`x` is \
         not defined\n"
    );
}

#[test]
fn sarif_format() {
    let run = lint(&["-", "--format", "sarif", "-q"], Some("x\n"));
    assert_eq!(run.code, 2);
    let version = env!("CARGO_PKG_VERSION");
    let rules = [
        "unused-binding",
        "unused-argument",
        "undefined-variable",
        "duplicate-attribute",
        "empty-let-in",
        "unquoted-uri",
        "legacy-let",
        "deprecated-to-path",
        "fetch-fake-hash",
        "fetch-weak-hash",
        "fetch-no-hash",
        "fetch-git-no-rev",
    ]
    .iter()
    .map(|rule| format!("{{\"id\":\"{rule}\"}}"))
    .collect::<Vec<_>>()
    .join(",");
    assert_eq!(
        run.stdout,
        format!(
            "{{\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\
             \"version\":\"2.1.0\",\"runs\":[{{\"tool\":{{\"driver\":{{\
             \"name\":\"alejandra\",\"version\":\"{version}\",\
             \"informationUri\":\"https://github.com/kamadorueda/alejandra\",\
             \"rules\":[{rules}]}}}},\"results\":[{{\
             \"ruleId\":\"undefined-variable\",\"level\":\"warning\",\
             \"message\":{{\"text\":\"`x` is not defined\"}},\
             \"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\
             \"uri\":\"<stdin>\"}},\"region\":{{\"startLine\":1,\
             \"startColumn\":1}}}}}}]}}]}}]}}\n"
        )
    );
}

#[test]
fn sarif_format_without_problems_has_empty_results() {
    let run = lint(&["-", "--format", "sarif", "-q"], Some("1\n"));
    assert_eq!(run.code, 0);
    assert!(run.stdout.contains("\"results\":[]"));
}

#[test]
fn pragma_silences_a_rule() {
    let run =
        lint(&["-", "-q"], Some("# alejandra: ignore undefined-variable\nx\n"));
    assert_eq!(run.code, 0);
}

#[test]
fn list_rules() {
    let run = lint(&["--list-rules"], None);
    assert_eq!(run.code, 0);
    assert!(run.stdout.lines().any(|line| line == "unused-binding"));
}

#[test]
fn files_and_directories() {
    let dir = temp_dir("files");
    std::fs::write(dir.join("ok.nix"), "1\n").unwrap();
    std::fs::write(dir.join("bad.nix"), "x\n").unwrap();
    std::fs::write(dir.join("other.txt"), "x\n").unwrap();

    let run = lint(&[dir.to_str().unwrap(), "-q"], None);
    assert_eq!(run.code, 2);
    assert_eq!(run.stdout.lines().count(), 1);
    assert!(run.stdout.contains("bad.nix:1:1: undefined-variable"));

    let run = lint(
        &[
            dir.to_str().unwrap(),
            "-q",
            "-e",
            dir.join("bad.nix").to_str().unwrap(),
        ],
        None,
    );
    assert_eq!(run.code, 0);
}

#[test]
fn fix_writes_the_files() {
    let dir = temp_dir("fix");
    let path = dir.join("a.nix");
    std::fs::write(&path, "{ a, b, ... }:\nlet\n  c = 1;\nin\na\n").unwrap();

    let run = lint(&["--fix", path.to_str().unwrap()], None);
    assert_eq!(run.code, 0);
    assert!(run.stderr.contains("Fixed 3 problems."));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ a, ... }:\na\n");
}

#[test]
fn fix_keeps_the_problems_that_have_no_fix() {
    let dir = temp_dir("nofix");
    let path = dir.join("a.nix");
    std::fs::write(&path, "let b = 1; in x\n").unwrap();

    let run = lint(&["--fix", "-q", path.to_str().unwrap()], None);
    assert_eq!(run.code, 2);
    assert!(run.stdout.contains("undefined-variable"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "x\n");
}

#[test]
fn formatting_still_works() {
    // A first argument that is not `lint` is a file, as always
    let mut command = Command::new(env!("CARGO_BIN_EXE_alejandra"));
    command.args(["--check", "-q", "-"]);
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = command.spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"[]\n").unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(0));
}
