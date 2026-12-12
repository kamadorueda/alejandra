//! The rules.
//!
//! A rule is in this file only if it flags a real issue at least 95% of the
//! time. See `docs/linter.md`.

use std::collections::HashMap;

use rnix::ast;
use rnix::ast::HasEntry;
use rnix::NodeOrToken;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rnix::TextRange;
use rowan::ast::AstNode;

use crate::diagnostic::Diagnostic;
use crate::diagnostic::Edit;
use crate::scope;
use crate::scope::BindingKind;

/// The names of all the rules.
pub const RULES: &[&str] = &[
    "unused-binding",
    "unused-argument",
    "undefined-variable",
    "duplicate-attribute",
    "empty-let-in",
    "unquoted-uri",
    "legacy-let",
    "deprecated-to-path",
    "fetch-fake-hash",
    "fetch-weak-hash",
    "fetch-no-hash",
    "fetch-git-no-rev",
];

fn span(range: TextRange) -> (usize, usize) {
    (usize::from(range.start()), usize::from(range.end()))
}

fn diagnostic(
    rule: &'static str,
    range: TextRange,
    message: String,
    fix: Option<Vec<Edit>>,
) -> Diagnostic {
    let (start, end) = span(range);
    Diagnostic { rule, message, start, end, fix }
}

pub(crate) fn run(root: &SyntaxNode) -> Vec<Diagnostic> {
    let source = root.to_string();
    let analysis = scope::analyze(root);

    let mut diagnostics = Vec::new();
    if !is_generated(&source) {
        unused_bindings(&source, &analysis, &mut diagnostics);
        unused_arguments(&source, &analysis, &mut diagnostics);
    }
    undefined_variables(&analysis, &mut diagnostics);

    for node in root.descendants() {
        match node.kind() {
            SyntaxKind::NODE_ATTR_SET
            | SyntaxKind::NODE_LET_IN
            | SyntaxKind::NODE_LEGACY_LET => {
                duplicate_attributes(&node, &mut diagnostics);
            }
            _ => {}
        }
        match node.kind() {
            SyntaxKind::NODE_LET_IN => {
                empty_let_in(&node, &mut diagnostics);
            }
            SyntaxKind::NODE_LITERAL => {
                unquoted_uri(&node, &mut diagnostics);
            }
            SyntaxKind::NODE_LEGACY_LET => {
                legacy_let(&node, &mut diagnostics);
            }
            SyntaxKind::NODE_SELECT => {
                deprecated_to_path(&node, &mut diagnostics);
            }
            SyntaxKind::NODE_APPLY => {
                fetcher_rules(&node, &analysis, &mut diagnostics);
            }
            _ => {}
        }
    }

    diagnostics
}

// Edits

fn has_comment(node: &SyntaxNode) -> bool {
    node.descendants_with_tokens()
        .any(|element| element.kind() == SyntaxKind::TOKEN_COMMENT)
}

/// A comment right before or right after the node would be left orphaned.
fn has_adjacent_comment(node: &SyntaxNode) -> bool {
    let is_comment = |element: Option<rnix::SyntaxElement>| {
        element
            .is_some_and(|element| element.kind() == SyntaxKind::TOKEN_COMMENT)
    };

    let mut previous = node.prev_sibling_or_token();
    while previous
        .as_ref()
        .is_some_and(|element| element.kind() == SyntaxKind::TOKEN_WHITESPACE)
    {
        previous = previous.and_then(|element| element.prev_sibling_or_token());
    }
    let mut next = node.next_sibling_or_token();
    while next
        .as_ref()
        .is_some_and(|element| element.kind() == SyntaxKind::TOKEN_WHITESPACE)
    {
        next = next.and_then(|element| element.next_sibling_or_token());
    }
    is_comment(previous) || is_comment(next)
}

/// Removes a statement (`a = 1;`, `inherit a;`) and the line it is on.
fn remove_statement(source: &str, node: &SyntaxNode) -> Option<Vec<Edit>> {
    if has_adjacent_comment(node) {
        return None;
    }
    let (start, end) = span(node.text_range());

    let line_start = source[..start].rfind('\n').map_or(0, |index| index + 1);
    let line_end =
        source[end..].find('\n').map_or(source.len(), |index| end + index);
    let alone = source[line_start..start].trim().is_empty()
        && source[end..line_end].trim().is_empty();

    let (start, end) = if alone {
        // The whole line, including its line break
        (line_start, (line_end + 1).min(source.len()))
    } else {
        // Inline: the statement and the spaces after it
        let spaces = source[end..]
            .find(|character: char| character != ' ')
            .unwrap_or(source.len() - end);
        (start, end + spaces)
    };

    Some(vec![Edit { start, end, text: String::new() }])
}

