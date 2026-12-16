//! `# alejandra: ignore rule` comments.

use alejandra_lint::lint;

fn rules(source: &str) -> Vec<&'static str> {
    lint(source).unwrap().iter().map(|diagnostic| diagnostic.rule).collect()
}

#[test]
fn baseline_is_reported() {
    assert_eq!(rules("x"), ["undefined-variable"]);
    assert_eq!(rules("let a = 1; in x"), ["unused-binding", "undefined-variable"]);
}

#[test]
fn same_line() {
    assert!(rules("x # alejandra: ignore undefined-variable").is_empty());
    assert!(rules("x #alejandra: ignore undefined-variable").is_empty());
    assert!(rules("x # alejandra: ignore undefined-variable\n").is_empty());
    assert!(rules("[\n  x # alejandra: ignore undefined-variable\n]")
        .is_empty());
}

#[test]
fn previous_line() {
    assert!(rules("# alejandra: ignore undefined-variable\nx").is_empty());
    assert!(rules("#alejandra: ignore undefined-variable\nx").is_empty());
    assert!(rules("[\n  # alejandra: ignore undefined-variable\n  x\n]")
        .is_empty());
    assert!(rules("[\n    # alejandra: ignore undefined-variable\n  x\n]")
        .is_empty());
}

#[test]
fn only_the_previous_line_counts() {
    assert_eq!(
        rules("# alejandra: ignore undefined-variable\n\nx"),
        ["undefined-variable"]
    );
    assert_eq!(
        rules("# alejandra: ignore undefined-variable\n1\nx"),
        ["undefined-variable"]
    );
    // And not the next one
    assert_eq!(
        rules("x\n# alejandra: ignore undefined-variable\n1"),
        ["undefined-variable"]
    );
}

#[test]
fn a_trailing_comment_on_the_previous_line_does_not_reach_the_next_line() {
    assert_eq!(
        rules("[ 1 # alejandra: ignore undefined-variable\n  x\n]"),
        ["undefined-variable"]
    );
}

#[test]
fn only_the_line_where_the_problem_starts_counts() {
    assert_eq!(
        rules("[\n  1\n  (\n    x\n  ) # alejandra: ignore undefined-variable\n]"),
        ["undefined-variable"]
    );
    // `a` is unused, `x` is undefined: only the one on the line is ignored
    assert_eq!(
        rules(
            "let\n  a = 1;\nin\nx # alejandra: ignore unused-binding"
        ),
        ["unused-binding", "undefined-variable"]
    );
    assert_eq!(
        rules("let\n  a = 1; # alejandra: ignore unused-binding\nin\nx"),
        ["undefined-variable"]
    );
}

#[test]
fn many_rules() {
    let source = "let a = 1; in x";
    assert!(rules(&format!(
        "{source} # alejandra: ignore unused-binding, undefined-variable"
    ))
    .is_empty());
    assert!(rules(&format!(
        "{source} # alejandra: ignore unused-binding undefined-variable"
    ))
    .is_empty());
    assert!(rules(&format!(
        "{source} # alejandra: ignore undefined-variable,unused-binding"
    ))
    .is_empty());
    assert!(rules(&format!(
        "# alejandra: ignore unused-binding, undefined-variable\n{source}"
    ))
    .is_empty());
    // Only one of them
    assert_eq!(
        rules(&format!("{source} # alejandra: ignore unused-binding")),
        ["undefined-variable"]
    );
    assert_eq!(
        rules(&format!("{source} # alejandra: ignore undefined-variable")),
        ["unused-binding"]
    );
}

#[test]
fn both_lines_add_up() {
    assert!(rules(
        "# alejandra: ignore unused-binding\nlet a = 1; in x \
         # alejandra: ignore undefined-variable"
    )
    .is_empty());
}

#[test]
fn unknown_rule_names_do_nothing() {
    assert_eq!(
        rules("x # alejandra: ignore no-such-rule"),
        ["undefined-variable"]
    );
    assert_eq!(
        rules("# alejandra: ignore no-such-rule\nx"),
        ["undefined-variable"]
    );
    // And do not stop the known ones from working
    assert!(rules("x # alejandra: ignore no-such-rule, undefined-variable")
        .is_empty());
    assert!(rules("x # alejandra: ignore undefined-variable, no-such-rule")
        .is_empty());
    // Names are matched whole, and case matters
    assert_eq!(
        rules("x # alejandra: ignore undefined-variable-2"),
        ["undefined-variable"]
    );
    assert_eq!(
        rules("x # alejandra: ignore undefined"),
        ["undefined-variable"]
    );
    assert_eq!(
        rules("x # alejandra: ignore Undefined-Variable"),
        ["undefined-variable"]
    );
}

