// SPDX-License-Identifier: MIT OR Apache-2.0
//! An edge, its certainty, its hop word and its mechanism, a point and the edges that a rule or a question follows, a graph read as one set of edges, and an edge into an external package (2.1 to 2.4, 2.6 to 2.11 and 2.26 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

use super::given::File;

/// Says how sure the graph is of an edge: surely there, or perhaps there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Certainty {
    /// The edge is surely there.
    Certain,
    /// The edge may be there.
    Possible,
}

/// Says when an edge's target loads, by its hop word: a fact of where the
/// edge's statement stands in its own file (2.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Loads {
    /// At import: a statement at the top level of its file.
    AtImport,
    /// Later: a statement inside a function or a method.
    Later,
    /// For types only: a statement that only a type checker reads.
    ForTypes,
}

/// A point that a rule or a question follows the edges up to, each
/// including what the one before it includes (2.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Point {
    /// `at-import`: the edges that load at import.
    AtImport,
    /// `loaded`: the edges that load at import or later.
    Loaded,
    /// `mentioned`: every edge, those for types only among them.
    Mentioned,
}

impl Point {
    /// Returns whether the point includes an edge whose target `loads` so (2.8).
    #[must_use]
    pub fn includes(self, loads: Loads) -> bool {
        #[cfg(test)]
        {
            use crate::rules::fault::{Fault, carries};
            if carries(Fault::PointIsASet) {
                return matches!(
                    (self, loads),
                    (Self::AtImport, Loads::AtImport)
                        | (Self::Loaded, Loads::Later)
                        | (Self::Mentioned, Loads::ForTypes)
                );
            }
        }
        match (self, loads) {
            (Self::AtImport | Self::Loaded | Self::Mentioned, Loads::AtImport)
            | (Self::Loaded | Self::Mentioned, Loads::Later)
            | (Self::Mentioned, Loads::ForTypes) => true,
            (Self::AtImport, Loads::Later | Loads::ForTypes) | (Self::Loaded, Loads::ForTypes) => {
                false
            }
        }
    }
}

/// The label of an edge's mechanism: how the edge is known (2.7). The labels
/// are an open set.
pub type Mechanism = String;

/// The label that [`Edge::new`] gives an edge: an import statement.
pub const IMPORT_STATEMENT: &str = "import statement";

/// The edges that a rule or a question follows: those up to a point, of the
/// mechanisms named, or of every mechanism where none is named (2.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Followed {
    /// The point.
    pub up_to: Point,
    /// The mechanisms named; `None`, or a set of none, names none, and so
    /// every mechanism.
    pub mechanisms: Option<BTreeSet<Mechanism>>,
}

/// What a question outside a rule follows: every edge, up to `mentioned`
/// and of every mechanism (3.7 of `docs/spec/selector.md`).
pub static EVERY: Followed = Followed::up_to(Point::Mentioned);

impl Followed {
    /// Returns what follows the edges up to `point`, of every mechanism.
    #[must_use]
    pub const fn up_to(point: Point) -> Self {
        Self {
            up_to: point,
            mechanisms: None,
        }
    }

    /// Returns what follows the edges up to `point`, of the mechanisms
    /// `named` alone, or of every mechanism where `named` holds none.
    #[must_use]
    pub fn naming(point: Point, named: &[&str]) -> Self {
        Self {
            up_to: point,
            mechanisms: Some(named.iter().map(|&label| label.to_owned()).collect()),
        }
    }

    /// Returns whether `edge` is followed: its hop word included by the
    /// point, and its mechanism named, or none named (2.9).
    #[must_use]
    pub fn follows(&self, edge: &Edge) -> bool {
        self.up_to.includes(edge.loads)
            && self
                .mechanisms
                .as_ref()
                .is_none_or(|named| named.is_empty() || named.contains(&edge.mechanism))
    }

    /// Returns whether `edge`, into an external package, is followed, as an
    /// edge by an import statement is (2.26).
    #[must_use]
    pub fn follows_out(&self, edge: &External) -> bool {
        self.up_to.includes(edge.loads)
            && self
                .mechanisms
                .as_ref()
                .is_none_or(|named| named.is_empty() || named.contains(IMPORT_STATEMENT))
    }
}

impl Default for Followed {
    fn default() -> Self {
        EVERY.clone()
    }
}

/// An edge: the file `from` can load the file `to`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    /// The file that can load.
    pub from: File,
    /// The file that it can load.
    pub to: File,
    /// How sure the graph is of the edge.
    pub certainty: Certainty,
    /// When `to` loads, by its hop word.
    pub loads: Loads,
    /// How the edge is known.
    pub mechanism: Mechanism,
}

impl Edge {
    /// Returns an edge from `from` to `to` of `certainty`, that loads at
    /// import and is known by an import statement.
    #[must_use]
    pub fn new(from: &str, to: &str, certainty: Certainty) -> Self {
        Self::known(from, to, certainty, Loads::AtImport, IMPORT_STATEMENT)
    }

    /// Returns an edge from `from` to `to` of `certainty`, whose target
    /// `loads` so, known by `mechanism`.
    #[must_use]
    pub fn known(
        from: &str,
        to: &str,
        certainty: Certainty,
        loads: Loads,
        mechanism: &str,
    ) -> Self {
        Self {
            from: from.to_owned(),
            to: to.to_owned(),
            certainty,
            loads,
            mechanism: mechanism.to_owned(),
        }
    }
}

/// A graph read as one set of edges, each a pair of files from the first to
/// the second: the certain graph or the possible graph (2.4), as followed
/// (2.11).
pub type Edges = BTreeSet<(File, File)>;

/// An edge into an external package, a node that is no file: certain, by an
/// import statement (2.26).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct External {
    /// The file whose statement names the package.
    pub file: File,
    /// The package's name: one part, its import root, or the dotted name
    /// down to the part that a namespace package lacks.
    pub package: String,
    /// The hop word of where the statement stands.
    pub loads: Loads,
}