/// Removes one name of `inherit a b c;`, or the whole statement.
fn remove_inherit_name(
    source: &str,
    inherit: &SyntaxNode,
    name_range: TextRange,
) -> Option<Vec<Edit>> {
    let inherit_ast = ast::Inherit::cast(inherit.clone())?;
    if inherit_ast.attrs().count() <= 1 {
        return remove_statement(source, inherit);
    }

    // The name and the spaces after it, or before it if it is the last name
    let (start, end) = span(name_range);
    let spaces_after = source[end..]
        .find(|character: char| !character.is_whitespace())
        .unwrap_or(0);
    let next_is_name = !source[end + spaces_after..].starts_with(';');
    if next_is_name {
        if source[end..end + spaces_after].contains('\n') {
            return None;
        }
        return Some(vec![Edit {
            start,
            end: end + spaces_after,
            text: String::new(),
        }]);
    }
    let spaces_before =
        start - source[..start].trim_end_matches([' ', '\t']).len();
    if source[start - spaces_before..start].contains('\n') {
        return None;
    }
    Some(vec![Edit { start: start - spaces_before, end, text: String::new() }])
}

// Rules

fn unused_bindings(
    source: &str,
    analysis: &scope::Analysis,
    diagnostics: &mut Vec<Diagnostic>,
) {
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
}

/// Is `name` a word of a comment of the code?
fn mentioned_in_comments(source: &str, name: &str) -> bool {
    let name = name.to_lowercase();
    let name = name.as_str();
    let is_word = |text: &str, start: usize, end: usize| {
        let word_character = |character: char| {
            character.is_alphanumeric()
                || character == '_'
                || character == '-'
                || character == '\''
        };
        !text[..start].chars().next_back().is_some_and(word_character)
            && !text[end..].chars().next().is_some_and(word_character)
    };

    rnix::tokenize(source).into_iter().any(|(kind, text)| {
        let text = text.to_lowercase();
        kind == SyntaxKind::TOKEN_COMMENT
            && text
                .match_indices(name)
                .any(|(index, _)| is_word(&text, index, index + name.len()))
    })
}

/// A comment that says "debug" right before the definition.
fn under_debug_comment(definition: &SyntaxNode) -> bool {
    let mut previous = definition.prev_sibling_or_token();
    while let Some(element) = previous {
        match element.kind() {
            SyntaxKind::TOKEN_WHITESPACE => {
                if element.to_string().matches('\n').count() > 1 {
                    return false;
                }
            }
            SyntaxKind::TOKEN_COMMENT => {
                if element.to_string().to_lowercase().contains("debug") {
                    return true;
                }
            }
            SyntaxKind::NODE_ATTRPATH_VALUE | SyntaxKind::NODE_INHERIT => {}
            _ => return false,
        }
        previous = element.prev_sibling_or_token();
    }
    false
}

fn has_ellipsis(lambda: &SyntaxNode) -> bool {
    ast::Lambda::cast(lambda.clone()).is_some_and(|lambda| {
        matches!(
            lambda.param(),
            Some(ast::Param::Pattern(pattern)) if pattern.ellipsis_token().is_some()
        )
    })
}

