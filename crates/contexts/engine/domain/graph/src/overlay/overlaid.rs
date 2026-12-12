// SPDX-License-Identifier: MIT OR Apache-2.0
//! The snapshot of the graph that an overlay assumes over a frozen graph.

use super::assumed::Overlay;
use super::dropped::Missing;
use super::error::OverlayError;
use super::names::Names;
use super::outside::Outside;
use super::{files, rows, written};
use crate::graph::Graph;
use crate::id::Role;
use crate::snapshot::Snapshot;

impl<R: Role> Graph<'_, R> {
    /// Returns the snapshot of the graph that `overlay` assumes over this
    /// one: byte for byte what a freeze writes of this graph's content, less
    /// the edges cut and the files removed, with the imports and the files
    /// added, the edges and module names given and the names' giving, as
    /// [`Overlay`] says; this graph's own bytes where it assumes nothing.
    /// It is written from this graph's sections, copied where the overlay
    /// leaves them as they are, and not through a builder, and its time is
    /// linear in this graph's bytes. Its graph is read as any other, and
    /// its ids are its own: [`Alignment`](crate::Alignment) pairs its files
    /// with this graph's.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoFile`] for a path removed at which this
    /// graph holds no file, and [`OverlayError::Removed`] for one that the
    /// overlay names besides, the first in order; [`OverlayError::Nested`]
    /// for a path added where a file of the graph overlaid stands under it,
    /// or it under one, the first in order; [`OverlayError::NoFile`] for a
    /// cut that names a path at which this graph holds no file, the first
    /// in the order of the cuts; [`OverlayError::Unparented`] for a name of
    /// the table overlaid whose parent has no entry, the first in order;
    /// [`OverlayError::MissingName`] for a missing import given or kept,
    /// from the top, whose first part has no entry there, the first in
    /// order;
    /// [`OverlayError::ImportRoot`] for an edge into an external package
    /// that names none; and [`OverlayError::TooLarge`] where the graph
    /// assumed holds more than a snapshot counts.
    pub fn overlaid(&self, overlay: &Overlay) -> Result<Snapshot, OverlayError> {
        let sections = self.sections();
        let files = files::Files::of(&sections, overlay)?;
        let rewritten = rows::rewritten(&sections, &files, overlay)?;
        let names = Names::of(&sections, &files, overlay)?;
        names.judge_missing(&sections, &files, overlay)?;
        let outside = Outside::of(&sections, &files, overlay, &names)?;
        let missing = Missing::of(&sections, &files, overlay);
        let tables = (&outside, &names, missing.as_ref());
        written::written(&sections, &files, &rewritten, tables).ok_or(OverlayError::TooLarge)
    }
}
