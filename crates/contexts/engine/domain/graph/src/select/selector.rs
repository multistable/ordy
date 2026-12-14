// SPDX-License-Identifier: MIT OR Apache-2.0
//! A selector, as its text writes it.

use super::refusal::Refusal;
use crate::kind::Kind;
use crate::view::Point;

/// A selector: what names a set of files or of units on a graph (section 1
/// of `docs/spec/selector.md`), read from its text.
///
/// Its text in the canonical form is what it displays as, and two selectors
/// are equal exactly where their canonical forms are.
///
/// # Examples
///
/// ```
/// use ordy_graph::Selector;
///
/// let selector = Selector::read("dependents( cart.py )intersect kind:test", "shop")?;
///
/// assert_eq!(
///     selector.to_string(),
///     "dependents(//shop/cart.py) intersect kind:test"
/// );
/// # Ok::<(), ordy_graph::Refusal>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selector(Node);

/// A selector's node: an atom, an operation or a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Node {
    /// A path or a glob, from the codebase's top.
    Path(String),
    /// A unit, by its name or by a glob.
    Unit(String),
    /// An external package, by its dotted name.
    External(String),
    /// The missing names that files write, of a dotted name and under it,
    /// or every one where it is given none.
    Missing(Option<String>),
    /// A kind.
    Kind(Kind),
    /// The member in hand.
    Member,
    /// The others than the member in hand.
    Siblings,
    /// The operation of one operator on its first operand, and on each of
    /// the rest after it, from the left. The first operand is no operation
    /// of that operator, and there is an operand in the rest.
    Operation(Operator, Box<Self>, Vec<Self>),
    /// A call on its set.
    Call(Call, Box<Self>),
}

/// An operator between two selectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Operator {
    /// `union`.
    Union,
    /// `intersect`.
    Intersect,
    /// `except`.
    Except,
}

/// What a call does with its set, with its options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Call {
    /// `reach`.
    Reach(Routes),
    /// `dependents`.
    Dependents(Routes),
    /// `imports`, up to the point where one is given.
    Imports(Option<Point>),
    /// `importers`, up to the point where one is given.
    Importers(Option<Point>),
    /// `units`.
    Units,
    /// `files`.
    Files,
}

/// The options of a reach or of dependents, each where it is given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Routes {
    /// The point up to which the edges are followed.
    pub(super) when: Option<Point>,
    /// The set to avoid.
    pub(super) avoiding: Option<Box<Node>>,
}

impl Node {
    /// Returns the operation of `operator` on `first` and `second`: where
    /// `first` is an operation of `operator`, that one with an operand more,
    /// which names the same set.
    pub(super) fn joined(operator: Operator, first: Self, second: Self) -> Self {
        if let Self::Operation(inner, left, mut rest) = first {
            if inner == operator {
                rest.push(second);
                return Self::Operation(inner, left, rest);
            }
            let first = Box::new(Self::Operation(inner, left, rest));
            return Self::Operation(operator, first, vec![second]);
        }
        Self::Operation(operator, Box::new(first), vec![second])
    }
}

impl Selector {
    /// Reads the selector that `text` writes, its paths that do not begin
    /// with `//` read from its home, the folder at `home`: a path of the
    /// codebase, the empty one its top, whose parts are read as a path's.
    ///
    /// # Errors
    ///
    /// Returns a [`Refusal`] where the text writes none, or where a path is
    /// read from a home that climbs above the top.
    pub fn read(text: &str, home: &str) -> Result<Self, Refusal> {
        super::read::read(text, home).map(Self)
    }

    /// Returns the selector of the files of `kind`, as `kind:source` or
    /// `kind:test` writes it: what a rule that the program declares names
    /// with no text to read.
    #[must_use]
    pub const fn of_kind(kind: Kind) -> Self {
        Self(Node::Kind(kind))
    }

    /// Returns the selector of every missing name that files write, as
    /// `missing:` writes it.
    #[must_use]
    pub const fn every_missing() -> Self {
        Self(Node::Missing(None))
    }

    /// Returns the selector of what this one or `other` names, as `union`
    /// between their texts writes it: what a rule's key that holds a list
    /// of texts names.
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        Self(Node::joined(Operator::Union, self.0, other.0))
    }

    /// Returns the path from the codebase's top that the selector is,
    /// where it is one path that is no glob, and nothing otherwise: a name
    /// of a set that, where it names nothing, a question offers the nearest
    /// files in place of.
    #[must_use]
    pub fn path(&self) -> Option<&str> {
        match &self.0 {
            Node::Path(path) if !path.contains('*') => Some(path),
            Node::Path(_)
            | Node::Unit(_)
            | Node::External(_)
            | Node::Missing(_)
            | Node::Kind(_)
            | Node::Member
            | Node::Siblings
            | Node::Operation(..)
            | Node::Call(..) => None,
        }
    }

    /// Returns whether the selector, where it is a path or a glob, names a
    /// file at `path`, a path from the codebase's top that no graph need
    /// hold: one that it stands for, or one under a folder that it stands
    /// for (1.8, 1.11 of `docs/spec/selector.md`); and nothing where it is
    /// anything else.
    #[must_use]
    pub fn names_path(&self, path: &str) -> Option<bool> {
        match &self.0 {
            Node::Path(glob) => Some(super::path::names(glob, path)),
            Node::Unit(_)
            | Node::External(_)
            | Node::Missing(_)
            | Node::Kind(_)
            | Node::Member
            | Node::Siblings
            | Node::Operation(..)
            | Node::Call(..) => None,
        }
    }

    /// Returns the dotted name of the external package that the selector
    /// is, where it is one written `ext:` and its name, and nothing
    /// otherwise: a name of a set that, where it names nothing, a question
    /// offers the nearest packages in place of.
    #[must_use]
    pub fn package(&self) -> Option<&str> {
        match &self.0 {
            Node::External(name) => Some(name),
            Node::Path(_)
            | Node::Unit(_)
            | Node::Missing(_)
            | Node::Kind(_)
            | Node::Member
            | Node::Siblings
            | Node::Operation(..)
            | Node::Call(..) => None,
        }
    }

    /// Returns the selector's node.
    pub(super) const fn node(&self) -> &Node {
        &self.0
    }

    /// Returns the selector of `node`.
    pub(super) const fn of_node(node: Node) -> Self {
        Self(node)
    }
}
