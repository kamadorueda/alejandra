//! Scope analysis: which name each variable refers to.
//!
//! Nix resolves a name in this order:
//! 1. A binding of an enclosing `let`, `rec`, function argument or pattern.
//! 2. A global (`map`, `true`, `builtins`, ...).
//! 3. The attributes of an enclosing `with`, found at run time.
//!
//! A name that none of these resolves is an error, unless there is
//! an enclosing `with`, where it may come from the `with` at run time.

use std::collections::HashMap;

use rnix::ast;
use rnix::ast::HasEntry;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rnix::TextRange;
use rowan::ast::AstNode;

/// The names that Nix defines without `builtins.`
/// (checked with Nix 2.34), and all the `__` aliases of the builtins.
const GLOBALS: &[&str] = &[
    "abort",
    "baseNameOf",
    "break",
    "builtins",
    "derivation",
    "derivationStrict",
    "dirOf",
    "false",
    "fetchGit",
    "fetchMercurial",
    "fetchTarball",
    "fetchTree",
    "fromTOML",
    "import",
    "isNull",
    "map",
    "null",
    "placeholder",
    "removeAttrs",
    "scopedImport",
    "throw",
    "toString",
    "true",
];

fn is_global(name: &str) -> bool {
    name.starts_with("__") || GLOBALS.contains(&name)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BindingKind {
    /// `let a = 1; in ...`
    LetEntry,
    /// `let inherit a; in ...`
    LetInherit,
    /// `a: ...`
    LambdaIdent,
    /// `{ a }: ...`
    PatternEntry,
    /// `{ ... }@a: ...`
    PatternBind,
    /// A name of a `rec` set: it is part of the interface, not a variable.
    Export,
}

#[derive(Clone, Debug)]
pub(crate) struct Definition {
    /// The node that defines the name: the whole `a = 1;`, `inherit a b;`,
    /// pattern entry, and so on.
    pub node:       SyntaxNode,
    /// Where the name is written.
    pub name_range: TextRange,
}

#[derive(Clone, Debug)]
pub(crate) struct Binding {
    pub name:        String,
    pub kind:        BindingKind,
    pub definitions: Vec<Definition>,
    pub uses:        Vec<TextRange>,
    /// The `let`, lambda or set that defines the binding.
    pub owner:       SyntaxNode,
}

impl Binding {
    /// A use that is not inside the definition of the binding itself.
    /// A recursive function that nobody calls is still unused.
    pub fn is_used(&self) -> bool {
        self.uses.iter().any(|use_range| {
            !self.definitions.iter().any(|definition| {
                definition.node.text_range().contains_range(*use_range)
            })
        })
    }
}

#[derive(Debug, Default)]
pub(crate) struct Analysis {
    pub bindings:  Vec<Binding>,
    /// Names that nothing defines, with where they are used.
    pub undefined: Vec<(String, TextRange)>,
    /// Every use of every name.
    pub all_uses:  Vec<(String, TextRange)>,
    /// Every `with`, and whether any name may come from it.
    pub withs:     Vec<WithScope>,
}

#[derive(Debug)]
pub(crate) struct WithScope {
    pub node: SyntaxNode,
    /// A name that no `let`, function or global defines is read inside the
    /// body, so it may come from this `with`.
    pub used: bool,
}

enum Frame {
    /// The names, and whether other names that we cannot know are defined
    /// too (`${expr}` in a `rec` set or `let`).
    Lexical(HashMap<String, usize>, bool),
    /// Index in `Analysis::withs`
    With(usize),
}

struct Walker {
    frames:       Vec<Frame>,
    analysis:     Analysis,
    /// Inside a `rec { }` that Nix merges with other definitions.
    /// Nix reads the names of the merged definitions there.
    merged_depth: usize,
}

/// The name written by an attribute, when it is known without evaluating.
pub(crate) fn static_name(attr: &ast::Attr) -> Option<(String, TextRange)> {
    match attr {
        ast::Attr::Ident(ident) => {
            let token = ident.ident_token()?;
            Some((token.text().to_string(), token.text_range()))
        }
        ast::Attr::Str(string) => {
            let mut content = String::new();
            for element in string.syntax().children_with_tokens() {
                match element {
                    rnix::NodeOrToken::Node(_) => return None,
                    rnix::NodeOrToken::Token(token) => match token.kind() {
                        SyntaxKind::TOKEN_STRING_CONTENT => {
                            content.push_str(token.text())
                        }
                        SyntaxKind::TOKEN_STRING_START
                        | SyntaxKind::TOKEN_STRING_END => {}
                        _ => return None,
                    },
                }
            }
            Some((content, string.syntax().text_range()))
        }
        // `${"a"}` is the same as `a`
        ast::Attr::Dynamic(dynamic) => match dynamic.expr() {
            Some(ast::Expr::Str(string)) => {
                static_name(&ast::Attr::Str(string))
            }
            _ => None,
        },
    }
}

/// Some names are only known when Nix evaluates: `${expr}`.
fn has_unknown_names(entries: &[ast::Entry]) -> bool {
    entries.iter().any(|entry| match entry {
        ast::Entry::AttrpathValue(attrpath_value) => attrpath_value
            .attrpath()
            .and_then(|attrpath| attrpath.attrs().next())
            .is_some_and(|attr| static_name(&attr).is_none()),
        ast::Entry::Inherit(inherit) => {
            inherit.attrs().any(|attr| static_name(&attr).is_none())
        }
    })
}

fn first_name(entry: &ast::Entry) -> Option<String> {
    match entry {
        ast::Entry::AttrpathValue(attrpath_value) => attrpath_value
            .attrpath()
            .and_then(|attrpath| attrpath.attrs().next())
            .and_then(|attr| static_name(&attr))
            .map(|(name, _)| name),
        ast::Entry::Inherit(_) => None,
    }
}

pub(crate) fn analyze(root: &SyntaxNode) -> Analysis {
    let mut walker = Walker {
        frames:       Vec::new(),
        analysis:     Analysis::default(),
        merged_depth: 0,
    };
    walker.visit(root);
    walker.analysis
}

impl Walker {
    fn visit(&mut self, node: &SyntaxNode) {
        match node.kind() {
            SyntaxKind::NODE_IDENT => {
                if let Some(ident) = ast::Ident::cast(node.clone()) {
                    if let Some(token) = ident.ident_token() {
                        self.use_name(token.text(), token.text_range());
                    }
                }
            }
            SyntaxKind::NODE_SELECT => {
                if let Some(select) = ast::Select::cast(node.clone()) {
                    if let Some(expr) = select.expr() {
                        self.visit(expr.syntax());
                    }
                    if let Some(attrpath) = select.attrpath() {
                        self.visit_attrpath(&attrpath);
                    }
                    if let Some(default) = select.default_expr() {
                        self.visit(default.syntax());
                    }
                }
            }
            SyntaxKind::NODE_HAS_ATTR => {
                if let Some(has_attr) = ast::HasAttr::cast(node.clone()) {
                    if let Some(expr) = has_attr.expr() {
                        self.visit(expr.syntax());
                    }
                    if let Some(attrpath) = has_attr.attrpath() {
                        self.visit_attrpath(&attrpath);
                    }
                }
            }
            SyntaxKind::NODE_LET_IN => {
                if let Some(let_in) = ast::LetIn::cast(node.clone()) {
                    self.visit_let_in(&let_in);
                }
            }
            SyntaxKind::NODE_ATTR_SET => {
                if let Some(set) = ast::AttrSet::cast(node.clone()) {
                    let recursive = set.rec_token().is_some();
                    self.visit_entries(&set, recursive);
                }
            }
            SyntaxKind::NODE_LEGACY_LET => {
                if let Some(legacy) = ast::LegacyLet::cast(node.clone()) {
                    self.visit_entries(&legacy, true);
                }
            }
            SyntaxKind::NODE_LAMBDA => {
                if let Some(lambda) = ast::Lambda::cast(node.clone()) {
                    self.visit_lambda(&lambda);
                }
            }
            SyntaxKind::NODE_WITH => {
                if let Some(with) = ast::With::cast(node.clone()) {
                    if let Some(namespace) = with.namespace() {
                        self.visit(namespace.syntax());
                    }
                    let id = self.analysis.withs.len();
                    self.analysis
                        .withs
                        .push(WithScope { node: node.clone(), used: false });
                    self.frames.push(Frame::With(id));
                    if let Some(body) = with.body() {
                        self.visit(body.syntax());
                    }
                    self.frames.pop();
                }
            }
            _ => {
                for child in node.children() {
                    self.visit(&child);
                }
            }
        }
    }

    /// The names of an attribute path are not uses, but `${...}` is.
    fn visit_attrpath(&mut self, attrpath: &ast::Attrpath) {
        for attr in attrpath.attrs() {
            if !matches!(attr, ast::Attr::Ident(_)) {
                self.visit(attr.syntax());
            }
        }
    }

    fn use_name(&mut self, name: &str, range: TextRange) {
        self.analysis.all_uses.push((name.to_string(), range));

        let mut found = None;
        let mut inside_with = false;
        for frame in self.frames.iter().rev() {
            match frame {
                Frame::Lexical(names, opaque) => {
                    if let Some(id) = names.get(name) {
                        found = Some(*id);
                        break;
                    }
                    if *opaque {
                        inside_with = true;
                    }
                }
                Frame::With(_) => inside_with = true,
            }
        }

        if let Some(id) = found {
            self.analysis.bindings[id].uses.push(range);
            return;
        }
        if !is_global(name) {
            // It may come from any `with` around it
            for frame in &self.frames {
                if let Frame::With(id) = frame {
                    self.analysis.withs[*id].used = true;
                }
            }
        }
        if !is_global(name) && !inside_with && self.merged_depth == 0 {
            self.analysis.undefined.push((name.to_string(), range));
        }
    }

    fn new_binding(
        &mut self,
        names: &mut HashMap<String, usize>,
        name: String,
        kind: BindingKind,
        owner: &SyntaxNode,
        definition: Definition,
    ) {
        match names.get(&name) {
            Some(id) => {
                self.analysis.bindings[*id].definitions.push(definition)
            }
            None => {
                let id = self.analysis.bindings.len();
                self.analysis.bindings.push(Binding {
                    name: name.clone(),
                    kind,
                    definitions: vec![definition],
                    uses: Vec::new(),
                    owner: owner.clone(),
                });
                names.insert(name, id);
            }
        }
    }

    /// `inherit a b;` reads `a` and `b` from the enclosing scope.
    fn visit_inherit_reads(&mut self, entries: &[ast::Entry]) {
        for entry in entries {
            if let ast::Entry::Inherit(inherit) = entry {
                if inherit.from().is_none() {
                    for attr in inherit.attrs() {
                        match &attr {
                            ast::Attr::Ident(ident) => {
                                if let Some(token) = ident.ident_token() {
                                    self.use_name(
                                        token.text(),
                                        token.text_range(),
                                    );
                                }
                            }
                            ast::Attr::Str(_) => {
                                if let Some((name, range)) = static_name(&attr)
                                {
                                    self.use_name(&name, range);
                                } else {
                                    self.visit(attr.syntax());
                                }
                            }
                            ast::Attr::Dynamic(_) => self.visit(attr.syntax()),
                        }
                    }
                }
            }
        }
    }

    /// The values, the dynamic names and the `inherit (from)` expressions.
    fn visit_entry_contents(&mut self, entries: &[ast::Entry]) {
        for entry in entries {
            match entry {
                ast::Entry::AttrpathValue(attrpath_value) => {
                    if let Some(attrpath) = attrpath_value.attrpath() {
                        self.visit_attrpath(&attrpath);
                    }
                    if let Some(value) = attrpath_value.value() {
                        // `{ a = rec { b = c; }; a.c = 1; }`: Nix merges
                        // the definitions of `a` and the `rec` sees `c`
                        let merged = first_name(entry).is_some_and(|name| {
                            entries
                                .iter()
                                .filter(|other| {
                                    first_name(other).as_ref() == Some(&name)
                                })
                                .count()
                                > 1
                        });
                        if merged {
                            self.merged_depth += 1;
                        }
                        self.visit(value.syntax());
                        if merged {
                            self.merged_depth -= 1;
                        }
                    }
                }
                ast::Entry::Inherit(inherit) => {
                    if let Some(from) = inherit.from() {
                        if let Some(expr) = from.expr() {
                            self.visit(expr.syntax());
                        }
                    }
                    for attr in inherit.attrs() {
                        if matches!(attr, ast::Attr::Dynamic(_)) {
                            self.visit(attr.syntax());
                        }
                    }
                }
            }
        }
    }

    fn visit_let_in(&mut self, let_in: &ast::LetIn) {
        let entries: Vec<ast::Entry> = let_in.entries().collect();
        self.visit_inherit_reads(&entries);

        let owner = let_in.syntax().clone();
        let mut names = HashMap::new();
        for entry in &entries {
            match entry {
                ast::Entry::AttrpathValue(attrpath_value) => {
                    let first = attrpath_value
                        .attrpath()
                        .and_then(|attrpath| attrpath.attrs().next());
                    if let Some((name, name_range)) =
                        first.as_ref().and_then(static_name)
                    {
                        self.new_binding(
                            &mut names,
                            name,
                            BindingKind::LetEntry,
                            &owner,
                            Definition {
                                node: attrpath_value.syntax().clone(),
                                name_range,
                            },
                        );
                    }
                }
                ast::Entry::Inherit(inherit) => {
                    for attr in inherit.attrs() {
                        if let Some((name, name_range)) = static_name(&attr) {
                            self.new_binding(
                                &mut names,
                                name,
                                BindingKind::LetInherit,
                                &owner,
                                Definition {
                                    node: inherit.syntax().clone(),
                                    name_range,
                                },
                            );
                        }
                    }
                }
            }
        }

        self.frames.push(Frame::Lexical(names, has_unknown_names(&entries)));
        self.visit_entry_contents(&entries);
        if let Some(body) = let_in.body() {
            self.visit(body.syntax());
        }
        self.frames.pop();
    }

    fn visit_entries<T: HasEntry>(&mut self, node: &T, recursive: bool) {
        let entries: Vec<ast::Entry> = node.entries().collect();
        self.visit_inherit_reads(&entries);

        if !recursive {
            self.visit_entry_contents(&entries);
            return;
        }

        let owner = node.syntax().clone();
        let mut names = HashMap::new();
        for entry in &entries {
            match entry {
                ast::Entry::AttrpathValue(attrpath_value) => {
                    let first = attrpath_value
                        .attrpath()
                        .and_then(|attrpath| attrpath.attrs().next());
                    if let Some((name, name_range)) =
                        first.as_ref().and_then(static_name)
                    {
                        self.new_binding(
                            &mut names,
                            name,
                            BindingKind::Export,
                            &owner,
                            Definition {
                                node: attrpath_value.syntax().clone(),
                                name_range,
                            },
                        );
                    }
                }
                ast::Entry::Inherit(inherit) => {
                    for attr in inherit.attrs() {
                        if let Some((name, name_range)) = static_name(&attr) {
                            self.new_binding(
                                &mut names,
                                name,
                                BindingKind::Export,
                                &owner,
                                Definition {
                                    node: inherit.syntax().clone(),
                                    name_range,
                                },
                            );
                        }
                    }
                }
            }
        }

        self.frames.push(Frame::Lexical(names, has_unknown_names(&entries)));
        self.visit_entry_contents(&entries);
        self.frames.pop();
    }

    fn visit_lambda(&mut self, lambda: &ast::Lambda) {
        let owner = lambda.syntax().clone();
        let mut names = HashMap::new();
        let mut defaults = Vec::new();

        match lambda.param() {
            Some(ast::Param::IdentParam(param)) => {
                if let Some(token) =
                    param.ident().and_then(|ident| ident.ident_token())
                {
                    self.new_binding(
                        &mut names,
                        token.text().to_string(),
                        BindingKind::LambdaIdent,
                        &owner,
                        Definition {
                            node:       param.syntax().clone(),
                            name_range: token.text_range(),
                        },
                    );
                }
            }
            Some(ast::Param::Pattern(pattern)) => {
                for entry in pattern.pat_entries() {
                    if let Some(token) =
                        entry.ident().and_then(|ident| ident.ident_token())
                    {
                        self.new_binding(
                            &mut names,
                            token.text().to_string(),
                            BindingKind::PatternEntry,
                            &owner,
                            Definition {
                                node:       entry.syntax().clone(),
                                name_range: token.text_range(),
                            },
                        );
                    }
                    if let Some(default) = entry.default() {
                        defaults.push(default);
                    }
                }
                if let Some(bind) = pattern.pat_bind() {
                    if let Some(token) =
                        bind.ident().and_then(|ident| ident.ident_token())
                    {
                        self.new_binding(
                            &mut names,
                            token.text().to_string(),
                            BindingKind::PatternBind,
                            &owner,
                            Definition {
                                node:       bind.syntax().clone(),
                                name_range: token.text_range(),
                            },
                        );
                    }
                }
            }
            None => {}
        }

        self.frames.push(Frame::Lexical(names, false));
        for default in defaults {
            self.visit(default.syntax());
        }
        if let Some(body) = lambda.body() {
            self.visit(body.syntax());
        }
        self.frames.pop();
    }
}
