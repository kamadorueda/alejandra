//! Property-style tests: the linter never panics, its spans are valid, and
//! `fix` always leaves code that parses and is stable.
//!
//! The inputs are the fixtures of the linter and of the formatter, truncated
//! prefixes of them, and code from a small deterministic generator.

use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

use alejandra_lint::fix;
use alejandra_lint::lint;
use alejandra_lint::Diagnostic;

fn parses(source: &str) -> bool {
    rnix::Root::parse(source).errors().is_empty()
}

fn nix_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            nix_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "nix") {
            out.push(path);
        }
    }
}

/// The content of every `.nix` file of the linter and of the formatter,
/// without repeated contents.
fn fixtures() -> Vec<String> {
    let mut paths = Vec::new();
    nix_files(Path::new("tests/cases"), &mut paths);
    nix_files(Path::new("../alejandra/tests"), &mut paths);
    paths.sort();
    let contents: BTreeSet<String> = paths
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap())
        .collect();
    contents.into_iter().collect()
}

/// Valid spans, in order, and edits that fit in the source.
fn assert_sane(source: &str, diagnostics: &[Diagnostic]) {
    let valid = |start: usize, end: usize| {
        start <= end
            && end <= source.len()
            && source.is_char_boundary(start)
            && source.is_char_boundary(end)
    };
    let mut previous = (0, 0);
    for diagnostic in diagnostics {
        assert!(
            valid(diagnostic.start, diagnostic.end),
            "bad span {diagnostic:?} in {source:?}"
        );
        assert!(
            previous <= (diagnostic.start, diagnostic.end),
            "not sorted: {diagnostics:?} in {source:?}"
        );
        previous = (diagnostic.start, diagnostic.end);
        assert!(
            alejandra_lint::RULES.contains(&diagnostic.rule),
            "unknown rule {diagnostic:?}"
        );
        assert!(!diagnostic.message.is_empty());
        let (line, column) = diagnostic.line_and_column(source);
        assert!(line >= 1 && column >= 1);
        for edit in diagnostic.fix.iter().flatten() {
            assert!(
                valid(edit.start, edit.end),
                "bad edit in {diagnostic:?} in {source:?}"
            );
        }
    }
}

/// Everything that has to be true for code that parses.
fn check_valid_code(source: &str) {
    let diagnostics = lint(source)
        .unwrap_or_else(|error| panic!("{error} in {source:?}"));
    assert_sane(source, &diagnostics);

    // Lint is deterministic
    assert_eq!(diagnostics, lint(source).unwrap());

    let (once, count) =
        fix(source).unwrap_or_else(|error| panic!("{error} in {source:?}"));
    assert!(parses(&once), "fix broke {source:?}, got {once:?}");
    assert_eq!(count == 0, once == source, "count {count} for {source:?}");

    // Applying the fixes twice is the same as applying them once
    let (twice, count_again) = fix(&once).unwrap();
    assert_eq!(once, twice, "fix is not idempotent for {source:?}");
    assert_eq!(count_again, 0, "fix is not idempotent for {source:?}");

    // A fix never makes a new undefined variable
    let undefined = |source: &str| {
        lint(source)
            .unwrap()
            .iter()
            .filter(|diagnostic| diagnostic.rule == "undefined-variable")
            .count()
    };
    assert!(
        undefined(&once) <= undefined(source),
        "fix introduced an undefined variable in {source:?}, got {once:?}"
    );

    // The rest is reported, with a valid span, in the new code too
    assert_sane(&once, &lint(&once).unwrap());
}

/// For code that may not parse: no panic, and an error or valid code.
fn check_any_code(source: &str) {
    match lint(source) {
        Ok(_) => check_valid_code(source),
        Err(error) => {
            assert!(!parses(source), "lint failed on valid code {source:?}");
            assert_eq!(fix(source).unwrap_err(), error);
        }
    }
}

#[test]
fn fixtures_are_found() {
    assert!(fixtures().len() > 300);
}

#[test]
fn every_fixture() {
    for source in fixtures() {
        check_any_code(&source);
    }
}

/// The prefixes of `source`, cut at char boundaries every `step` bytes,
/// and at the end.
fn prefixes(source: &str, step: usize) -> impl Iterator<Item = &str> {
    let mut cuts: Vec<usize> = (0..=source.len())
        .step_by(step)
        .filter(|cut| source.is_char_boundary(*cut))
        .collect();
    cuts.push(source.len());
    cuts.dedup();
    cuts.into_iter().map(move |cut| &source[..cut])
}

