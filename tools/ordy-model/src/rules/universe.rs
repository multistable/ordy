// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's universe: the files that it judges, by their kind or as a set that the rule names, and the selector that names one, which follows no edge (1.10, 1.11, 1.18 and 1.19 of `docs/spec/rules.md`).

use crate::graph::{File, Files, Graph, Kind};
use crate::selector::{Selector, Set, is_named, path_names};

/// A rule's universe: the files that it judges, by their kind (1.10, 1.11),
/// or as the set that the rule names (1.18).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Universe {
    /// The source files alone: what a rule judges where it says nothing of
    /// tests.
    Sources,
    /// The files of both kinds: what a rule judges where it says that it
    /// judges the tests too.
    WithTests,
    /// The files that a selector names on the graph, of either kind: what a
    /// rule judges where it names its universe.
    Named(Plain),
}

impl Universe {
    /// Returns the graph that a rule of this universe is judged on: the
    /// graph of its source files alone, the graph itself, or the graph of
    /// the files that the rule names (1.10).
    #[must_use]
    pub fn of(&self, graph: &Graph) -> Graph {
        #[cfg(test)]
        {
            use super::fault::{Fault, carries};
            if carries(Fault::JudgesTestsByDefault) {
                return graph.clone();
            }
            if carries(Fault::IgnoresANamedUniverse) && matches!(self, Self::Named(_)) {
                return graph.sources();
            }
        }
        match self {
            Self::Sources => graph.sources(),
            Self::WithTests => graph.within(&graph.file_set()),
            Self::Named(set) => graph.within(&set.files(graph)),
        }
    }
}

/// The selector that names a universe: a list of paths, a unit or a kind,
/// or the union, the intersection or the difference of two such selectors,
/// or the units or the files of one, and nothing else, so that it follows no edge and names no member (1.19).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Plain {
    /// The files at these paths, and none where the graph has no file.
    Paths(Vec<File>),
    /// The files of the unit of this name, and none where no unit has it.
    Unit(String),
    /// The files of this kind.
    Kind(Kind),
    /// The union of two sets.
    Union(Box<Self>, Box<Self>),
    /// The intersection of two sets.
    Intersection(Box<Self>, Box<Self>),
    /// The difference of two sets: the files of the first not in the second.
    Difference(Box<Self>, Box<Self>),
    /// The units that hold a file of a set, by their files.
    Units(Box<Self>),
    /// The files of a set.
    Files(Box<Self>),
}

impl Plain {
    /// Returns the selector of the files at `paths`.
    #[must_use]
    pub fn paths(paths: &[&str]) -> Self {
        Self::Paths(paths.iter().map(|&path| path.to_owned()).collect())
    }

    /// Returns `selector` as one that names a universe, or `None` where it
    /// holds a reach, a dependents, an imports or an importers, which follow
    /// edges, an external package, which is no file, or `self` or `siblings(self)`, which name a member.
    #[must_use]
    pub fn of(selector: &Selector) -> Option<Self> {
        let both = |first: &Selector, second: &Selector| {
            Some((Box::new(Self::of(first)?), Box::new(Self::of(second)?)))
        };
        Some(match selector {
            Selector::Paths(paths) => Self::Paths(paths.clone()),
            Selector::Unit(name) => Self::Unit(name.clone()),
            Selector::Kind(kind) => Self::Kind(*kind),
            Selector::Union(first, second) => {
                let (first, second) = both(first, second)?;
                Self::Union(first, second)
            }
            Selector::Intersection(first, second) => {
                let (first, second) = both(first, second)?;
                Self::Intersection(first, second)
            }
            Selector::Difference(first, second) => {
                let (first, second) = both(first, second)?;
                Self::Difference(first, second)
            }
            Selector::Units(set) => Self::Units(Box::new(Self::of(set)?)),
            Selector::Files(set) => Self::Files(Box::new(Self::of(set)?)),
            Selector::External(_)
            | Selector::Missing(_)
            | Selector::Reach(..)
            | Selector::Dependents(..)
            | Selector::Imports(..)
            | Selector::Importers(..)
            | Selector::Member
            | Selector::Siblings => return None,
        })
    }

    /// Returns the files that the selector names on `graph`, of either
    /// kind, as a selector asked outside a rule names them (1.18).
    #[must_use]
    pub fn files(&self, graph: &Graph) -> Files {
        match self {
            Self::Paths(paths) => graph
                .file_set()
                .into_iter()
                .filter(|file| paths.iter().any(|path| path_names(path, file)))
                .collect(),
            Self::Unit(name) => graph
                .units()
                .iter()
                .filter(|unit| is_named(name, &unit.name))
                .flat_map(|unit| unit.files.iter().cloned())
                .collect(),
            Self::Kind(kind) => graph.files_of(*kind),
            Self::Union(first, second) => first
                .files(graph)
                .union(&second.files(graph))
                .cloned()
                .collect(),
            Self::Intersection(first, second) => first
                .files(graph)
                .intersection(&second.files(graph))
                .cloned()
                .collect(),
            Self::Difference(first, second) => first
                .files(graph)
                .difference(&second.files(graph))
                .cloned()
                .collect(),
            Self::Units(set) => {
                let units = Set::of(&set.files(graph)).units(graph);
                Set::Units(units).files(graph)
            }
            Self::Files(set) => set.files(graph),
        }
    }
}
