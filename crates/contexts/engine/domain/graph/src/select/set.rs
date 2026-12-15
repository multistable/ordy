// SPDX-License-Identifier: MIT OR Apache-2.0
//! The set that a selector names: some files, external packages and missing names of a graph, or some of its units (1.1, 2.1 to 2.6 and 7.1 to 7.5 of `docs/spec/selector.md`).

use std::collections::BTreeSet;

use crate::algo::Nodes;
use crate::graph::Graph;
use crate::id::{ExternalId, FileId, Role, UnitId};
use crate::row::Row;

/// The set that a selector names on a graph, of one of two sorts: a set of
/// files, some files of the graph, some of its external packages and some
/// of the missing names that its files write; or a set of units, some of
/// its units. It is read beside the graph that it is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set<R: Role>(Sort<R>);

/// The two sorts of a set.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Sort<R: Role> {
    /// A set of files, with its external packages and its missing names.
    Files(Row<FileId<R>>, Row<ExternalId<R>>, Names),
    /// A set of units.
    Units(Row<UnitId<R>>),
}

/// Missing names, each as the graph keeps it (1.16 of
/// `docs/spec/selector.md`).
type Names = BTreeSet<Box<str>>;

/// An operator that joins two sets.
#[derive(Clone, Copy)]
enum Join {
    Union,
    Intersection,
    Difference,
}

impl Join {
    /// Returns what the operator makes of two rows.
    fn of<I: crate::id::Id>(self, one: Row<I>, other: &Row<I>) -> Row<I> {
        match self {
            Self::Union => one.union(other),
            Self::Intersection => one.intersection(other),
            Self::Difference => one.difference(other),
        }
    }

    /// Returns what the operator makes of two sets of missing names.
    fn of_names(self, one: &Names, other: &Names) -> Names {
        match self {
            Self::Union => one.union(other).cloned().collect(),
            Self::Intersection => one.intersection(other).cloned().collect(),
            Self::Difference => one.difference(other).cloned().collect(),
        }
    }
}

impl<R: Role> Set<R> {
    /// Returns the set of files that holds `files` and `externals`.
    pub fn of_files(
        files: impl IntoIterator<Item = FileId<R>>,
        externals: impl IntoIterator<Item = ExternalId<R>>,
    ) -> Self {
        Self(Sort::Files(
            files.into_iter().collect(),
            externals.into_iter().collect(),
            Names::new(),
        ))
    }

