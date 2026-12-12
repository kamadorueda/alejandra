//! `duplicate-attribute`: an attribute that is defined twice is an error in
//! Nix.

use std::collections::HashMap;

use rnix::ast;
use rnix::ast::HasEntry;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;
use crate::scope;

/// What Nix knows about an attribute while it reads the definitions.
enum Defined {
    /// `a = 1;`
    Value,
    /// `a.b = 1;` or `a = { b = 1; };`: more definitions can be merged in.
    Set(HashMap<String, Defined>),
}

/// The definitions of a set, `let` or legacy `let`.
fn entries_of(node: &SyntaxNode) -> Vec<ast::Entry> {
    match node.kind() {
        SyntaxKind::NODE_ATTR_SET => {
            ast::AttrSet::cast(node.clone()).map(|n| n.entries().collect())
        }
        SyntaxKind::NODE_LET_IN => {
            ast::LetIn::cast(node.clone()).map(|n| n.entries().collect())
        }
        _ => ast::LegacyLet::cast(node.clone()).map(|n| n.entries().collect()),
    }
    .unwrap_or_default()
}

/// Defines `path` in `defined`. Returns the first path that Nix refuses.
///
/// Nix merges attribute sets that are written as `{ ... }`:
/// `{ a = { x = 1; }; a = { y = 2; }; a.z = 3; }` is fine,
/// `{ a = 1; a = 2; }` and `{ a = 1; a.b = 2; }` are errors.
fn define(
    defined: &mut HashMap<String, Defined>,
    path: &[String],
    value: Option<ast::Expr>,
) -> Option<Vec<String>> {
    let (first, rest) = path.split_first()?;

    if !rest.is_empty() {
        let entry = defined
            .entry(first.clone())
            .or_insert_with(|| Defined::Set(HashMap::new()));
        return match entry {
            Defined::Value => Some(vec![first.clone()]),
            Defined::Set(inner) => define(inner, rest, value).map(|mut bad| {
                bad.insert(0, first.clone());
                bad
            }),
        };
    }

    // `(...)` around a set does not matter to Nix
    let mut value = value;
    while let Some(ast::Expr::Paren(paren)) = value {
        value = paren.expr();
    }

    match value {
        Some(ast::Expr::AttrSet(set)) => {
            let entry = defined
                .entry(first.clone())
                .or_insert_with(|| Defined::Set(HashMap::new()));
            let Defined::Set(inner) = entry else {
                return Some(vec![first.clone()]);
            };
            for (inner_path, inner_value) in
                definitions(&set.entries().collect())
            {
                if let Some(mut bad) = define(inner, &inner_path, inner_value) {
                    bad.insert(0, first.clone());
                    return Some(bad);
                }
            }
            None
        }
        _ => {
            if defined.contains_key(first) {
                Some(vec![first.clone()])
            } else {
                defined.insert(first.clone(), Defined::Value);
                None
            }
        }
    }
}

/// The paths that entries define, and their values (`None` for `inherit`).
/// Entries with a name that Nix computes (`${...}`) are skipped.
fn definitions(
    entries: &Vec<ast::Entry>,
) -> Vec<(Vec<String>, Option<ast::Expr>)> {
    let mut out = Vec::new();
    for entry in entries {
        match entry {
            ast::Entry::AttrpathValue(attrpath_value) => {
                let Some(attrpath) = attrpath_value.attrpath() else {
                    continue;
                };
                let names: Option<Vec<String>> = attrpath
                    .attrs()
                    .map(|attr| scope::static_name(&attr).map(|(n, _)| n))
                    .collect();
                if let Some(names) = names {
                    out.push((names, attrpath_value.value()));
                }
            }
            ast::Entry::Inherit(inherit) => {
                for attr in inherit.attrs() {
                    if let Some((name, _)) = scope::static_name(&attr) {
                        out.push((vec![name], None));
                    }
                }
            }
        }
    }
    out
}

/// For a set, `let` or legacy `let`.
pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let entries = entries_of(node);
    let mut defined = HashMap::new();

    for entry in &entries {
        let one = vec![entry.clone()];
        let range = match entry {
            ast::Entry::AttrpathValue(value) => {
                value.attrpath().map_or(entry.syntax().text_range(), |a| {
                    a.syntax().text_range()
                })
            }
            ast::Entry::Inherit(inherit) => inherit.syntax().text_range(),
        };
        for (path, value) in definitions(&one) {
            if let Some(bad) = define(&mut defined, &path, value) {
                diagnostics.push(diagnostic(
                    "duplicate-attribute",
                    range,
                    format!(
                        "the attribute `{}` is defined twice",
                        bad.join(".")
                    ),
                    None,
                ));
            }
        }
    }

    diagnostics
}