#[test]
fn truncated_fixtures_do_not_panic() {
    for source in fixtures() {
        // Every char boundary for small files, a bounded number of cuts
        // for the big ones
        let step = (source.len() / 400).max(1);
        // Cut at every byte, and then at every boundary that is a char
        for prefix in prefixes(&source, step) {
            let _ = lint(prefix);
        }
    }
}

#[test]
fn truncated_fixtures_that_parse_are_fixed_correctly() {
    for source in fixtures() {
        let step = (source.len() / 60).max(1);
        for prefix in prefixes(&source, step) {
            if lint(prefix).is_ok() {
                check_valid_code(prefix);
            }
        }
    }
}

#[test]
fn small_fixtures_truncated_at_every_char() {
    let mut cuts = 0;
    for source in fixtures() {
        if source.len() > 600 {
            continue;
        }
        for prefix in prefixes(&source, 1) {
            cuts += 1;
            check_any_code(prefix);
        }
    }
    assert!(cuts > 5000, "{cuts}");
}

#[test]
fn suffixes_and_slices_of_fixtures_do_not_panic() {
    for source in fixtures() {
        if source.len() > 600 {
            continue;
        }
        for start in 0..=source.len() {
            if source.is_char_boundary(start) {
                let _ = lint(&source[start..]);
            }
        }
    }
}

#[test]
fn odd_inputs_do_not_panic() {
    for source in [
        "",
        " ",
        "\n",
        "\r\n",
        "\u{feff}",
        "\u{feff}x",
        "\u{feff}1",
        "\0",
        "#",
        "# alejandra: ignore",
        "{",
        "}",
        "\"",
        "''",
        "${",
        "\"${",
        "/*",
        "let",
        "let in",
        "let in 1",
        "with;",
        "rec",
        "rec {",
        "{ a = 1; a = 2; a = 3; }",
        "{ a.b.c.d = 1; a.b.c.d = 2; }",
        "{ a = { b = 1; }; a = { b = 2; }; }",
        "x: y: z: ",
        "@",
        "a@",
        "{ a }@",
        "{ ... }@{ ... }: 1",
        "{ a, a }: a",
        "a: a: a",
        "\"\\u{1f980}\"",
        "'' ''${x} ''",
        "ñ",
        "🦀",
        "x # 🦀",
        "# 🦀\nx",
        "[ 🦀 ]",
        "\r\r\n\n\r",
        "{ a = 1; \r\n b = a; \r\n}",
        "let\r\n  a = 1;\r\nin\r\n2\r\n",
        "let\r  a = 1;\rin\r2\r",
        "((((((((((((((((((((((((((((((((((((((((1))))))))))))))))))))))))))))))))))))))))",
        "!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!a",
    ] {
        check_any_code(source);
    }
}

// A small deterministic generator (xorshift), so that failures can be
// reproduced

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

const NAMES: &[&str] = &["a", "b", "c", "x", "lib", "pkgs", "isNull", "map"];
const ATOMS: &[&str] = &[
    "1",
    "null",
    "true",
    "\"s\"",
    "./p",
    "<nixpkgs>",
    "http://example.com",
    "''\n  text\n''",
    "{ }",
    "[ ]",
    "builtins.toPath",
    "builtins.isNull",
    "fetchurl { url = \"u\"; }",
    "fetchurl { url = \"u\"; sha256 = \"\"; }",
    "fetchurl { url = \"u\"; md5 = \"abc\"; }",
    "fetchGit ./.",
    "isNull x",
    "builtins.isNull x",
    "let in 1",
    "let { body = 1; }",
];
const BINOPS: &[&str] =
    &["+", "-", "==", "!=", "&&", "||", "->", "//", "++", "<", "?"];
const COMMENTS: &[&str] = &[
    "",
    "",
    "",
    " # alejandra: ignore unused-binding",
    " # alejandra: ignore undefined-variable, unused-argument",
    " # c",
    "\n# alejandra: ignore unused-with\n",
    "\n",
];

fn name(rng: &mut Rng) -> String {
    rng.pick(NAMES).to_string()
}

fn binding(rng: &mut Rng, depth: usize) -> String {
    match rng.below(5) {
        0 => format!("inherit {};", name(rng)),
        1 => format!("inherit ({}) {};", name(rng), name(rng)),
        2 => format!("{}.{} = {};", name(rng), name(rng), expr(rng, depth)),
        3 => format!("\"{}\" = {};", name(rng), expr(rng, depth)),
        _ => format!("{} = {};", name(rng), expr(rng, depth)),
    }
}

