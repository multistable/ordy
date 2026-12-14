// SPDX-License-Identifier: MIT OR Apache-2.0
//! The canonical form of a selector (8.25 and 8.26 of `docs/spec/selector.md`).

use std::fmt::{self, Display, Formatter};

use super::selector::{Call, Node, Operator, Routes, Selector};
use super::words::ends;
use crate::kind::Kind;
use crate::view::Point;

impl Display for Selector {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.node().fmt(formatter)
    }
}

impl Selector {
    /// Returns the canonical form of the path `path`, from the codebase's
    /// top: `//` and the path, in double quotes where a character of it ends
    /// a word, as an answer echoes it (8.25 of `docs/spec/selector.md`).
    #[must_use]
    pub fn written_path(path: &str) -> String {
        Node::Path(path.to_owned()).to_string()
    }

    /// Returns the canonical form of the unit named `name`: `unit:` and its
    /// name, in double quotes where a character of it ends a word.
    #[must_use]
    pub fn written_unit(name: &str) -> String {
        Node::Unit(name.to_owned()).to_string()
    }
}

impl Display for Node {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(path) => quoted(formatter, "", &format!("//{path}")),
            Self::Unit(name) => quoted(formatter, "unit:", name),
            Self::External(name) => quoted(formatter, "ext:", name),
            Self::Missing(None) => formatter.write_str("missing:"),
            Self::Missing(Some(name)) => quoted(formatter, "missing:", name),
            Self::Kind(Kind::Source) => formatter.write_str("kind:source"),
            Self::Kind(Kind::Test) => formatter.write_str("kind:test"),
            Self::Member => formatter.write_str("self"),
            Self::Siblings => formatter.write_str("siblings(self)"),
            Self::Operation(operator, first, rest) => {
                operand(formatter, first)?;
                for other in rest {
                    write!(formatter, " {} ", operator.word())?;
                    operand(formatter, other)?;
                }
                Ok(())
            }
            Self::Call(call, set) => {
                write!(formatter, "{}({set}", call.word())?;
                match call {
                    Call::Reach(routes) | Call::Dependents(routes) => options(formatter, routes)?,
                    Call::Imports(when) | Call::Importers(when) => point(formatter, *when)?,
                    Call::Units | Call::Files => {}
                }
                formatter.write_str(")")
            }
        }
    }
}

/// Writes `node` as an operand, in parentheses where it is an operation: an
/// operation that is a first operand is one of another operator, and a
/// second one of any.
fn operand(formatter: &mut Formatter<'_>, node: &Node) -> fmt::Result {
    if matches!(node, Node::Operation(..)) {
        write!(formatter, "({node})")
    } else {
        node.fmt(formatter)
    }
}

/// Writes the options of a reach or of dependents, in their order.
fn options(formatter: &mut Formatter<'_>, routes: &Routes) -> fmt::Result {
    point(formatter, routes.when)?;
    match &routes.avoiding {
        Some(avoided) => write!(formatter, ", avoiding={avoided}"),
        None => Ok(()),
    }
}

/// Writes the point of a call, where it is given one.
fn point(formatter: &mut Formatter<'_>, when: Option<Point>) -> fmt::Result {
    match when {
        Some(point) => write!(formatter, ", when={}", spelled(point)),
        None => Ok(()),
    }
}

/// Returns the word of `point`.
const fn spelled(point: Point) -> &'static str {
    match point {
        Point::AtImport => "at-import",
        Point::Loaded => "loaded",
        Point::Mentioned => "mentioned",
    }
}

impl Operator {
    /// Returns the word of the operator.
    const fn word(self) -> &'static str {
        match self {
            Self::Union => "union",
            Self::Intersect => "intersect",
            Self::Except => "except",
        }
    }
}

impl Call {
    /// Returns the word of the call.
    const fn word(&self) -> &'static str {
        match self {
            Self::Reach(_) => "reach",
            Self::Dependents(_) => "dependents",
            Self::Imports(_) => "imports",
            Self::Importers(_) => "importers",
            Self::Units => "units",
            Self::Files => "files",
        }
    }
}

/// Writes `prefix` and `text`, `text` in double quotes where a character of
/// it ends a word.
fn quoted(formatter: &mut Formatter<'_>, prefix: &str, text: &str) -> fmt::Result {
    if text.contains(ends) {
        write!(formatter, "{prefix}\"{text}\"")
    } else {
        write!(formatter, "{prefix}{text}")
    }
}
