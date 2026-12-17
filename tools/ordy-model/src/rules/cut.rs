// SPDX-License-Identifier: MIT OR Apache-2.0
//! A cut: edges that a rule's routes and what its members name do not follow, each given by its two ends, and missing imports that a forbid with `direct = true` does not judge, each by its file and its name (1.35 to 1.37 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use crate::graph::{Edges, File};

/// Edges that a rule's routes, and what its members name, do not follow:
/// each given by its two ends, every edge between them cut whatever its
/// mechanism, hop word and certainty (1.35).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cut {
    /// The edges between two files, each by its file and the file that it
    /// goes to.
    pub files: BTreeSet<(File, File)>,
    /// The edges into external packages, each by its file and the
    /// package's dotted name.
    pub packages: BTreeSet<(File, String)>,
    /// The missing imports, each by its file and the missing name that it
    /// writes.
    pub missing: BTreeSet<(File, String)>,
}

impl Cut {
    /// Returns `edges` without those that the cut holds.
    #[must_use]
    pub fn left(&self, edges: Edges) -> Edges {
        edges
            .into_iter()
            .filter(|edge| !self.files.contains(edge))
            .collect()
    }

    /// Returns whether the edges from `file` into `package` are cut.
    #[must_use]
    pub fn cuts_out(&self, file: &str, package: &str) -> bool {
        self.packages
            .contains(&(file.to_owned(), package.to_owned()))
    }

    /// Returns whether the missing imports by which `file` writes `name`
    /// are cut.
    #[must_use]
    pub fn cuts_missing(&self, file: &str, name: &str) -> bool {
        self.missing.contains(&(file.to_owned(), name.to_owned()))
    }
}
