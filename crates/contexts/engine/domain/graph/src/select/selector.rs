// SPDX-License-Identifier: MIT OR Apache-2.0
//! A selector, as its text writes it.

use std::sync::Arc;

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
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Selector(Arc<Node>);

/// A selector's node: an atom, an operation or a call.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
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
    /// of that operator, and there is an operand in the rest; or, where
    /// it is held by another selector too, any selector, which several
    /// selectors made from it share rather than copy.
    Operation(Operator, Arc<Self>, Vec<Self>),
    /// A call on its set.
    Call(Call, Box<Self>),
}

/// An operator between two selectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Operator {
    /// `union`.
    Union,
    /// `intersect`.
    Intersect,
    /// `except`.
    Except,
}

/// What a call does with its set, with its options.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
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
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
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
            let first = Arc::new(Self::Operation(inner, left, rest));
            return Self::Operation(operator, first, vec![second]);
        }
        Self::Operation(operator, Arc::new(first), vec![second])
    }
}

impl Node {
    /// Returns whether the node names a set of units on every graph.
    fn names_units(&self) -> bool {
        match self {
            Self::Unit(_) | Self::Call(Call::Units, _) => true,
            Self::Operation(_, first, rest) => {
                first.names_units() && rest.iter().all(Self::names_units)
            }
            Self::Path(_)
            | Self::External(_)
            | Self::Missing(_)
            | Self::Kind(_)
            | Self::Member
            | Self::Siblings
            | Self::Call(
                Call::Reach(_)
                | Call::Dependents(_)
                | Call::Imports(_)
                | Call::Importers(_)
                | Call::Files,
                _,
            ) => false,
        }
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
        super::read::read(text, home).map(Self::of_node)
    }

    /// Returns the selector of the files of `kind`, as `kind:source` or
    /// `kind:test` writes it: what a rule that the program declares names
    /// with no text to read.
    #[must_use]
    pub fn of_kind(kind: Kind) -> Self {
        Self::of_node(Node::Kind(kind))
    }

    /// Returns the selector of every missing name that files write, as
    /// `missing:` writes it.
    #[must_use]
    pub fn every_missing() -> Self {
        Self::of_node(Node::Missing(None))
    }

    /// Returns the selector of the unit named `name`, as `unit:` and the
    /// name write it, quoted where it must be: what a rule that the program
    /// declares names with no text to read, whatever the name holds.
    #[must_use]
    pub fn unit(name: &str) -> Self {
        Self::of_node(Node::Unit(name.to_owned()))
    }

    /// Returns the selector of the path or glob `path`, from the codebase's
    /// top, as `//` and the path write it.
    #[must_use]
    pub fn at(path: &str) -> Self {
        Self::of_node(Node::Path(path.to_owned()))
    }

    /// Returns the selector of the files of this one, as `files(…)` writes
    /// it.
    #[must_use]
    pub fn files(self) -> Self {
        Self::of_node(Node::Call(
            Call::Files,
            Box::new(Arc::unwrap_or_clone(self.0)),
        ))
    }

    /// Returns the selector of the files that import a file or a package
    /// of this one, as `importers(…)` writes it with no point.
    #[must_use]
    pub fn importers(self) -> Self {
        Self::of_node(Node::Call(
            Call::Importers(None),
            Box::new(Arc::unwrap_or_clone(self.0)),
        ))
    }

    /// Returns the selector of what this one names and `other` does not, as
    /// `except` between their texts writes it.
    #[must_use]
    pub fn except(self, other: Self) -> Self {
        self.joined(Operator::Except, other)
    }

    /// Returns the selector of what both this one and `other` name, as
    /// `intersect` between their texts writes it.
    #[must_use]
    pub fn and(self, other: Self) -> Self {
        self.joined(Operator::Intersect, other)
    }

    /// Returns the selector of what this one or `other` names, as `union`
    /// between their texts writes it: what a rule's key that holds a list
    /// of texts names.
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        self.joined(Operator::Union, other)
    }

    /// Returns whether the selector names a set of units whatever graph it
    /// is asked of, its **sort** read from its text alone: a unit, the units
    /// of a set, and an operation each of whose operands names units; and
    /// whether it names a set of files otherwise (1.1, 2.5, 2.6 and 7 of
    /// `docs/spec/selector.md`). A rule's grain is its subject's sort (1.3 of
    /// `docs/spec/rules.md`).
    #[must_use]
    pub fn names_units(&self) -> bool {
        self.0.names_units()
    }

    /// Returns the path from the codebase's top that the selector is,
    /// where it is one path that is no glob, and nothing otherwise: a name
    /// of a set that, where it names nothing, a question offers the nearest
    /// files in place of.
    #[must_use]
    pub fn path(&self) -> Option<&str> {
        match self.node() {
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

    /// Returns the path from the codebase's top that the selector is, a
    /// glob or not, where it is one path; and nothing otherwise: what a
    /// match of units is written as.
    #[must_use]
    pub fn glob(&self) -> Option<&str> {
        match self.node() {
            Node::Path(path) => Some(path),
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

    /// Returns whether `glob`, a name or a glob over names, stands for the
    /// whole of `name`, part by whole part: a `*` for any run of a part's
    /// characters, and a part `**` for any number of whole parts (1.9,
    /// 1.10 and 1.13 of `docs/spec/selector.md`).
    #[must_use]
    pub fn stands_for(glob: &str, name: &str) -> bool {
        super::path::is_named(glob, name)
    }

    /// Returns whether the selector, where it is a path or a glob, names a
    /// file at `path`, a path from the codebase's top that no graph need
    /// hold: one that it stands for, or one under a folder that it stands
    /// for (1.8, 1.11 of `docs/spec/selector.md`); and nothing where it is
    /// anything else.
    #[must_use]
    pub fn names_path(&self, path: &str) -> Option<bool> {
        match self.node() {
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
        match self.node() {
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
    pub(super) fn node(&self) -> &Node {
        &self.0
    }

    /// Returns the selector of `node`.
    pub(super) fn of_node(node: Node) -> Self {
        Self(Arc::new(node))
    }

    /// Returns the operation of `operator` on this selector and `other`,
    /// made as [`Node::joined`] makes it. Where another selector holds this
    /// one and it is no operation of `operator`, it is shared as the first
    /// operand and not copied, so that the selectors that a rule set makes
    /// from one union, each less one of its operands, hold it once.
    fn joined(self, operator: Operator, other: Self) -> Self {
        let second = Arc::unwrap_or_clone(other.0);
        match &*self.0 {
            Node::Operation(inner, ..) if *inner == operator => {
                Self::of_node(Node::joined(operator, Arc::unwrap_or_clone(self.0), second))
            }
            Node::Operation(..)
            | Node::Path(_)
            | Node::Unit(_)
            | Node::External(_)
            | Node::Missing(_)
            | Node::Kind(_)
            | Node::Member
            | Node::Siblings
            | Node::Call(..) => Self::of_node(Node::Operation(operator, self.0, vec![second])),
        }
    }
}
