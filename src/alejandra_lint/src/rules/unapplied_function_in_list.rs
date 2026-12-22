//! `unapplied-function-in-list`: `[ import ./a.nix ]`, a function and its
//! argument that became two elements of a list, because the parentheses are
//! missing.
//!
//! A list of functions is normal Nix, so a function is reported only when
//! what follows it is clearly its argument.

use rnix::ast;
use rnix::ast::HasEntry;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::literals::is_defined;
use super::literals::peel;
use super::report::diagnostic;
use crate::diagnostic::Diagnostic;
use crate::scope::static_name;
use crate::scope::Analysis;

const FETCHERS: &[&str] = &[
    "fetchCrate",
    "fetchFromBitbucket",
    "fetchFromGitHub",
    "fetchFromGitLab",
    "fetchFromGitea",
    "fetchFromSourcehut",
    "fetchPypi",
    "fetchgit",
    "fetchpatch",
    "fetchpatch2",
    "fetchurl",
    "fetchzip",
];

/// The attributes that the argument of a fetcher has.
const FETCHER_ATTRIBUTES: &[&str] =
    &["hash", "owner", "repo", "rev", "sha256", "url", "urls"];

/// The parts of a name or of a selection of names: `lib.optionals`.
fn path(expr: &ast::Expr) -> Option<Vec<String>> {
    match expr {
        ast::Expr::Ident(ident) => {
            Some(vec![ident.ident_token()?.text().to_string()])
        }
        ast::Expr::Select(select) if select.default_expr().is_none() => {
            let mut parts = path(&select.expr()?)?;
            for attr in select.attrpath()?.attrs() {
                parts.push(static_name(&attr)?.0);
            }
            Some(parts)
        }
        _ => None,
    }
}

fn is_path(expr: &ast::Expr) -> bool {
    matches!(
        expr,
        ast::Expr::PathAbs(_)
            | ast::Expr::PathRel(_)
            | ast::Expr::PathHome(_)
            | ast::Expr::PathSearch(_)
    )
}

fn is_lambda(expr: &ast::Expr) -> bool {
    matches!(peel(expr.clone()), ast::Expr::Lambda(_))
}

/// A set such as `{ url = "..."; hash = "..."; }`.
fn is_fetcher_argument(expr: &ast::Expr) -> bool {
    let ast::Expr::AttrSet(set) = expr else { return false };
    set.attrpath_values().any(|value| {
        value
            .attrpath()
            .and_then(|path| path.attrs().next())
            .and_then(|attr| static_name(&attr))
            .is_some_and(|(name, _)| {
                FETCHER_ATTRIBUTES.contains(&name.as_str())
            })
    })
}

/// A name such as `stdenv.isLinux` or `cfg.enable`.
fn is_condition(expr: &ast::Expr) -> bool {
    path(expr).and_then(|mut parts| parts.pop()).is_some_and(|name| {
        let flag = |prefix: &str| {
            name.strip_prefix(prefix).is_some_and(|rest| {
                rest.starts_with(|next: char| next.is_ascii_uppercase())
            })
        };
        flag("is")
            || flag("has")
            || flag("enable")
            || flag("with")
            || name == "enable"
            || name.ends_with("Support")
    })
}

/// The function, when `rest` shows that the list was meant to call it.
fn unapplied(
    function: &ast::Expr,
    rest: &[ast::Expr],
    has_string: bool,
    analysis: &Analysis,
) -> Option<String> {
    let parts = path(function)?;
    let (name, prefix) = parts.split_last()?;
    let argument = rest.first()?;
    // `import`, `map` and `toString` of Nix
    let builtin = match prefix {
        [] => !is_defined(name, analysis),
        [set] => set == "builtins",
        _ => false,
    };
    // A function of the library of nixpkgs, also inside `with lib;`
    let library =
        matches!(prefix, [] | [_]) && prefix.iter().all(|set| set == "lib");

    let is_call = match name.as_str() {
        "import" => builtin && is_path(argument),
        "map" => {
            // `[ map (x: x) list ]`, not a list of functions
            builtin
                && is_lambda(argument)
                && rest.get(1).is_some_and(|next| !is_lambda(next))
        }
        // `[ "--port" toString cfg.port ]`, the arguments of a command
        "toString" => {
            builtin
                && has_string
                && match argument {
                    ast::Expr::Literal(_) => true,
                    ast::Expr::Select(_) => {
                        path(argument).is_some_and(|parts| {
                            !matches!(parts[0].as_str(), "builtins" | "lib")
                        })
                    }
                    _ => false,
                }
        }
        "callPackage" => is_path(argument),
        "optionals" => {
            library && matches!(rest.get(1), Some(ast::Expr::List(_)))
        }
        "optional" => library && is_condition(argument) && rest.len() > 1,
        fetcher => FETCHERS.contains(&fetcher) && is_fetcher_argument(argument),
    };
    is_call.then(|| parts.join("."))
}

pub(super) fn check(node: &SyntaxNode, analysis: &Analysis) -> Vec<Diagnostic> {
    let Some(list) = ast::List::cast(node.clone()) else {
        return Vec::new();
    };
    let items: Vec<ast::Expr> = list.items().collect();
    let has_string = items.iter().any(|item| matches!(item, ast::Expr::Str(_)));

    // Once per list: what follows the first one is often wrong too
    items
        .iter()
        .enumerate()
        .find_map(|(index, item)| {
            let name =
                unapplied(item, &items[index + 1..], has_string, analysis)?;
            Some(diagnostic(
                "unapplied-function-in-list",
                item.syntax().text_range(),
                format!(
                    "`{name}` and its argument are two elements of this list, \
                     parentheses are missing"
                ),
                None,
            ))
        })
        .into_iter()
        .collect()
}