/// Files that a tool writes: edits would be lost.
/// The header comment says so.
fn is_generated(source: &str) -> bool {
    let mut header = String::new();
    for (kind, text) in rnix::tokenize(source) {
        match kind {
            SyntaxKind::TOKEN_COMMENT => header.push_str(text),
            SyntaxKind::TOKEN_WHITESPACE => {}
            _ => break,
        }
        header.push('\n');
    }
    let header = header.to_lowercase();
    ["generated", "do not edit", "don't edit", "do not modify"]
        .iter()
        .any(|phrase| header.contains(phrase))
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

fn unused_arguments(
    source: &str,
    analysis: &scope::Analysis,
    diagnostics: &mut Vec<Diagnostic>,
) {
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
}

/// Removes `a,` or `, a` from a pattern. Only when the pattern has `...`,
/// otherwise callers that pass `a` would stop working.
fn remove_pattern_entry(
    source: &str,
    lambda: &SyntaxNode,
    entry: &SyntaxNode,
) -> Option<Vec<Edit>> {
    let lambda = ast::Lambda::cast(lambda.clone())?;
    let pattern = match lambda.param()? {
        ast::Param::Pattern(pattern) => pattern,
        ast::Param::IdentParam(_) => return None,
    };
    pattern.ellipsis_token()?;
    if has_adjacent_comment(entry)
        || pattern
            .syntax()
            .children_with_tokens()
            .any(|element| element.kind() == SyntaxKind::TOKEN_COMMENT)
    {
        return None;
    }

    let (start, end) = span(entry.text_range());
    // Is a comma after it? Then remove the entry, the comma and the spaces.
    let after = source[end..].trim_start();
    if let Some(rest) = after.strip_prefix(',') {
        let comma_end = source.len() - rest.len();
        let spaces = source[comma_end..]
            .find(|character: char| !character.is_whitespace())
            .unwrap_or(0);
        return Some(vec![Edit {
            start,
            end: comma_end + spaces,
            text: String::new(),
        }]);
    }
    // The last name: remove the comma before it
    let before = source[..start].trim_end();
    before.ends_with(',').then(|| {
        vec![Edit { start: before.len() - 1, end, text: String::new() }]
    })
}

fn remove_pattern_bind(source: &str, bind: &SyntaxNode) -> Option<Vec<Edit>> {
    if has_comment(bind) || has_adjacent_comment(bind) {
        return None;
    }
    let (start, end) = span(bind.text_range());
    let spaces_after = source[end..]
        .find(|character: char| !character.is_whitespace())
        .unwrap_or(0);
    // `x@{ a }` and `{ a }@x`: remove with the spaces on the inner side
    let before = source[..start].trim_end();
    if before.ends_with('}') {
        Some(vec![Edit { start: before.len(), end, text: String::new() }])
    } else {
        Some(vec![Edit { start, end: end + spaces_after, text: String::new() }])
    }
}

fn undefined_variables(
    analysis: &scope::Analysis,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for (name, range) in &analysis.undefined {
        diagnostics.push(diagnostic(
            "undefined-variable",
            *range,
            format!("`{name}` is not defined"),
            None,
        ));
    }
}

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

/// An attribute that is defined twice is an error in Nix.
fn duplicate_attributes(node: &SyntaxNode, diagnostics: &mut Vec<Diagnostic>) {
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
}

/// `let in x` is `x`.
fn empty_let_in(node: &SyntaxNode, diagnostics: &mut Vec<Diagnostic>) {
    let Some(let_in) = ast::LetIn::cast(node.clone()) else { return };
    if let_in.entries().next().is_some() {
        return;
    }
    let Some(body) = let_in.body() else { return };

    // Comments in the `let ... in` part (not in the body) would be lost
    let body_range = body.syntax().text_range();
    let comment_outside = node.descendants_with_tokens().any(|element| {
        element.kind() == SyntaxKind::TOKEN_COMMENT
            && !body_range.contains_range(element.text_range())
    });
    let fix = (!comment_outside).then(|| {
        let (start, end) = span(node.text_range());
        vec![Edit { start, end, text: body.syntax().to_string() }]
    });

    let range = let_in
        .let_token()
        .map_or(node.text_range(), |token| token.text_range());
    diagnostics.push(diagnostic(
        "empty-let-in",
        range,
        "this `let` defines nothing".to_string(),
        fix,
    ));
}

/// `http://example.com` without quotes is deprecated syntax.
fn unquoted_uri(node: &SyntaxNode, diagnostics: &mut Vec<Diagnostic>) {
    let Some(token) = node
        .children_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .find(|token| token.kind() == SyntaxKind::TOKEN_URI)
    else {
        return;
    };
    let text = token.text();
    let fix = (!text.contains(['"', '\\', '$'])).then(|| {
        let (start, end) = span(token.text_range());
        vec![Edit { start, end, text: format!("\"{text}\"") }]
    });
    diagnostics.push(diagnostic(
        "unquoted-uri",
        token.text_range(),
        "unquoted URLs are deprecated, put the URL in a string".to_string(),
        fix,
    ));
}

/// `let { body = ...; }` is deprecated syntax.
fn legacy_let(node: &SyntaxNode, diagnostics: &mut Vec<Diagnostic>) {
    let Some(legacy) = ast::LegacyLet::cast(node.clone()) else { return };
    let range = legacy
        .let_token()
        .map_or(node.text_range(), |token| token.text_range());
    diagnostics.push(diagnostic(
        "legacy-let",
        range,
        "`let { body = ...; }` is deprecated, use `let ... in` or `rec`"
            .to_string(),
        None,
    ));
}

/// `builtins.toPath` is deprecated.
fn deprecated_to_path(node: &SyntaxNode, diagnostics: &mut Vec<Diagnostic>) {
    let Some(select) = ast::Select::cast(node.clone()) else { return };
    let Some(ast::Expr::Ident(ident)) = select.expr() else { return };
    if ident.ident_token().is_none_or(|token| token.text() != "builtins") {
        return;
    }
    let Some(attrpath) = select.attrpath() else { return };
    let Some(first) = attrpath.attrs().next() else { return };
    if scope::static_name(&first).is_some_and(|(name, _)| name == "toPath") {
        diagnostics.push(diagnostic(
            "deprecated-to-path",
            first.syntax().text_range(),
            "`builtins.toPath` is deprecated".to_string(),
            None,
        ));
    }
}

// Security rules: fetchers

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
const HASH_ATTRIBUTES: &[&str] =
    &["hash", "sha256", "sha512", "sha1", "md5", "outputHash"];

const FAKE_HASHES: &[&str] =
    &["fakeHash", "fakeSha256", "fakeSha512", "fakeSha1", "fakeMd5"];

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
fn plain_string(expr: &ast::Expr) -> Option<String> {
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
fn set_attribute(set: &ast::AttrSet, name: &str) -> Option<ast::Expr> {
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
fn set_defines(set: &ast::AttrSet, name: &str) -> bool {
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
fn is_fake_hash(value: &ast::Expr) -> bool {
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

fn fetcher_rules(
    node: &SyntaxNode,
    analysis: &scope::Analysis,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(apply) = ast::Apply::cast(node.clone()) else { return };
    let (Some(callee), Some(argument)) = (apply.lambda(), apply.argument())
    else {
        return;
    };
    let Some(path) = name_path(&callee) else { return };
    let Some(last) = path.last() else { return };
    let last = last.as_str();
    if !FETCHERS.contains(&last) {
        return;
    }
    let shadowed = |name: &str| {
        analysis.bindings.iter().any(|binding| binding.name == name)
    };
    // `builtins.fetchTarball`, or the global `fetchTarball`: the same
    // function when nothing defines the name in the file. (`fetchurl`
    // alone is the nixpkgs one, not the builtin.)
    let is_builtin = match path.as_slice() {
        [first, _] => first == "builtins" && !shadowed("builtins"),
        [_] => matches!(last, "fetchTarball" | "fetchGit") && !shadowed(last),
        _ => false,
    };

    let argument = {
        let mut argument = argument;
        while let ast::Expr::Paren(paren) = &argument {
            let Some(inner) = paren.expr() else { return };
            argument = inner;
        }
        argument
    };
    let set = match &argument {
        ast::Expr::AttrSet(set) if set.rec_token().is_none() => Some(set),
        _ => None,
    };

    if let Some(set) = set {
        for name in HASH_ATTRIBUTES {
            let Some(value) = set_attribute(set, name) else { continue };
            if is_fake_hash(&value) {
                diagnostics.push(diagnostic(
                    "fetch-fake-hash",
                    value.syntax().text_range(),
                    format!(
                        "`{name}` of `{last}` is a placeholder, the download \
                         is not pinned"
                    ),
                    None,
                ));
            } else if let Some(text) = plain_string(&value) {
                let weak = matches!(*name, "md5" | "sha1")
                    || text.starts_with("md5-")
                    || text.starts_with("sha1-");
                // `md5` and `sha1` are weak, but the empty text is a
                // placeholder and was reported
                if weak && !text.is_empty() {
                    diagnostics.push(diagnostic(
                        "fetch-weak-hash",
                        value.syntax().text_range(),
                        format!(
                            "`{last}` is pinned with a weak hash (md5 or \
                             sha1), use sha256 or sha512"
                        ),
                        None,
                    ));
                }
            }
        }
    }

    if !is_builtin {
        return;
    }
    let range = callee.syntax().text_range();
    match last {
        "fetchTarball" | "fetchurl" => {
            // only when we see the whole argument
            let known = match (&argument, set) {
                (_, Some(set)) => !set_defines(set, "sha256"),
                (ast::Expr::Str(_), _) => true,
                _ => false,
            };
            if known {
                diagnostics.push(diagnostic(
                    "fetch-no-hash",
                    range,
                    format!("`builtins.{last}` without `sha256` is not pinned"),
                    None,
                ));
            }
        }
        "fetchGit" => {
            let remote = |url: &str| {
                !(url.starts_with(['/', '.', '~'])
                    || url.starts_with("file:")
                    || url.starts_with("git+file:")
                    || url.contains("${"))
            };
            let unpinned = match (&argument, set) {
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
            if unpinned {
                diagnostics.push(diagnostic(
                    "fetch-git-no-rev",
                    range,
                    "`builtins.fetchGit` without `rev` gets whatever the \
                     remote has now"
                        .to_string(),
                    None,
                ));
            }
        }
        _ => {}
    }
}
