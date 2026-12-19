// SPDX-License-Identifier: MIT OR Apache-2.0
//! A frozen graph opened again from the bytes of its snapshot, to be read and never changed: what a reader outside a run is handed, as the Python package is (`docs/spec/python.md`).

use graph::{Graph, Head, OpenError, Snapshot};

/// A frozen graph opened from the bytes of its snapshot.
///
/// No method changes it, and none gives its bytes out to be changed: it is
/// read where it lies, as long as it is held.
pub struct Opened {
    /// The snapshot that the bytes hold.
    snapshot: Snapshot,
}

/// Why bytes open no graph, in the engine's own words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unopened {
    /// The bytes do not open as a snapshot does: they are some other file.
    Foreign,
    /// The bytes are a snapshot of a layout that this build does not read:
    /// another major, written by another version of the program.
    OtherLayout,
    /// The bytes are a snapshot that is cut short, does not hold its seal,
    /// or holds what its layout does not admit.
    Damaged,
}

impl From<OpenError> for Unopened {
    fn from(error: OpenError) -> Self {
        match error {
            OpenError::Unrecognised => Self::Foreign,
            OpenError::UnknownMajor { .. } => Self::OtherLayout,
            OpenError::Unversioned
            | OpenError::Corrupt
            | OpenError::Malformed { .. }
            | OpenError::Trailing { .. } => Self::Damaged,
        }
    }
}

impl Opened {
    /// Returns the graph that `bytes` hold, every part of them held as the
    /// snapshot's reader holds it before anything is read.
    ///
    /// # Errors
    ///
    /// [`Unopened::Foreign`] for bytes that are no snapshot,
    /// [`Unopened::OtherLayout`] for a snapshot of another major, and
    /// [`Unopened::Damaged`] for one that is cut short or damaged.
    pub fn read(bytes: Vec<u8>) -> Result<Self, Unopened> {
        Ok(Self {
            snapshot: Snapshot::open(bytes)?,
        })
    }

    /// Returns the paths of the graph's files, in the order of their paths,
    /// compared byte by byte.
    #[must_use]
    pub fn files(&self) -> Vec<String> {
        let graph: Graph<'_, Head> = Graph::of(&self.snapshot);
        graph
            .files()
            .filter_map(|file| graph.path(file).map(str::to_owned))
            .collect()
    }
}

#[cfg(test)]
mod tests;
