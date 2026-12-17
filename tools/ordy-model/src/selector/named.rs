// SPDX-License-Identifier: MIT OR Apache-2.0
//! The set that a selector names: some files and external packages of a graph, or some of its units (1.1, 2.5, 2.6, 7.1 to 7.5 of `docs/spec/selector.md`).

use std::collections::BTreeSet;

use crate::graph::{File, Files, Graph};

/// A file or an external package, as a set of files holds it (1.1).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Node {
    /// The file at this path.
    File(File),
    /// The external package of this dotted name.
    External(String),
    /// The missing name of this text, as the graph keeps it (1.16).
    Missing(String),
}

/// Some files and external packages of a graph.
pub type Nodes = BTreeSet<Node>;

/// A set, of one of the two sorts (1.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Set {
    /// A set of files, with the external packages that it holds.
    Files(Nodes),
    /// A set of units, by their names.
    Units(BTreeSet<String>),
}

impl Set {
    /// Returns the set of files `files`.
    #[must_use]
    pub fn of(files: &Files) -> Self {
        Self::Files(files.iter().cloned().map(Node::File).collect())
    }

    /// Returns what the set holds of files and external packages: its own, or
    /// the files of its units, which a set of units stands for (7.5).
    #[must_use]
    pub fn nodes(&self, graph: &Graph) -> Nodes {
        match self {
            Self::Files(nodes) => nodes.clone(),
            Self::Units(names) => names
                .iter()
                .flat_map(|name| graph.unit_files(name))
                .map(Node::File)
                .collect(),
        }
    }

    /// Returns the files of the set, and none of its external packages (7.3
    /// and 7.4).
    #[must_use]
    pub fn files(&self, graph: &Graph) -> Files {
        self.nodes(graph)
            .into_iter()
            .filter_map(|node| match node {
                Node::File(file) => Some(file),
                Node::External(_) | Node::Missing(_) => None,
            })
            .collect()
    }

    /// Returns the units of the set: its own, or those that hold a file of it
    /// (7.1, 7.2).
    #[must_use]
    pub fn units(&self, graph: &Graph) -> BTreeSet<String> {
        match self {
            Self::Units(names) => names.clone(),
            Self::Files(_) => {
                let files = self.files(graph);
                graph
                    .units()
                    .iter()
                    .filter(|unit| unit.files.iter().any(|file| files.contains(file)))
                    .map(|unit| unit.name.clone())
                    .collect()
            }
        }
    }

    /// Returns the set that `join` makes of this one and `other`: of two sets
    /// of units, a set of units (2.5), and otherwise a set of files (2.6).
    pub(crate) fn joined(&self, other: &Self, graph: &Graph, join: Join) -> Self {
        match (self, other) {
            (Self::Units(one), Self::Units(two)) => Self::Units(join.of(one, two)),
            (Self::Files(_), Self::Files(_) | Self::Units(_))
            | (Self::Units(_), Self::Files(_)) => {
                Self::Files(join.of(&self.nodes(graph), &other.nodes(graph)))
            }
        }
    }
}

/// An operator that joins two sets (section 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Join {
    /// The union (2.1).
    Union,
    /// The intersection (2.2).
    Intersection,
    /// The difference (2.3).
    Difference,
}

impl Join {
    /// Returns what the operator makes of `one` and `two`.
    fn of<T: Ord + Clone>(self, one: &BTreeSet<T>, two: &BTreeSet<T>) -> BTreeSet<T> {
        match self {
            Self::Union => one.union(two).cloned().collect(),
            Self::Intersection => one.intersection(two).cloned().collect(),
            Self::Difference => one.difference(two).cloned().collect(),
        }
    }
}
