// SPDX-License-Identifier: MIT OR Apache-2.0
//! The frozen graph of one role, read from a snapshot: the bytes that a freeze gave, or bytes kept elsewhere once they are opened.

use std::fmt;
use std::marker::PhantomData;

use super::forest::Forest;
use super::left::StubsLeft;
use crate::aligned::Carried;
use crate::id::{Base, Head, Role};
use crate::snapshot::{Entering, Sections, Snapshot, Towards};

/// A frozen graph of the role `R`, read in place from the bytes of a
/// snapshot.
///
/// The graph borrows the snapshot and holds nothing else, so it is copied
/// freely, and nothing changes it: it has no method that takes it
/// mutably, it gives out no part of the bytes mutably, and the borrow
/// keeps their owner from changing them while a graph reads them. Every
/// answer is in the order of the paths, of the labels, of the names or of
/// the edge rows, so none depends on the order in which the content was given.
#[derive(Clone, Copy)]
pub struct Graph<'bytes, R: Role> {
    /// The snapshot's sections.
    pub(super) sections: Sections<'bytes>,
    /// The snapshot, which keeps what is derived from its bytes.
    snapshot: &'bytes Snapshot,
    /// The units given after the freeze, in place of the snapshot's, where
    /// some are.
    pub(super) forest: Option<&'bytes Forest<R>>,
    /// The missing imports whose stub is left, where some are.
    pub(super) left: Option<&'bytes StubsLeft>,
    /// The base's files that a change's moves carry to the head's paths,
    /// where some are given.
    pub(crate) carried: Option<&'bytes Carried>,
    /// The role whose ids the graph gives and takes.
    role: PhantomData<fn() -> R>,
}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the graph that `snapshot` holds, as a graph of the role `R`.
    #[must_use]
    pub fn of(snapshot: &'bytes Snapshot) -> Self {
        Self {
            sections: snapshot.sections(),
            snapshot,
            forest: None,
            left: None,
            carried: None,
            role: PhantomData,
        }
    }

    /// Returns the same graph with the units of `forest` in place of its
    /// own: the same files and edges, and units that may nest (4.2 of
    /// `docs/spec/graph.md`). The snapshot is not changed, so a kept graph
    /// serves every set of units.
    #[must_use]
    pub const fn with_units(self, forest: &'bytes Forest<R>) -> Self {
        Self {
            forest: Some(forest),
            ..self
        }
    }

    /// Returns the bytes of the snapshot that the graph reads.
    #[must_use]
    pub const fn as_bytes(&self) -> &'bytes [u8] {
        self.sections.whole()
    }

    /// Returns the snapshot's sections, to be read in place.
    pub(crate) const fn sections(&self) -> Sections<'bytes> {
        self.sections
    }

    /// Returns the edges by the file that they go to, which the snapshot
    /// derives on the first ask.
    pub(super) fn towards(&self) -> &'bytes Towards {
        self.snapshot.towards()
    }

    /// Returns the edges into each external package, which the snapshot
    /// derives on the first ask.
    pub(super) fn entering(&self) -> &'bytes Entering {
        self.snapshot.entering()
    }
}

impl<'bytes> Graph<'bytes, Head> {
    /// Returns the same head with each missing import of `left` read as
    /// writing its missing name, possibly: the head as compared with the
    /// bases that `left` was found against (2.90 of `docs/spec/graph.md`).
    /// The snapshot is not changed, so a kept graph serves every base.
    #[must_use]
    pub const fn with_left(self, left: &'bytes StubsLeft) -> Self {
        Self {
            left: Some(left),
            ..self
        }
    }
}

impl<'bytes> Graph<'bytes, Base> {
    /// Returns the same base with what `carried` carries: a path or a glob
    /// that names no file of it names the files that a change's moves carry
    /// to the head's paths that it names, as 7.11 of `docs/spec/rules.md`
    /// pairs them (7.1 there); one that names a file names what it names.
    /// The snapshot is not changed, so a kept graph serves every head.
    #[must_use]
    pub const fn with_moves(self, carried: &'bytes Carried) -> Self {
        Self {
            carried: Some(carried),
            ..self
        }
    }
}

/// Two graphs of one role are equal when their snapshots are the same
/// bytes, which the same content always gives.
impl<R: Role> PartialEq for Graph<'_, R> {
    fn eq(&self, other: &Self) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl<R: Role> Eq for Graph<'_, R> {}

impl<R: Role> fmt::Debug for Graph<'_, R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Graph({} files, {} edges, {} bytes)",
            self.files().len(),
            self.edge_count(),
            self.as_bytes().len()
        )
    }
}
