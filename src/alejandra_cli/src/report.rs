//! Problems found in files, and how to print them in each `--format`.
//! Pure: it only builds text.

use crate::args::LintFormat;

pub(crate) struct Problem {
    pub rule:    &'static str,
    pub message: String,
    pub line:    usize,
    pub column:  usize,
    pub fixable: bool,
}

pub(crate) struct FileResult {
    pub path:     String,
    pub problems: Vec<Problem>,
    pub fixed:    usize,
    pub error:    Option<String>,
}

fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            character if (character as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", character as u32))
            }
            character => out.push(character),
        }
    }
    out.push('"');
    out
}

/// GitHub Actions workflow commands escape these characters.
fn github_escape(text: &str, property: bool) -> String {
    let mut out =
        text.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A");
    if property {
        out = out.replace(':', "%3A").replace(',', "%2C");
    }
    out
}

/// The path as the URI that SARIF wants.
fn sarif_uri(path: &str) -> String {
    let mut out = String::new();
    for character in path.replace('\\', "/").chars() {
        match character {
            ' ' => out.push_str("%20"),
            '%' => out.push_str("%25"),
            '#' => out.push_str("%23"),
            '?' => out.push_str("%3F"),
            character => out.push(character),
        }
    }
    out
}

fn sarif_document(rules: &[&str], results: &[String]) -> String {
    let rules: Vec<String> = rules
        .iter()
        .map(|rule| format!("{{\"id\":{}}}", json_string(rule)))
        .collect();
    format!(
        "{{\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\
         \"version\":\"2.1.0\",\"runs\":[{{\"tool\":{{\"driver\":{{\
         \"name\":\"alejandra\",\"version\":{},\"informationUri\":\
         \"https://github.com/kamadorueda/alejandra\",\"rules\":[{}]}}}},\
         \"results\":[{}]}}]}}",
        json_string(env!("CARGO_PKG_VERSION")),
        rules.join(","),
        results.join(","),
    )
}

/// The problems of all files, as `format` prints them on stdout.
/// `rules` are the names of all the rules that can appear (SARIF lists them).
/// Empty when there is nothing to print.
pub(crate) fn render(
    format: LintFormat,
    rules: &[&str],
    results: &[FileResult],
) -> String {
    let mut items = Vec::new();
    for result in results {
        for problem in &result.problems {
            items.push(match format {
                LintFormat::Text => format!(
                    "{}:{}:{}: {}: {}{}",
                    result.path,
                    problem.line,
                    problem.column,
                    problem.rule,
                    problem.message,
                    if problem.fixable { " (fixable)" } else { "" },
                ),
                LintFormat::Github => format!(
                    "::warning file={},line={},col={},title={}::{}",
                    github_escape(&result.path, true),
                    problem.line,
                    problem.column,
                    github_escape(problem.rule, true),
                    github_escape(&problem.message, false),
                ),
                LintFormat::Sarif => format!(
                    "{{\"ruleId\":{},\"level\":\"warning\",\"message\":{{\"\
                     text\":{}}},\"locations\":[{{\"physicalLocation\":{{\"\
                     artifactLocation\":{{\"uri\":{}}},\"region\":{{\"\
                     startLine\":{},\"startColumn\":{}}}}}}}]}}",
                    json_string(problem.rule),
                    json_string(&problem.message),
                    json_string(&sarif_uri(&result.path)),
                    problem.line,
                    problem.column,
                ),
                LintFormat::Json => format!(
                    "{{\"path\":{},\"line\":{},\"column\":{},\"rule\":{},\"\
                     message\":{},\"fixable\":{}}}",
                    json_string(&result.path),
                    problem.line,
                    problem.column,
                    json_string(problem.rule),
                    json_string(&problem.message),
                    problem.fixable,
                ),
            });
        }
    }
    match format {
        LintFormat::Text | LintFormat::Github => {
            items.iter().map(|item| format!("{item}\n")).collect()
        }
        LintFormat::Json => format!("[{}]\n", items.join(",")),
        LintFormat::Sarif => format!("{}\n", sarif_document(rules, &items)),
    }
}
