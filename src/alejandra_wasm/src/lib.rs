use std::panic;

use alejandra::config;
use alejandra::format::Status;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() -> Result<(), JsValue> {
    panic::set_hook(Box::new(console_error_panic_hook::hook));
    Ok(())
}

#[wasm_bindgen]
pub fn format(
    before: String,
    path: String,
    config_json: Option<String>,
) -> Result<String, String> {
    let cfg: config::Config = match config_json {
        Some(json) => serde_json::from_str(&json)
            .map_err(|e| format!("InvalidConfig: {}", e))?,
        None => Default::default(),
    };

    let (status, after) =
        alejandra::format::in_memory(path.clone(), before, cfg);
    match status {
        Status::Changed(_) => Ok(after),
        Status::Error(error) => Err(format!("{}: {}", path, error)),
    }
}

/// Lints `source` and returns the problems as a JSON array:
/// `[{"rule", "message", "line", "column", "fixable"}]`.
#[wasm_bindgen]
pub fn lint(source: String) -> Result<String, String> {
    let diagnostics = alejandra_lint::lint(&source)?;
    let items: Vec<serde_json::Value> = diagnostics
        .iter()
        .map(|d| {
            let (line, column) = d.line_and_column(&source);
            serde_json::json!({
                "rule": d.rule,
                "message": d.message,
                "line": line,
                "column": column,
                "fixable": d.fix.is_some(),
            })
        })
        .collect();
    Ok(serde_json::Value::Array(items).to_string())
}

/// Applies the safe fixes of the linter and returns the new code.
#[wasm_bindgen]
pub fn lint_fix(source: String) -> Result<String, String> {
    alejandra_lint::fix(&source).map(|(fixed, _)| fixed)
}

/// The names of all the lint rules, as a JSON array of strings.
#[wasm_bindgen]
pub fn lint_rules() -> String {
    serde_json::json!(alejandra_lint::RULES).to_string()
}

#[cfg(test)]
mod tests {
    use super::format;
    use super::lint;
    use super::lint_fix;
    use super::lint_rules;

    #[test]
    fn lint_rules_lists_every_rule() {
        let rules: Vec<String> =
            serde_json::from_str(&lint_rules()).unwrap();
        assert_eq!(rules.len(), alejandra_lint::RULES.len());
        assert!(rules.iter().any(|rule| rule == "unused-binding"));
    }

    #[test]
    fn lint_reports_unused_binding() {
        let json = lint("let a = 1; in 2".to_owned()).unwrap();
        assert!(json.contains("unused-binding"));
        assert!(json.contains("\"fixable\":true"));
    }

    #[test]
    fn lint_fix_removes_unused_binding() {
        assert_eq!(lint_fix("let a = 1; in 2".to_owned()).unwrap(), "2");
    }

    #[test]
    fn format_propagates_invalid_nix_error_with_path() {
        let error =
            format("{ invalid".to_owned(), "example.nix".to_owned(), None)
                .expect_err("invalid Nix should fail");
        assert!(error.starts_with("example.nix: "));
        assert!(error.contains("wanted any of"));
    }
}
