//! `fetch-git-no-rev`: `builtins.fetchGit` of a remote repository without
//! `rev` gets whatever the remote has now.

use rnix::ast;
use rowan::ast::AstNode;

use super::fetchers::plain_string;
use super::fetchers::set_attribute;
use super::fetchers::set_defines;
use super::fetchers::Call;
use super::report::diagnostic;
use crate::diagnostic::Diagnostic;

pub(super) fn check(call: &Call) -> Vec<Diagnostic> {
    if !call.is_builtin || call.name != "fetchGit" {
        return Vec::new();
    }

    let remote = |url: &str| {
        !(url.starts_with(['/', '.', '~'])
            || url.starts_with("file:")
            || url.starts_with("git+file:")
            || url.contains("${"))
    };
    let unpinned = match (&call.argument, &call.set) {
        (_, Some(set)) => {
            !set_defines(set, "rev")
                && set_attribute(set, "url")
                    .and_then(|url| plain_string(&url))
                    .is_some_and(|url| remote(&url))
        }
        (string @ ast::Expr::Str(_), _) => {
            plain_string(string).is_some_and(|url| remote(&url))
        }
        _ => false,
    };
    if !unpinned {
        return Vec::new();
    }
    vec![diagnostic(
        "fetch-git-no-rev",
        call.callee.syntax().text_range(),
        "`builtins.fetchGit` without `rev` gets whatever the remote has now"
            .to_string(),
        None,
    )]
}
