//! What the `fetch-*` rules share: how to read a call to a function that
//! downloads something.

use rnix::ast;
use rnix::NodeOrToken;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use crate::scope;

/// Functions that download something, by the last name of the callee
/// (`fetchurl`, `pkgs.fetchurl`, `builtins.fetchTarball`).
const FETCHERS: &[&str] = &[
    "fetchurl",
    "fetchzip",
    "fetchgit",
    "fetchhg",
    "fetchsvn",
    "fetchpatch",
    "fetchpatch2",
    "fetchFromGitHub",
    "fetchFromGitLab",
    "fetchFromGitea",
    "fetchFromBitbucket",
    "fetchFromSourcehut",
    "fetchFromGitiles",
    "fetchTarball",
    "fetchGit",
];

/// The attributes of a fetcher that hold a hash.
pub(super) const HASH_ATTRIBUTES: &[&str] =
    &["hash", "sha256", "sha512", "sha1", "md5", "outputHash"];

const FAKE_HASHES: &[&str] =
    &["fakeHash", "fakeSha256", "fakeSha512", "fakeSha1", "fakeMd5"];

/// A call to a fetcher: `fetchurl { ... }`, `builtins.fetchGit "..."`.
pub(super) struct Call {
    /// The last name of the callee: `fetchurl` in `pkgs.fetchurl`.
    pub(super) name:       String,
    /// The function that is called.
    pub(super) callee:     ast::Expr,
    /// The argument, without the parentheses around it.
    pub(super) argument:   ast::Expr,
    /// The argument, if it is a set (not `rec`) written in the code.
    pub(super) set:        Option<ast::AttrSet>,
    /// Is it the function of Nix (`builtins.fetchTarball`), not one that
    /// the file or nixpkgs defines?
    pub(super) is_builtin: bool,
}

impl Call {
    /// `None` if the node is not a call to a fetcher.
    pub(super) fn parse(
        node: &SyntaxNode,
        analysis: &scope::Analysis,
    ) -> Option<Call> {
        let apply = ast::Apply::cast(node.clone())?;
        let (Some(callee), Some(argument)) = (apply.lambda(), apply.argument())
        else {
            return None;
        };
        let path = name_path(&callee)?;
        let last = path.last()?.as_str();
        if !FETCHERS.contains(&last) {
            return None;
        }
        let shadowed = |name: &str| {
            analysis.bindings.iter().any(|binding| binding.name == name)
        };
        // `builtins.fetchTarball`, or the global `fetchTarball`: the same
        // function when nothing defines the name in the file. (`fetchurl`
        // alone is the nixpkgs one, not the builtin.)
        let is_builtin = match path.as_slice() {
            [first, _] => first == "builtins" && !shadowed("builtins"),
            [_] => {
                matches!(last, "fetchTarball" | "fetchGit") && !shadowed(last)
            }
            _ => false,
        };

        let argument = {
            let mut argument = argument;
            while let ast::Expr::Paren(paren) = &argument {
                argument = paren.expr()?;
            }
            argument
        };
        let set = match &argument {
            ast::Expr::AttrSet(set) if set.rec_token().is_none() => {
                Some(set.clone())
            }
            _ => None,
        };

        Some(Call { name: last.to_string(), callee, argument, set, is_builtin })
    }
}

/// `a`, `a.b.c`. Nothing else (no `or`, no `${}`).
fn name_path(expr: &ast::Expr) -> Option<Vec<String>> {
    match expr {
        ast::Expr::Ident(ident) => {
            Some(vec![ident.ident_token()?.text().to_string()])
        }
        ast::Expr::Select(select) => {
            if select.default_expr().is_some() {
                return None;
            }
            let mut path = name_path(&select.expr()?)?;
            for attr in select.attrpath()?.attrs() {
                path.push(scope::static_name(&attr)?.0);
            }
            Some(path)
        }
        ast::Expr::Paren(paren) => name_path(&paren.expr()?),
        _ => None,
    }
}

/// The text of a string without `${}`.
pub(super) fn plain_string(expr: &ast::Expr) -> Option<String> {
    let ast::Expr::Str(string) = expr else { return None };
    let mut content = String::new();
    for element in string.syntax().children_with_tokens() {
        match element {
            NodeOrToken::Node(_) => return None,
            NodeOrToken::Token(token) => {
                if token.kind() == SyntaxKind::TOKEN_STRING_CONTENT {
                    content.push_str(token.text());
                }
            }
        }
    }
    Some(content)
}

/// The value of `name = value;` in a set that is written in the code.
pub(super) fn set_attribute(
    set: &ast::AttrSet,
    name: &str,
) -> Option<ast::Expr> {
    use rnix::ast::HasEntry;

    set.entries().find_map(|entry| match entry {
        ast::Entry::AttrpathValue(entry) => {
            let attrpath = entry.attrpath()?;
            let mut attrs = attrpath.attrs();
            let first = attrs.next()?;
            (attrs.next().is_none()
                && scope::static_name(&first).is_some_and(|(n, _)| n == name))
            .then(|| entry.value())
            .flatten()
        }
        ast::Entry::Inherit(_) => None,
    })
}

/// Does the set define `name`, even with `inherit` or `name.x = ...`?
pub(super) fn set_defines(set: &ast::AttrSet, name: &str) -> bool {
    use rnix::ast::HasEntry;

    set.entries().any(|entry| match entry {
        ast::Entry::AttrpathValue(entry) => {
            entry.attrpath().and_then(|path| path.attrs().next()).is_none_or(
                |first| {
                    // a name that Nix computes could be anything
                    scope::static_name(&first).is_none_or(|(n, _)| n == name)
                },
            )
        }
        ast::Entry::Inherit(inherit) => inherit.attrs().any(|attr| {
            scope::static_name(&attr).is_none_or(|(n, _)| n == name)
        }),
    })
}

/// The hash is a placeholder: `lib.fakeHash`, `""`, all zeros.
pub(super) fn is_fake_hash(value: &ast::Expr) -> bool {
    if let Some(path) = name_path(value) {
        return path
            .last()
            .is_some_and(|name| FAKE_HASHES.contains(&name.as_str()));
    }
    let Some(text) = plain_string(value) else { return false };
    if text.is_empty() {
        return true;
    }
    let body = ["sha256-", "sha512-", "sha1-", "md5-"]
        .iter()
        .find_map(|prefix| text.strip_prefix(prefix))
        .unwrap_or(&text);
    let body = body.trim_end_matches('=');
    // sha1 has 27 base64 characters, the others more
    body.len() >= 27
        && (body.chars().all(|c| c == '0') || body.chars().all(|c| c == 'A'))
}
