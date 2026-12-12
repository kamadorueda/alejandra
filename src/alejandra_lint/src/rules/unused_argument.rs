//! `unused-argument`: a name of a pattern (`{ a, ... }@all:`) that nothing
//! uses.

use rnix::ast;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::comments::mentioned_in_comments;
use super::edits::remove_pattern_bind;
use super::edits::remove_pattern_entry;
use super::report::diagnostic;
use crate::diagnostic::Diagnostic;
use crate::scope;
use crate::scope::BindingKind;

pub(super) fn check(
    source: &str,
    analysis: &scope::Analysis,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for binding in &analysis.bindings {
        // Positional arguments (`x: ...`) are not reported: `final: prev:`,
        // `finalAttrs:` and `name: value:` are named on purpose, to document
        // the callback, even when they are unused.
        if !matches!(
            binding.kind,
            BindingKind::PatternEntry | BindingKind::PatternBind
        ) || binding.name.starts_with('_')
            || binding.is_used()
        {
            continue;
        }
        let definition = &binding.definitions[0];

        // `{ a, ... }@args: args.a` reads `a` through `args`
        if binding.kind == BindingKind::PatternEntry
            && analysis.bindings.iter().any(|other| {
                other.kind == BindingKind::PatternBind
                    && other.owner == binding.owner
                    && other.is_used()
            })
        {
            continue;
        }

        // `{ a, b }:` without `...` accepts exactly these names: the
        // callers pass them by name, and removing one breaks them. Such a
        // function is often an interface (a callback, data, a validator, a
        // file that a tool calls), so it is not reported.
        if binding.kind == BindingKind::PatternEntry
            && !has_ellipsis(&binding.owner)
        {
            continue;
        }

        // `{ a ? 1, ... }`: an optional argument is an interface that
        // callers can set
        if binding.kind == BindingKind::PatternEntry
            && ast::PatEntry::cast(binding.definitions[0].node.clone())
                .is_some_and(|entry| entry.default().is_some())
        {
            continue;
        }

        // A comment that mentions it: the code that uses it is commented out
        if mentioned_in_comments(source, &binding.name) {
            continue;
        }

        let fix = match binding.kind {
            BindingKind::PatternEntry => {
                remove_pattern_entry(source, &binding.owner, &definition.node)
            }
            _ => remove_pattern_bind(source, &definition.node),
        };

        let what = match binding.kind {
            BindingKind::PatternBind => "pattern binding",
            _ => "argument",
        };
        diagnostics.push(diagnostic(
            "unused-argument",
            definition.name_range,
            format!("the {what} `{}` is never used", binding.name),
            fix,
        ));
    }

    diagnostics
}

fn has_ellipsis(lambda: &SyntaxNode) -> bool {
    ast::Lambda::cast(lambda.clone()).is_some_and(|lambda| {
        matches!(
            lambda.param(),
            Some(ast::Param::Pattern(pattern)) if pattern.ellipsis_token().is_some()
        )
    })
}
