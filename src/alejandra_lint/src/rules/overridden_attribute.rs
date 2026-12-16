//! `overridden-attribute`: `{ a = 1; } // { a = 2; }`. The `a` of the left
//! set is never in the result.

use std::collections::HashSet;

use rnix::ast;
use rnix::ast::BinOpKind;
use rnix::ast::HasEntry;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use crate::diagnostic::Diagnostic;
use crate::scope;

/// `(x)` is `x`
fn peel(expr: ast::Expr) -> ast::Expr {
    match expr {
        ast::Expr::Paren(paren) => match paren.expr() {
            Some(inner) => peel(inner),
            None => ast::Expr::Paren(paren),
        },
        other => other,
    }
}

/// The first name of each attribute that a set defines, when it is written
/// in the code.
fn names_of_set(set: &ast::AttrSet) -> Vec<(String, rnix::TextRange)> {
    let mut names = Vec::new();
    for entry in set.entries() {
        match entry {
            ast::Entry::AttrpathValue(attrpath_value) => {
                if let Some(name) = attrpath_value
                    .attrpath()
                    .and_then(|attrpath| attrpath.attrs().next())
                    .and_then(|attr| scope::static_name(&attr))
                {
                    names.push(name);
                }
            }
            ast::Entry::Inherit(inherit) => {
                for attr in inherit.attrs() {
                    if let Some(name) = scope::static_name(&attr) {
                        names.push(name);
                    }
                }
            }
        }
    }
    names
}

/// The names that the result of `expr` has for sure, because a set that is
/// written in the code defines them.
fn certain_names(expr: ast::Expr, out: &mut HashSet<String>) {
    match peel(expr) {
        ast::Expr::AttrSet(set) => {
            out.extend(names_of_set(&set).into_iter().map(|(name, _)| name));
        }
        ast::Expr::BinOp(binary)
            if binary.operator() == Some(BinOpKind::Update) =>
        {
            if let Some(lhs) = binary.lhs() {
                certain_names(lhs, out);
            }
            if let Some(rhs) = binary.rhs() {
                certain_names(rhs, out);
            }
        }
        _ => {}
    }
}

pub(super) fn check(node: &SyntaxNode) -> Vec<Diagnostic> {
    let Some(binary) = ast::BinOp::cast(node.clone()) else {
        return Vec::new();
    };
    if binary.operator() != Some(BinOpKind::Update) {
        return Vec::new();
    }
    let (Some(lhs), Some(rhs)) = (binary.lhs(), binary.rhs()) else {
        return Vec::new();
    };
    // A `rec` set can read its own names, so they are not dead
    let ast::Expr::AttrSet(set) = peel(lhs) else { return Vec::new() };
    if set.rec_token().is_some() {
        return Vec::new();
    }
    let mut overriding = HashSet::new();
    certain_names(rhs, &mut overriding);

    let mut reported = HashSet::new();
    let mut diagnostics = Vec::new();
    for (name, range) in names_of_set(&set) {
        if overriding.contains(&name) && reported.insert(name.clone()) {
            diagnostics.push(diagnostic(
                "overridden-attribute",
                range,
                format!(
                    "`{name}` is replaced by the set on the right of `//`, \
                     this value is never used"
                ),
                None,
            ));
        }
    }
    diagnostics
}
