// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change of a base into a head, and its starts (2.1 to 2.3 of `docs/spec/impact.md`).

use std::collections::BTreeSet;

use crate::graph::{Edge, External, Files, Graph};

/// A change: a base and a head, the files that it touches, and the files
/// that may load any file, which it leaves alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The graph of the base.
    pub base: Graph,
    /// The graph of the head.
    pub head: Graph,
    /// The files that the change adds, removes or edits.
    pub touched: Files,
    /// The files that may load any file.
    pub loads_any: Files,
}

/// Returns whether the file at `path` is a test module: its name begins
/// with `test_` or ends with `_test.py` (2.63 of `docs/spec/graph.md`).
#[must_use]
pub fn test_module(path: &str) -> bool {
    path.split('/')
        .next_back()
        .is_some_and(|name| name.starts_with("test_") || name.ends_with("_test.py"))
}

impl Change {
    /// Returns the files that both graphs hold, that the change leaves
    /// alone, and whose edges, into files and into external packages, are
    /// not the same in both (2.3).
    #[must_use]
    pub fn differing(&self) -> Files {
        let held = |graph: &Graph, file: &str| -> (BTreeSet<Edge>, BTreeSet<External>) {
            let edges = graph.edges().iter().filter(|edge| edge.from == *file);
            let outside = graph.externals().iter().filter(|edge| edge.file == *file);
            (edges.cloned().collect(), outside.cloned().collect())
        };
        let heads = self.head.file_set();
        self.base
            .file_set()
            .intersection(&heads)
            .filter(|file| !self.touched.contains(*file))
            .filter(|file| held(&self.base, file) != held(&self.head, file))
            .cloned()
            .collect()
    }

    /// Returns the starts: the files that the change touches, and those that
    /// it leaves alone and whose edges differ (2.2, 2.3).
    #[must_use]
    pub fn starts(&self) -> Files {
        self.touched.union(&self.differing()).cloned().collect()
    }

    /// Returns the test modules of the head (1.2).
    #[must_use]
    pub fn suite(&self) -> Files {
        let files = self.head.files().iter();
        files.filter(|file| test_module(file)).cloned().collect()
    }
}
