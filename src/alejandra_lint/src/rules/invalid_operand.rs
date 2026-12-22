//! `invalid-operand`: an operator applied to a value that is written in the
//! code and has the wrong type (`x // [ ]`, `"a" + 1`). Nix stops with a type
//! error.

use rnix::ast;
use rnix::ast::BinOpKind;
use rnix::ast::UnaryOpKind;
use rnix::SyntaxKind;
use rnix::SyntaxNode;
use rowan::ast::AstNode;

use super::literals::is_defined;
use super::literals::peel;
use super::literals::type_of;
use super::literals::Type;
use super::report::diagnostic;
use crate::diagnostic::Diagnostic;
use crate::scope::Analysis;

/// An operand and its type, when the code shows it.
type Operand = (ast::Expr, Option<Type>);

fn report(operand: &ast::Expr, operator: &str) -> Vec<Diagnostic> {
    vec![diagnostic(
        "invalid-operand",
        peel(operand.clone()).syntax().text_range(),
        format!("`{operator}` always fails with this value"),
        None,
    )]
}

/// The first operand whose type the test refuses.
fn refused(
    operands: [&Operand; 2],
    refuses: impl Fn(Type) -> bool,
) -> Option<&ast::Expr> {
    operands
        .into_iter()
        .find(|(_, found)| found.is_some_and(&refuses))
        .map(|(expr, _)| expr)
}

/// `+` adds numbers, and joins strings and paths.
fn check_add<'a>(
    left: &'a Operand,
    right: &'a Operand,
) -> Option<&'a ast::Expr> {
    if let Some(expr) = refused([left, right], Type::is_never_a_string) {
        return Some(expr);
    }
    // A number only adds to a number
    match (left.1?, right.1?) {
        (Type::Number, Type::Number) => None,
        (Type::Number, _) | (_, Type::Number) => Some(&right.0),
        _ => None,
    }
}

/// `<` and friends compare two numbers, strings, paths or lists.
fn check_comparison<'a>(
    left: &'a Operand,
    right: &'a Operand,
) -> Option<&'a ast::Expr> {
    let incomparable = |found| {
        matches!(
            found,
            Type::Set
                | Type::StringLikeSet
                | Type::Function
                | Type::Boolean
                | Type::Null
        )
    };
    if let Some(expr) = refused([left, right], incomparable) {
        return Some(expr);
    }
    (left.1? != right.1?).then_some(&right.0)
}

fn check_binary(
    binary: &ast::BinOp,
    analysis: &Analysis,
) -> Option<Vec<Diagnostic>> {
    use BinOpKind::*;

    let operator = binary.operator()?;
    let operand = |expr: ast::Expr| {
        let found = type_of(expr.clone(), analysis);
        (expr, found)
    };
    let left = operand(binary.lhs()?);
    let right = operand(binary.rhs()?);
    // Nix calls these functions for the operator, and a file can define them
    let replaced = |name| is_defined(name, analysis);

    let (symbol, wrong) = match operator {
        Add => ("+", check_add(&left, &right)),
        Update => (
            "//",
            refused([&left, &right], |found| {
                !matches!(found, Type::Set | Type::StringLikeSet)
            }),
        ),
        Concat => ("++", refused([&left, &right], |found| found != Type::List)),
        Sub | Mul | Div => {
            let (symbol, function) = match operator {
                Sub => ("-", "__sub"),
                Mul => ("*", "__mul"),
                _ => ("/", "__div"),
            };
            if replaced(function) {
                return None;
            }
            let wrong = refused([&left, &right], |found| found != Type::Number);
            (symbol, wrong)
        }
        Less | LessOrEq | More | MoreOrEq => {
            if replaced("__lessThan") {
                return None;
            }
            let symbol = match operator {
                Less => "<",
                LessOrEq => "<=",
                More => ">",
                _ => ">=",
            };
            (symbol, check_comparison(&left, &right))
        }
        // `!`, `&&`, `||` and `->` are `non-bool-condition`
        _ => return None,
    };
    Some(report(wrong?, symbol))
}

pub(super) fn check(node: &SyntaxNode, analysis: &Analysis) -> Vec<Diagnostic> {
    match node.kind() {
        SyntaxKind::NODE_BIN_OP => ast::BinOp::cast(node.clone())
            .and_then(|binary| check_binary(&binary, analysis))
            .unwrap_or_default(),
        _ => {
            let Some(unary) = ast::UnaryOp::cast(node.clone()) else {
                return Vec::new();
            };
            let Some(expr) = unary.expr() else { return Vec::new() };
            if unary.operator() == Some(UnaryOpKind::Negate)
                && !is_defined("__sub", analysis)
                && type_of(expr.clone(), analysis)
                    .is_some_and(|found| found != Type::Number)
            {
                report(&expr, "-")
            } else {
                Vec::new()
            }
        }
    }
}
