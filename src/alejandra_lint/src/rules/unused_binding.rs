//! `unused-binding`: a name of a `let` that nothing uses.

use rnix::ast;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::comments::mentioned_in_comments;
use super::comments::under_debug_comment;
use super::edits::remove_inherit_name;
use super::edits::remove_statement;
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
        if !matches!(
            binding.kind,
            BindingKind::LetEntry | BindingKind::LetInherit
        ) || binding.name.starts_with('_')
            || binding.is_used()
        {
            continue;
        }

        // A name that a comment mentions is kept for code that is commented
        // out, or for debugging
        if mentioned_in_comments(source, &binding.name)
            || binding.name.to_lowercase().contains("debug")
            || binding
                .definitions
                .iter()
                .any(|definition| under_debug_comment(&definition.node))
        {
            continue;
        }

        // `stdenv = throw "use effectiveStdenv";` makes any use of the name
        // an error on purpose
        if binding.kind == BindingKind::LetEntry
            && binding
                .definitions
                .iter()
                .any(|definition| is_poison(&definition.node))
        {
            continue;
        }

        let mut edits = Some(Vec::new());
        for definition in &binding.definitions {
            let fix = match binding.kind {
                BindingKind::LetEntry => {
                    remove_statement(source, &definition.node)
                }
                _ => remove_inherit_name(
                    source,
                    &definition.node,
                    definition.name_range,
                ),
            };
            match (edits.as_mut(), fix) {
                (Some(all), Some(fix)) => all.extend(fix),
                _ => edits = None,
            }
        }

        diagnostics.push(diagnostic(
            "unused-binding",
            binding.definitions[0].name_range,
            format!("`{}` is defined in a `let` but never used", binding.name),
            edits,
        ));
    }

    diagnostics
}

/// `a = throw "...";` or `a = abort "...";`
fn is_poison(definition: &SyntaxNode) -> bool {
    let Some(attrpath_value) = ast::AttrpathValue::cast(definition.clone())
    else {
        return false;
    };
    let Some(ast::Expr::Apply(apply)) = attrpath_value.value() else {
        return false;
    };
    matches!(
        apply.lambda(),
        Some(ast::Expr::Ident(ident))
            if ident.ident_token().is_some_and(|token| {
                matches!(token.text(), "throw" | "abort")
            })
    )
}
