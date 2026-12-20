// SPDX-License-Identifier: MIT OR Apache-2.0
//! A frozen graph opened again from the bytes of its snapshot, to be read and never changed: what a reader outside a run is handed, as the Python package is (`docs/spec/python.md`), its files by their module names, and grimp's graph of its modules, which the compatible reading builds (section 7 of `docs/spec/compat.md`).

use compat::{Externals, ModuleGraph, TypeChecking, Unbuilt};
use graph::{FileId, Graph, Head, OpenError, Snapshot};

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
        self.paths(self.graph().files())
    }

    /// Returns the paths of the files that bear the module name `module`,
    /// in the order of their paths: several where several files bear it, and
    /// none where no file does, as for a package with no file (1.10 and 1.11
    /// of `docs/spec/graph.md`).
    #[must_use]
    pub fn files_of(&self, module: &str) -> Vec<String> {
        let graph = self.graph();
        let given = graph.files_of(graph.gives(module));
        self.paths(
            given
                .into_iter()
                .filter(|file| graph.module(*file) == Some(module)),
        )
    }

    /// Returns the paths of the files that have no module name, in the order
    /// of their paths (1.10 of `docs/spec/graph.md`).
    #[must_use]
    pub fn unnamed(&self) -> Vec<String> {
        let graph = self.graph();
        self.paths(graph.files().filter(|file| graph.module(*file).is_none()))
    }

    /// Returns the graph, read where it lies.
    pub(crate) fn graph(&self) -> Graph<'_, Head> {
        Graph::of(&self.snapshot)
    }

    /// Returns the paths of `files`, files of the graph, in their order.
    fn paths(&self, files: impl Iterator<Item = FileId<Head>>) -> Vec<String> {
        let graph = self.graph();
        files
            .filter_map(|file| graph.path(file).map(str::to_owned))
            .collect()
    }

    /// Returns grimp's graph of the modules of the root packages
    /// `packages`, found on the path of the folders `folders`, in their
    /// order, as grimp's two options ask: what the compatible reading
    /// judges contracts on, to be asked grimp's read-only queries.
    ///
    /// # Errors
    ///
    /// Why grimp builds no graph: a root package that is a module, one not
    /// found on the path, or one inside a regular package.
    pub fn modules(
        &self,
        folders: &[String],
        packages: &[String],
        options: (Externals, TypeChecking),
    ) -> Result<ModuleGraph, Unbuilt> {
        ModuleGraph::of(&self.graph(), folders, packages, options)
    }
}

#[cfg(test)]
mod tests;
