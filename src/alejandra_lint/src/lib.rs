//! The linter of [Alejandra](https://github.com/kamadorueda/alejandra).
//!
//! Every rule flags a real issue at least 95% of the time: a rule that is
//! noisy is removed, not configured.
#![deny(missing_docs)]

mod diagnostic;
mod fix;
mod globals;
mod pragma;
mod rules;
mod scope;

pub use diagnostic::Diagnostic;
pub use diagnostic::Edit;
pub use fix::fix;
pub use rules::RULES;

/// Lints the Nix code in `source`.
///
/// Returns the diagnostics sorted by position,
/// or an error if the code does not parse.
pub fn lint(source: &str) -> Result<Vec<Diagnostic>, String> {
    let parse = rnix::Root::parse(source);
    if let Some(error) = parse.errors().first() {
        return Err(error.to_string());
    }
    let root = parse.syntax();

    let mut diagnostics = rules::run(&root);
    diagnostics.sort_by_key(|diagnostic| (diagnostic.start, diagnostic.end));
    Ok(pragma::filter(source, &root, diagnostics))
}
