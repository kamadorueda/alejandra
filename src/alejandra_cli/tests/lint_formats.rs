//! Structural checks of `alejandra lint --format`, that golden files do not
//! make obvious: the output has to be valid JSON, positions have to be the
//! same in every format, and `--fix` has to keep line endings.

use std::io::Write as _;
use std::process::Command;
use std::process::Stdio;

use serde_json::Value;

struct Run {
    stdout: String,
    code:   Option<i32>,
}

fn lint(args: &[&str], stdin: &str) -> Run {
    let mut child = Command::new(env!("CARGO_BIN_EXE_alejandra"))
        .env("ALEJANDRA_THREADS", "1")
        .env("ALEJANDRA_NO_TELEMETRY", "1")
        .arg("lint")
        .args(args)
        .arg("-q")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    Run {
        stdout: String::from_utf8(output.stdout).unwrap(),
        code:   output.status.code(),
    }
}

const SOURCES: &[&str] = &[
    "x",
    "let a = 1; in x\n",
    "let\r\n  a = 1;\r\nin\r\nx\r\n",
    "[ \"ñandú 🦀\" x ]\n",
    "[ \"ñandú 🦀\" x ]\r\n[ y ]",
    "# alejandra: ignore undefined-variable\nx\ny\n",
    "{ a = 1; a = 2; }",
    "\u{feff}x",
    "a: b: 1",
    "let\n  a = \"\\\"\";\nin\n''\n  ${z}\n''\n",
];

#[test]
fn json_is_valid_and_has_the_text_positions() {
    for source in SOURCES {
        let text = lint(&["-"], source);
        let json = lint(&["-", "--format", "json"], source);
        assert_eq!(text.code, json.code);

        let items: Value = serde_json::from_str(&json.stdout)
            .unwrap_or_else(|error| panic!("{error}: {:?}", json.stdout));
        let items = items.as_array().unwrap();
        let lines: Vec<&str> = text.stdout.lines().collect();
        assert_eq!(lines.len(), items.len(), "{source:?}");
        for (item, line) in items.iter().zip(lines) {
            let prefix = format!(
                "{}:{}:{}: {}: {}",
                item["path"].as_str().unwrap(),
                item["line"],
                item["column"],
                item["rule"].as_str().unwrap(),
                item["message"].as_str().unwrap(),
            );
            assert!(line.starts_with(&prefix), "{line:?} vs {prefix:?}");
            assert_eq!(
                line.ends_with("(fixable)"),
                item["fixable"].as_bool().unwrap()
            );
        }
    }
}

#[test]
fn sarif_is_valid_and_has_the_text_positions() {
    for source in SOURCES {
        let json = lint(&["-", "--format", "json"], source);
        let items: Value = serde_json::from_str(&json.stdout).unwrap();
        let items = items.as_array().unwrap();

        let sarif = lint(&["-", "--format", "sarif"], source);
        assert_eq!(json.code, sarif.code);
        let sarif: Value = serde_json::from_str(&sarif.stdout)
            .unwrap_or_else(|error| panic!("{error}: {:?}", sarif.stdout));
        assert_eq!(sarif["version"], "2.1.0");
        let run = &sarif["runs"][0];
        assert_eq!(run["tool"]["driver"]["name"], "alejandra");
        let rules: Vec<&str> = run["tool"]["driver"]["rules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|rule| rule["id"].as_str().unwrap())
            .collect();
        assert_eq!(rules, alejandra_lint::RULES);

        let results = run["results"].as_array().unwrap();
        assert_eq!(results.len(), items.len());
        for (result, item) in results.iter().zip(items) {
            assert_eq!(result["ruleId"], item["rule"]);
            assert!(rules.contains(&result["ruleId"].as_str().unwrap()));
            assert_eq!(result["message"]["text"], item["message"]);
            let region = &result["locations"][0]["physicalLocation"]["region"];
            assert_eq!(region["startLine"], item["line"]);
            assert_eq!(region["startColumn"], item["column"]);
        }
    }
}

#[test]
fn github_has_one_command_per_problem() {
    for source in SOURCES {
        let json = lint(&["-", "--format", "json"], source);
        let items: Value = serde_json::from_str(&json.stdout).unwrap();
        let items = items.as_array().unwrap();

        let github = lint(&["-", "--format", "github"], source);
        let lines: Vec<&str> = github.stdout.lines().collect();
        assert_eq!(lines.len(), items.len(), "{source:?}");
        for (item, line) in items.iter().zip(lines) {
            let expected = format!(
                "::warning file=<stdin>,line={},col={},title={}::{}",
                item["line"],
                item["column"],
                item["rule"].as_str().unwrap(),
                item["message"].as_str().unwrap(),
            );
            assert_eq!(line, expected);
            // A workflow command is a single line
            assert!(!line.contains('\r'));
        }
    }
}

#[test]
fn columns_count_characters_and_lines_do_not_depend_on_line_endings() {
    let lf = lint(&["-", "--format", "json"], "[\n  \"ñandú 🦀\" x\n]\n");
    let crlf =
        lint(&["-", "--format", "json"], "[\r\n  \"ñandú 🦀\" x\r\n]\r\n");
    for run in [lf, crlf] {
        let items: Value = serde_json::from_str(&run.stdout).unwrap();
        assert_eq!(items[0]["line"], 2);
        assert_eq!(items[0]["column"], 13);
    }
}

#[test]
fn no_problems_is_an_empty_document() {
    let json = lint(&["-", "--format", "json"], "1\n");
    assert_eq!(json.stdout.trim(), "[]");
    assert_eq!(json.code, Some(0));
    let github = lint(&["-", "--format", "github"], "1\n");
    assert_eq!(github.stdout, "");
    let sarif = lint(&["-", "--format", "sarif"], "1\n");
    let sarif: Value = serde_json::from_str(&sarif.stdout).unwrap();
    assert_eq!(sarif["runs"][0]["results"].as_array().unwrap().len(), 0);
}

#[test]
fn fix_keeps_crlf_and_unicode() {
    let tmp = std::env::temp_dir()
        .join(format!("alejandra-lint-formats-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let path = tmp.join("crlf.nix");
    std::fs::write(
        &path,
        "let\r\n  a = 1;\r\n  b = \"ñandú 🦀\";\r\nin\r\nb\r\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_alejandra"))
        .env("ALEJANDRA_NO_TELEMETRY", "1")
        .args(["lint", "--fix", "-q"])
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));

    let fixed = std::fs::read_to_string(&path).unwrap();
    // Every line ending is still CRLF: nothing was joined or converted
    assert!(fixed.contains("ñandú 🦀"), "{fixed:?}");
    assert_eq!(fixed.matches('\n').count(), fixed.matches("\r\n").count());
    assert!(!fixed.contains("a = 1"), "{fixed:?}");
    assert!(fixed.ends_with("b\r\n"), "{fixed:?}");

    std::fs::remove_dir_all(&tmp).unwrap();
}
