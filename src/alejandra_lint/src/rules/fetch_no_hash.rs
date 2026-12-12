//! `fetch-no-hash`: `builtins.fetchTarball` and `builtins.fetchurl` without
//! `sha256` are not pinned.

use rnix::ast;
use rowan::ast::AstNode;

use super::fetchers::set_defines;
use super::fetchers::Call;
use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

pub(super) fn check(call: &Call) -> Vec<Diagnostic> {
    if !call.is_builtin
        || !matches!(call.name.as_str(), "fetchTarball" | "fetchurl")
    {
        return Vec::new();
    }

    // only when we see the whole argument
    let known = match (&call.argument, &call.set) {
        (_, Some(set)) => !set_defines(set, "sha256"),
        (ast::Expr::Str(_), _) => true,
        _ => false,
    };
    if !known {
        return Vec::new();
    }
    vec![diagnostic(
        "fetch-no-hash",
        call.callee.syntax().text_range(),
        format!("`builtins.{}` without `sha256` is not pinned", call.name),
        None,
    )]
}