    /// Returns the set of files that holds the missing names `names`
    /// alone.
    pub fn of_missing<'n>(names: impl IntoIterator<Item = &'n str>) -> Self {
        let names = names.into_iter().map(Box::from).collect();
        Self(Sort::Files(Row::none(), Row::none(), names))
    }

    /// Returns the set of files that holds `nodes`.
    pub(super) fn of_nodes(nodes: Nodes<R>) -> Self {
        Self(Sort::Files(nodes.0, nodes.1, Names::new()))
    }

    /// Returns the set with `names` as its missing names, where it is a set
    /// of files; a set of units as it is.
    pub(super) fn naming(self, names: Names) -> Self {
        match self.0 {
            Sort::Files(files, externals, _) => Self(Sort::Files(files, externals, names)),
            Sort::Units(units) => Self(Sort::Units(units)),
        }
    }

    /// Returns the set of units that holds `units`.
    pub fn of_units(units: impl IntoIterator<Item = UnitId<R>>) -> Self {
        Self(Sort::Units(units.into_iter().collect()))
    }

    /// Returns the set as a set of files: its own, or the files of its
    /// units, with its external packages and its missing names.
    #[must_use]
    pub fn into_files(self, graph: &Graph<'_, R>) -> Self {
        let names = self.clone().into_missing();
        Self::of_nodes(self.into_nodes(graph)).naming(names)
    }

    /// Returns whether it is a set of units.
    #[must_use]
    pub const fn is_of_units(&self) -> bool {
        match self.0 {
            Sort::Units(_) => true,
            Sort::Files(..) => false,
        }
    }

    /// Returns the files of the set on `graph`, in the order of their paths:
    /// its own, or those of its units.
    pub fn files(&self, graph: &Graph<'_, R>) -> impl Iterator<Item = FileId<R>> {
        self.nodes(graph).0.iter().collect::<Vec<_>>().into_iter()
    }

    /// Returns the number of files that [`Set::files`] gives, of a set of
    /// files without reading them one by one.
    #[must_use]
    pub fn file_count(&self, graph: &Graph<'_, R>) -> usize {
        match &self.0 {
            Sort::Files(files, ..) => files.len(),
            Sort::Units(_) => self.nodes(graph).0.len(),
        }
    }

    /// Returns the external packages of the set, in the order of their
    /// names; none of a set of units.
    pub fn externals(&self) -> impl Iterator<Item = ExternalId<R>> {
        match &self.0 {
            Sort::Files(_, externals, _) => Some(externals.iter()),
            Sort::Units(_) => None,
        }
        .into_iter()
        .flatten()
    }

    /// Returns the missing names of the set, in their order; none of a set
    /// of units.
    pub fn missing(&self) -> impl Iterator<Item = &str> {
        match &self.0 {
            Sort::Files(_, _, names) => Some(names.iter().map(AsRef::as_ref)),
            Sort::Units(_) => None,
        }
        .into_iter()
        .flatten()
    }

    /// Returns the missing names of the set, of a set that is no longer
    /// read; none of a set of units.
    pub(super) fn into_missing(self) -> Names {
        match self.0 {
            Sort::Files(_, _, names) => names,
            Sort::Units(_) => Names::new(),
        }
    }

    /// Returns the units of the set on `graph`, in the order of their names:
    /// its own, or each that holds a file of it, the units that hold those
    /// among them (7.1 of `docs/spec/selector.md`).
    pub fn units(&self, graph: &Graph<'_, R>) -> impl Iterator<Item = UnitId<R>> {
        let row: Row<UnitId<R>> = match &self.0 {
            Sort::Units(units) => units.clone(),
            Sort::Files(files, ..) => files.iter().flat_map(|file| graph.units_of(file)).collect(),
        };
        row.iter().collect::<Vec<_>>().into_iter()
    }

    /// Returns whether the set on `graph` holds `file`, or a unit of it does.
    #[must_use]
    pub fn holds_file(&self, graph: &Graph<'_, R>, file: FileId<R>) -> bool {
        match &self.0 {
            Sort::Files(files, ..) => files.contains(file),
            Sort::Units(units) => graph.units_of(file).any(|unit| units.contains(unit)),
        }
    }

    /// Returns what is in this set or in `other`, both of `graph`.
    #[must_use]
    pub fn union(self, other: Self, graph: &Graph<'_, R>) -> Self {
        self.joined(Join::Union, other, graph)
    }

    /// Returns what is in this set and in `other`, both of `graph`.
    #[must_use]
    pub fn intersection(self, other: Self, graph: &Graph<'_, R>) -> Self {
        self.joined(Join::Intersection, other, graph)
    }

    /// Returns what is in this set and not in `other`, both of `graph`.
    #[must_use]
    pub fn difference(self, other: Self, graph: &Graph<'_, R>) -> Self {
        self.joined(Join::Difference, other, graph)
    }

    /// Returns what `join` makes of this set and `other`: of two sets of
    /// units a set of units, and otherwise a set of files.
    fn joined(self, join: Join, other: Self, graph: &Graph<'_, R>) -> Self {
        Self(match (self.0, other.0) {
            (Sort::Units(one), Sort::Units(other)) => Sort::Units(join.of(one, &other)),
            (one @ Sort::Files(..), other @ (Sort::Files(..) | Sort::Units(_)))
            | (one @ Sort::Units(_), other @ Sort::Files(..)) => {
                let (one, other) = (Self(one), Self(other));
                // The missing names alone are copied, and never the rows
                // that the join reads in place.
                let names = |set: &Self| -> Names { set.missing().map(Box::from).collect() };
                let (names, more) = (names(&one), names(&other));
                let (files, externals) = one.into_nodes(graph);
                let (others, beyond) = other.into_nodes(graph);
                Sort::Files(
                    join.of(files, &others),
                    join.of(externals, &beyond),
                    join.of_names(&names, &more),
                )
            }
        })
    }

    /// Returns the set of files with those of `files` alone, and its
    /// external packages; a set of units as it is.
    pub(super) fn held(self, files: &Row<FileId<R>>) -> Self {
        match self.0 {
            Sort::Files(own, externals, names) => {
                Self(Sort::Files(own.intersection(files), externals, names))
            }
            Sort::Units(units) => Self(Sort::Units(units)),
        }
    }

    /// Returns the files and the external packages of the set on `graph`:
    /// its own, or the files of its units, for which it stands.
    fn nodes(&self, graph: &Graph<'_, R>) -> Nodes<R> {
        self.clone().into_nodes(graph)
    }

    /// Returns what [`Set::nodes`] returns, of a set that is no longer read.
    pub(super) fn into_nodes(self, graph: &Graph<'_, R>) -> Nodes<R> {
        match self.0 {
            Sort::Files(files, externals, _) => (files, externals),
            Sort::Units(units) => (
                units
                    .iter()
                    .flat_map(|unit| graph.unit_files(unit))
                    .collect(),
                Row::none(),
            ),
        }
    }
}