#[test]
fn no_rule_names() {
    assert_eq!(rules("x # alejandra: ignore"), ["undefined-variable"]);
    assert_eq!(rules("x # alejandra: ignore   "), ["undefined-variable"]);
    assert_eq!(rules("x # alejandra: ignore ,"), ["undefined-variable"]);
}

#[test]
fn other_comments_do_nothing() {
    assert_eq!(rules("x # ignore undefined-variable"), ["undefined-variable"]);
    assert_eq!(
        rules("x # alejandra ignore undefined-variable"),
        ["undefined-variable"]
    );
    assert_eq!(
        rules("x # alejandra: allow undefined-variable"),
        ["undefined-variable"]
    );
    assert_eq!(
        rules("x # see alejandra: ignore undefined-variable"),
        ["undefined-variable"]
    );
    assert_eq!(
        rules("x # TODO # alejandra: ignore undefined-variable"),
        ["undefined-variable"]
    );
}

#[test]
fn a_comment_between_two_hashes_is_still_a_comment() {
    assert!(rules("x ## alejandra: ignore undefined-variable").is_empty());
    assert!(rules("## alejandra: ignore undefined-variable\nx").is_empty());
}

#[test]
fn first_and_last_lines() {
    assert!(rules("# alejandra: ignore undefined-variable\nx").is_empty());
    assert!(rules("1\n\nx # alejandra: ignore undefined-variable").is_empty());
    assert!(rules("1\n# alejandra: ignore undefined-variable\nx").is_empty());
}

#[test]
fn crlf() {
    assert!(rules("x # alejandra: ignore undefined-variable\r\n").is_empty());
    assert!(rules("# alejandra: ignore undefined-variable\r\nx\r\n").is_empty());
    assert!(rules(
        "# alejandra: ignore unused-binding, undefined-variable\r\n\
         let a = 1; in x\r\n"
    )
    .is_empty());
    assert_eq!(
        rules("# alejandra: ignore no-such-rule\r\nx\r\n"),
        ["undefined-variable"]
    );
    assert_eq!(
        rules("\r\n# alejandra: ignore undefined-variable\r\n\r\nx\r\n"),
        ["undefined-variable"]
    );
}

#[test]
fn unicode_before_the_problem() {
    // The line is found by bytes, so multi-byte characters must be fine
    assert!(rules("[ \"ñandú 🦀\" x ] # alejandra: ignore undefined-variable")
        .is_empty());
    assert_eq!(
        rules("# ñandú 🦀 alejandra: ignore undefined-variable\nx"),
        ["undefined-variable"]
    );
    assert!(rules("# alejandra: ignore undefined-variable ñandú\nx")
        .is_empty());
    assert_eq!(
        rules("# 🦀\n[ \"🦀\" x ]"),
        ["undefined-variable"]
    );
}

#[test]
fn fix_respects_pragmas() {
    let source = "let a = 1; in 2 # alejandra: ignore unused-binding\n";
    assert_eq!(alejandra_lint::fix(source).unwrap(), (source.to_string(), 0));
    let source = "# alejandra: ignore unused-binding\nlet a = 1; in 2\n";
    assert_eq!(alejandra_lint::fix(source).unwrap(), (source.to_string(), 0));
    // An ignored rule of another kind does not protect it
    let source = "let a = 1; in 2 # alejandra: ignore undefined-variable\n";
    let (fixed, count) = alejandra_lint::fix(source).unwrap();
    // The unused binding, and then the `let` that is left empty
    assert_eq!(count, 2);
    assert!(!fixed.contains("let"), "{fixed:?}");
}

#[test]
fn a_hash_before_the_comment_does_not_hide_it() {
    assert!(rules("[ \"#\" x ] # alejandra: ignore undefined-variable")
        .is_empty());
    assert!(rules("[ \"a#b\" \"c#d\" x ] # alejandra: ignore undefined-variable")
        .is_empty());
    // Without a pragma it is reported
    assert_eq!(rules("[ \"#\" x ] # other"), ["undefined-variable"]);
}

#[test]
fn a_pragma_inside_a_string_is_not_a_pragma() {
    assert_eq!(
        rules("[ \"# alejandra: ignore undefined-variable \" x ]"),
        ["undefined-variable"]
    );
    assert_eq!(
        rules("''\n# alejandra: ignore undefined-variable\n''\nx"),
        ["undefined-variable"]
    );
    // But a real comment after the string is
    assert!(rules(
        "[ \"# alejandra: ignore no-rule \" x ] \
         # alejandra: ignore undefined-variable"
    )
    .is_empty());
}
