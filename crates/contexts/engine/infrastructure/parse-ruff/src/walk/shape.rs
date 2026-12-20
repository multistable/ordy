// SPDX-License-Identifier: MIT OR Apache-2.0
//! The shapes of an expression that reading a target, a test or a list of
//! names tells apart, and the bytes that a statement spans, each by one
//! match that names every kind: a kind that another version of the parser
//! adds stops the build here.

use std::ops::Range;

use ruff_python_ast::{
    Expr, ExprAttribute, ExprBinOp, ExprCall, ExprName, ExprStringLiteral, ExprSubscript, Stmt,
};

/// Names what an expression is, as far as the reading of statements asks.
pub(super) enum Shape<'a> {
    /// A name.
    Name(&'a ExprName),
    /// An attribute of an expression.
    Attribute(&'a ExprAttribute),
    /// An item or a slice of an expression.
    Item(&'a ExprSubscript),
    /// A call.
    Call(&'a ExprCall),
    /// A string literal.
    Text(&'a ExprStringLiteral),
    /// A list or a tuple written out, with its elements.
    Several(&'a [Expr]),
    /// A set written out, with its elements.
    Set(&'a [Expr]),
    /// A starred expression, with what it stars.
    Starred(&'a Expr),
    /// Two expressions joined by an operator.
    Joined(&'a ExprBinOp),
    /// Any other expression.
    Other,
}

/// Returns the shape of `expression`.
pub(super) fn shape(expression: &Expr) -> Shape<'_> {
    match expression {
        Expr::Name(name) => Shape::Name(name),
        Expr::Attribute(attribute) => Shape::Attribute(attribute),
        Expr::Subscript(item) => Shape::Item(item),
        Expr::Call(call) => Shape::Call(call),
        Expr::StringLiteral(text) => Shape::Text(text),
        Expr::List(list) => Shape::Several(&list.elts),
        Expr::Tuple(tuple) => Shape::Several(&tuple.elts),
        Expr::Set(set) => Shape::Set(&set.elts),
        Expr::Starred(starred) => Shape::Starred(&starred.value),
        Expr::BinOp(joined) => Shape::Joined(joined),
        Expr::BoolOp(_)
        | Expr::Named(_)
        | Expr::UnaryOp(_)
        | Expr::Lambda(_)
        | Expr::If(_)
        | Expr::Dict(_)
        | Expr::ListComp(_)
        | Expr::SetComp(_)
        | Expr::DictComp(_)
        | Expr::Generator(_)
        | Expr::Await(_)
        | Expr::Yield(_)
        | Expr::YieldFrom(_)
        | Expr::Compare(_)
        | Expr::FString(_)
        | Expr::TString(_)
        | Expr::BytesLiteral(_)
        | Expr::NumberLiteral(_)
        | Expr::BooleanLiteral(_)
        | Expr::NoneLiteral(_)
        | Expr::EllipsisLiteral(_)
        | Expr::Slice(_)
        | Expr::IpyEscapeCommand(_) => Shape::Other,
    }
}

/// Adds to `names` each name that binding `target` binds: a name, and each
/// name of a list, a tuple or a starred target, however deep. An attribute
/// and an item bind no name.
pub(super) fn bound<'a>(target: &'a Expr, names: &mut Vec<&'a ExprName>) {
    let mut targets = vec![target];
    while let Some(target) = targets.pop() {
        match shape(target) {
            Shape::Name(name) => names.push(name),
            Shape::Several(elements) | Shape::Set(elements) => {
                targets.extend(elements.iter().rev());
            }
            Shape::Starred(starred) => targets.push(starred),
            Shape::Attribute(_)
            | Shape::Item(_)
            | Shape::Call(_)
            | Shape::Text(_)
            | Shape::Joined(_)
            | Shape::Other => {}
        }
    }
}

/// Returns where `statement` starts.
pub(super) fn start(statement: &Stmt) -> usize {
    span(statement).start
}

/// Returns the bytes that `statement` spans, from where it starts to the
/// end of its last token: a `def` or a `class` from its first decorator, and
/// a compound statement with each of its bodies and clauses. Every kind of
/// statement is named, so that a kind that another version of the parser
/// adds stops the build here.
pub(super) fn span(statement: &Stmt) -> Range<usize> {
    let range = match statement {
        Stmt::FunctionDef(statement) => statement.range,
        Stmt::ClassDef(statement) => statement.range,
        Stmt::Return(statement) => statement.range,
        Stmt::Delete(statement) => statement.range,
        Stmt::TypeAlias(statement) => statement.range,
        Stmt::Assign(statement) => statement.range,
        Stmt::AugAssign(statement) => statement.range,
        Stmt::AnnAssign(statement) => statement.range,
        Stmt::For(statement) => statement.range,
        Stmt::While(statement) => statement.range,
        Stmt::If(statement) => statement.range,
        Stmt::With(statement) => statement.range,
        Stmt::Match(statement) => statement.range,
        Stmt::Raise(statement) => statement.range,
        Stmt::Try(statement) => statement.range,
        Stmt::Assert(statement) => statement.range,
        Stmt::Import(statement) => statement.range,
        Stmt::ImportFrom(statement) => statement.range,
        Stmt::Global(statement) => statement.range,
        Stmt::Nonlocal(statement) => statement.range,
        Stmt::Expr(statement) => statement.range,
        Stmt::Pass(statement) => statement.range,
        Stmt::Break(statement) => statement.range,
        Stmt::Continue(statement) => statement.range,
        Stmt::IpyEscapeCommand(statement) => statement.range,
    };
    range.start().to_usize()..range.end().to_usize()
}