fn bindings(rng: &mut Rng, depth: usize) -> String {
    let count = rng.below(4);
    (0..count)
        .map(|_| format!("{}{}", binding(rng, depth), rng.pick(COMMENTS)))
        .collect::<Vec<_>>()
        .join(" ")
}

fn pattern(rng: &mut Rng) -> String {
    let count = rng.below(4);
    let mut entries: Vec<String> = (0..count)
        .map(|_| {
            if rng.below(4) == 0 {
                format!("{} ? {}", name(rng), rng.pick(ATOMS))
            } else {
                name(rng)
            }
        })
        .collect();
    if rng.below(3) == 0 {
        entries.push("...".to_string());
    }
    let pattern = format!("{{ {} }}", entries.join(", "));
    match rng.below(4) {
        0 => format!("{}@{}", name(rng), pattern),
        1 => format!("{}@{}", pattern, name(rng)),
        _ => pattern,
    }
}

fn expr(rng: &mut Rng, depth: usize) -> String {
    if depth == 0 {
        return if rng.below(2) == 0 {
            name(rng)
        } else {
            rng.pick(ATOMS).to_string()
        };
    }
    let depth = depth - 1;
    match rng.below(24) {
        0 | 1 => name(rng),
        2 => rng.pick(ATOMS).to_string(),
        3 => format!(
            "let {} in {}{}",
            bindings(rng, depth),
            expr(rng, depth),
            rng.pick(COMMENTS)
        ),
        4 => format!("{{ {} }}", bindings(rng, depth)),
        5 => format!("rec {{ {} }}", bindings(rng, depth)),
        6 => format!("{}: {}", name(rng), expr(rng, depth)),
        7 => format!("{}: {}", pattern(rng), expr(rng, depth)),
        8 => format!("with {}; {}", expr(rng, depth), expr(rng, depth)),
        9 => format!("({} {})", expr(rng, depth), expr(rng, depth)),
        10 => format!(
            "({} {} {})",
            expr(rng, depth),
            rng.pick(BINOPS),
            expr(rng, depth)
        ),
        11 => format!("(!{})", expr(rng, depth)),
        12 => format!("(!!{})", expr(rng, depth)),
        13 => format!("(-{})", expr(rng, depth)),
        14 => format!("[ {} {} ]", expr(rng, depth), expr(rng, depth)),
        15 => {
            let item = expr(rng, depth);
            format!("[ {item} {item} ]")
        }
        16 => format!("\"${{{}}} x\"", expr(rng, depth)),
        17 => format!("''\n  ${{{}}}\n''", expr(rng, depth)),
        18 => format!(
            "(if {} then {} else {})",
            expr(rng, depth),
            expr(rng, depth),
            expr(rng, depth)
        ),
        19 => format!("(assert {}; {})", expr(rng, depth), expr(rng, depth)),
        20 => format!("({}).{} or {}", name(rng), name(rng), expr(rng, depth)),
        21 => {
            let operand = expr(rng, depth);
            format!("({operand} == {operand})")
        }
        22 => format!(
            "{{ {} }}.{}",
            bindings(rng, depth),
            name(rng)
        ),
        _ => format!("{}{}", expr(rng, depth), rng.pick(COMMENTS)),
    }
}

#[test]
fn generated_code() {
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    let mut valid = 0;
    let mut with_problems = 0;
    let mut fixed = 0;
    for _ in 0..4000 {
        let depth = 1 + rng.below(4);
        let source = expr(&mut rng, depth);
        if let Ok(diagnostics) = lint(&source) {
            valid += 1;
            with_problems += usize::from(!diagnostics.is_empty());
            fixed += usize::from(fix(&source).unwrap().0 != source);
        }
        check_any_code(&source);
    }
    // The generator has to be useful
    assert!(valid > 2500, "only {valid} parse");
    assert!(with_problems > 1500, "only {with_problems} have problems");
    assert!(fixed > 300, "only {fixed} are fixed");
}

#[test]
fn generated_code_with_cuts_and_edits() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..300 {
        let source = expr(&mut rng, 3);
        for prefix in prefixes(&source, 1 + rng.below(5)) {
            check_any_code(prefix);
        }
        // Delete one char
        let chars: Vec<char> = source.chars().collect();
        let skip = rng.below(chars.len().max(1));
        let edited: String = chars
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != skip)
            .map(|(_, character)| *character)
            .collect();
        check_any_code(&edited);
    }
}
