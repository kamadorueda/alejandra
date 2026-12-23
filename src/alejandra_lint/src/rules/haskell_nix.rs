//! Files that the haskell.nix tools write. They have no header that says so,
//! and projects commit them, so they are recognized by what is in them.

use rnix::ast;
use rnix::ast::HasEntry;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

pub(super) fn is_generated(root: &SyntaxNode) -> bool {
    let Some(mut expr) = ast::Root::cast(root.clone()).and_then(|r| r.expr())
    else {
        return false;
    };
    // `cabal-to-nix` may put helpers in a `let` around the function
    while let ast::Expr::LetIn(let_in) = expr {
        let Some(body) = let_in.body() else { return false };
        expr = body;
    }
    match expr {
        ast::Expr::Lambda(lambda) => is_package(&lambda),
        ast::Expr::AttrSet(set) => is_plan(&set),
        _ => false,
    }
}

/// A package, as `cabal-to-nix` writes it:
/// `{ hsPkgs, pkgconfPkgs, ... }: { package = { specVersion = ...; }; }`
fn is_package(lambda: &ast::Lambda) -> bool {
    let Some(ast::Param::Pattern(pattern)) = lambda.param() else {
        return false;
    };
    let takes = |name: &str| {
        pattern.pat_entries().any(|entry| {
            entry.ident().is_some_and(|ident| ident.to_string() == name)
        })
    };
    takes("hsPkgs")
        && takes("pkgconfPkgs")
        && lambda.syntax().descendants().any(|node| {
            node.kind() == SyntaxKind::NODE_ATTRPATH
                && node.to_string() == "specVersion"
        })
}

/// A plan, as `plan-to-nix` and `stack-to-nix` write it:
/// `{ extras = hackage: ...; modules = [ ... ]; }`
fn is_plan(set: &ast::AttrSet) -> bool {
    let value = |name: &str| {
        set.attrpath_values().find_map(|entry| {
            (entry.attrpath()?.to_string() == name).then(|| entry.value())?
        })
    };
    let Some(ast::Expr::Lambda(extras)) = value("extras") else {
        return false;
    };
    matches!(
        extras.param(),
        Some(ast::Param::IdentParam(param))
            if matches!(param.to_string().as_str(), "hackage" | "_hackage")
    ) && value("modules").is_some()
}
