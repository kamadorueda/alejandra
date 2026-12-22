//! The docs, the fixtures and the scripts must list the same rules as
//! `alejandra_lint::RULES`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use alejandra_lint::RULES;

/// Rules that do have hits in nixpkgs, so they are not in `quiet_rules` of
/// `scripts/check-lint-nixpkgs.sh`. The script reports their hits for the
/// record only.
const NOISY_BY_DESIGN: &[&str] = &[
    "unused-binding",
    "unused-argument",
    "empty-let-in",
    "deprecated-to-path",
    "fetch-no-hash",
    "duplicate-list-element",
    "deprecated-is-null",
    "unapplied-function-in-list",
    "invalid-operand",
];

fn repo_file(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

fn read(path: &str) -> String {
    let full = repo_file(path);
    fs::read_to_string(&full).unwrap_or_else(|error| {
        panic!("cannot read {}: {error}", full.display())
    })
}

/// The rule names that LINT.md has a `### `name`` section for.
fn documented_rules() -> BTreeSet<String> {
    read("LINT.md")
        .lines()
        .filter_map(|line| line.strip_prefix("### `"))
        .filter_map(|rest| rest.strip_suffix('`'))
        .map(str::to_string)
        .collect()
}

/// The names in the `quiet_rules=( ... )` array of the script.
fn quiet_rules() -> BTreeSet<String> {
    let script = read("scripts/check-lint-nixpkgs.sh");
    let mut lines = script.lines().skip_while(|line| *line != "quiet_rules=(");
    assert!(lines.next().is_some(), "quiet_rules array not found");
    lines
        .take_while(|line| *line != ")")
        .map(|line| line.trim().to_string())
        .collect()
}

#[test]
fn every_rule_is_documented_in_lint_md() {
    let documented = documented_rules();
    for rule in RULES {
        assert!(
            documented.contains(*rule),
            "LINT.md has no section ### `{rule}`"
        );
    }
}

#[test]
fn lint_md_has_no_unknown_rule() {
    for name in documented_rules() {
        assert!(
            RULES.contains(&name.as_str()),
            "LINT.md has a section for the unknown rule `{name}`"
        );
    }
}

#[test]
fn every_rule_has_a_fixture_directory() {
    for rule in RULES {
        let dir = repo_file("src/alejandra_lint/tests/cases")
            .join(rule.replace('-', "_"));
        assert!(dir.is_dir(), "no fixture directory {}", dir.display());
        let has_files = fs::read_dir(&dir).unwrap().next().is_some();
        assert!(has_files, "empty fixture directory {}", dir.display());
    }
}

#[test]
fn every_rule_is_in_the_nixpkgs_script() {
    let quiet = quiet_rules();
    for name in &quiet {
        assert!(
            RULES.contains(&name.as_str()),
            "check-lint-nixpkgs.sh: quiet rule `{name}` does not exist"
        );
    }
    for rule in RULES {
        let is_quiet = quiet.contains(*rule);
        let is_noisy = NOISY_BY_DESIGN.contains(rule);
        assert!(
            is_quiet || is_noisy,
            "rule `{rule}` is not in quiet_rules of check-lint-nixpkgs.sh and \
             not in NOISY_BY_DESIGN of this test"
        );
        assert!(
            !(is_quiet && is_noisy),
            "rule `{rule}` is both quiet and noisy"
        );
    }
}
