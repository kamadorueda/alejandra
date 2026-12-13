//! `useless-rec`: a `rec { }` set where no attribute reads another one.

use rnix::ast;
use rnix::ast::HasEntry;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::report::diagnostic;
use super::report::span;
use crate::diagnostic::Diagnostic;
use crate::diagnostic::Edit;
use crate::scope;
use crate::scope::BindingKind;

pub(super) fn check(
    node: &SyntaxNode,
    analysis: &scope::Analysis,
) -> Vec<Diagnostic> {
    let Some(set) = ast::AttrSet::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(rec) = set.rec_token() else { return Vec::new() };

    // Names that are only known at run time (`${x} = 1;`) can be read
    let all_static = set.entries().all(|entry| match entry {
        ast::Entry::AttrpathValue(attrpath_value) => attrpath_value
            .attrpath()
            .and_then(|attrpath| attrpath.attrs().next())
            .is_some_and(|attr| scope::static_name(&attr).is_some()),
        ast::Entry::Inherit(inherit) => {
            inherit.attrs().all(|attr| scope::static_name(&attr).is_some())
        }
    });
    if !all_static || set.entries().next().is_none() {
        return Vec::new();
    }

    // `rec { __overrides = ...; }` is special for Nix
    let has_overrides = set.entries().any(|entry| match entry {
        ast::Entry::AttrpathValue(attrpath_value) => attrpath_value
            .attrpath()
            .and_then(|attrpath| attrpath.attrs().next())
            .and_then(|attr| scope::static_name(&attr))
            .is_some_and(|(name, _)| name == "__overrides"),
        ast::Entry::Inherit(_) => false,
    });
    if has_overrides {
        return Vec::new();
    }

    // Nix merges `{ a = rec { b = c; }; a.c = 1; }`, and the `rec` reads `c`
    if is_merged(node) {
        return Vec::new();
    }

    let read = analysis.bindings.iter().any(|binding| {
        binding.kind == BindingKind::Export
            && binding.owner == *node
            && !binding.uses.is_empty()
    });
    if read {
        return Vec::new();
    }

    // Remove `rec` and the spaces after it
    let (start, end) = span(rec.text_range());
    let source = node.to_string();
    let offset = usize::from(node.text_range().start());
    let after = &source[end - offset..];
    let spaces = after.len() - after.trim_start_matches(' ').len();
    let fix = (!after.trim_start().starts_with('#'))
        .then(|| vec![Edit { start, end: end + spaces, text: String::new() }]);

    vec![diagnostic(
        "useless-rec",
        rec.text_range(),
        "no attribute of this set reads another one, remove `rec`".to_string(),
        fix,
    )]
}

/// Is the set the value of an attribute that is defined more than once?
fn is_merged(node: &SyntaxNode) -> bool {
    let Some(parent) = node.parent() else { return false };
    let Some(entry) = ast::AttrpathValue::cast(parent.clone()) else {
        return false;
    };
    let Some(container) = parent.parent() else { return false };
    let first = |attrpath_value: &ast::AttrpathValue| {
        attrpath_value
            .attrpath()
            .and_then(|attrpath| attrpath.attrs().next())
            .and_then(|attr| scope::static_name(&attr))
            .map(|(name, _)| name)
    };
    let Some(name) = first(&entry) else { return true };
    container
        .children()
        .filter_map(ast::AttrpathValue::cast)
        .filter(|other| first(other).as_ref() == Some(&name))
        .count()
        > 1
}
