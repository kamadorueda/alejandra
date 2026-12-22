//! The type of an expression when the code shows it. What `invalid-operand`
//! and `invalid-interpolation` know about values.

use rnix::ast;
use rnix::ast::BinOpKind;
use rnix::ast::HasEntry;
use rnix::ast::UnaryOpKind;

use crate::scope::static_name;
use crate::scope::Analysis;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Type {
    Number,
    String,
    Path,
    List,
    /// A set without `outPath` and `__toString`: Nix cannot read it as a
    /// string.
    Set,
    /// A set that may have them.
    StringLikeSet,
    Function,
    Boolean,
    Null,
}

impl Type {
    pub(super) fn name(self) -> &'static str {
        match self {
            Type::Number => "a number",
            Type::String => "a string",
            Type::Path => "a path",
            Type::List => "a list",
            Type::Set | Type::StringLikeSet => "a set",
            Type::Function => "a function",
            Type::Boolean => "a boolean",
            Type::Null => "null",
        }
    }

    /// Nix can never turn it into a string.
    pub(super) fn is_never_a_string(self) -> bool {
        matches!(
            self,
            Type::List
                | Type::Set
                | Type::Function
                | Type::Boolean
                | Type::Null
        )
    }
}

/// `(x)` is `x`
pub(super) fn peel(mut expr: ast::Expr) -> ast::Expr {
    while let ast::Expr::Paren(paren) = &expr {
        match paren.expr() {
            Some(inner) => expr = inner,
            None => break,
        }
    }
    expr
}

/// Whether the file defines `name` somewhere, so it may not be the global.
pub(super) fn is_defined(name: &str, analysis: &Analysis) -> bool {
    analysis.bindings.iter().any(|binding| binding.name == name)
}

/// Whether the set may have `outPath` or `__toString`.
fn set_type(set: &ast::AttrSet) -> Type {
    let is_string_like = |attr: ast::Attr| match static_name(&attr) {
        Some((name, _)) => {
            matches!(name.as_str(), "outPath" | "__toString" | "__overrides")
        }
        // A name that Nix computes can be any name
        None => true,
    };
    let string_like = set.entries().any(|entry| match entry {
        ast::Entry::AttrpathValue(value) => value
            .attrpath()
            .and_then(|path| path.attrs().next())
            .is_some_and(is_string_like),
        ast::Entry::Inherit(inherit) => inherit.attrs().any(is_string_like),
    });
    if string_like {
        Type::StringLikeSet
    } else {
        Type::Set
    }
}

/// The type of `expr`, or `None` when the code does not show it.
pub(super) fn type_of(expr: ast::Expr, analysis: &Analysis) -> Option<Type> {
    Some(match peel(expr) {
        ast::Expr::Str(_) => Type::String,
        ast::Expr::PathAbs(_)
        | ast::Expr::PathRel(_)
        | ast::Expr::PathHome(_)
        | ast::Expr::PathSearch(_) => Type::Path,
        ast::Expr::List(_) => Type::List,
        ast::Expr::AttrSet(set) => set_type(&set),
        ast::Expr::Lambda(_) => Type::Function,
        ast::Expr::Literal(literal) => match literal.kind() {
            ast::LiteralKind::Integer(_) | ast::LiteralKind::Float(_) => {
                Type::Number
            }
            ast::LiteralKind::Uri(_) => Type::String,
        },
        ast::Expr::Ident(ident) => {
            let name = ident.ident_token()?.text().to_string();
            if is_defined(&name, analysis) {
                return None;
            }
            match name.as_str() {
                "true" | "false" => Type::Boolean,
                "null" => Type::Null,
                _ => return None,
            }
        }
        ast::Expr::UnaryOp(unary) => {
            match (unary.operator()?, type_of(unary.expr()?, analysis)) {
                (UnaryOpKind::Negate, Some(Type::Number)) => Type::Number,
                _ => return None,
            }
        }
        // The left side decides the type of a `+`
        ast::Expr::BinOp(binary) => match binary.operator()? {
            BinOpKind::Concat => Type::List,
            BinOpKind::Update => Type::StringLikeSet,
            BinOpKind::Add => match type_of(binary.lhs()?, analysis)? {
                left @ (Type::Number | Type::String | Type::Path) => left,
                Type::StringLikeSet => Type::String,
                _ => return None,
            },
            _ => return None,
        },
        _ => return None,
    })
}
