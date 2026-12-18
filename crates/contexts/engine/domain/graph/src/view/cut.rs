// SPDX-License-Identifier: MIT OR Apache-2.0
//! A cut: edges that a view does not follow, each from a file to a file or into an external package, given by its two ends, and missing imports that a forbid with `direct = true` does not judge, each by its file and the name that it writes (1.35 and 1.37 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use crate::algo::Node;
use crate::id::{ExternalId, FileId, Role};

/// Edges that a view does not follow, each given by its two ends: a file,
/// and the file or the external package that it goes to. Every edge
/// between the two is cut, whatever its mechanism, its hop word and its
/// certainty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut<R: Role> {
    /// The edges between two files.
    files: BTreeSet<(FileId<R>, FileId<R>)>,
    /// The edges into external packages.
    packages: BTreeSet<(FileId<R>, ExternalId<R>)>,
    /// The files that an edge cut leaves.
    leaving: BTreeSet<FileId<R>>,
    /// The files that an edge cut between two files goes to.
    entering: BTreeSet<FileId<R>>,
    /// The missing imports cut, each by its file and the missing name that
    /// it writes.
    missing: BTreeSet<(FileId<R>, String)>,
}

impl<R: Role> Cut<R> {
    /// Returns the cut of each edge from the file of each pair to its
    /// node, a file or an external package.
    #[must_use]
    pub fn of(edges: impl IntoIterator<Item = (FileId<R>, Node<R>)>) -> Self {
        let mut cut = Self {
            files: BTreeSet::new(),
            packages: BTreeSet::new(),
            leaving: BTreeSet::new(),
            entering: BTreeSet::new(),
            missing: BTreeSet::new(),
        };
        for (from, to) in edges {
            cut.leaving.insert(from);
            match to {
                Node::File(file) => {
                    cut.files.insert((from, file));
                    cut.entering.insert(file);
                }
                Node::External(package) => {
                    cut.packages.insert((from, package));
                }
            }
        }
        cut
    }

    /// Returns the same cut, which also cuts each missing import of
    /// `missing`, by its file and the missing name that it writes.
    #[must_use]
    pub fn with_missing(mut self, missing: impl IntoIterator<Item = (FileId<R>, String)>) -> Self {
        self.missing.extend(missing);
        self
    }

    /// Returns the cut of every edge and every missing import that this one
    /// or `other` cuts.
    pub(crate) fn and(&self, other: &Self) -> Self {
        Self {
            files: &self.files | &other.files,
            packages: &self.packages | &other.packages,
            leaving: &self.leaving | &other.leaving,
            entering: &self.entering | &other.entering,
            missing: &self.missing | &other.missing,
        }
    }

    /// Returns whether the cut holds no edge and no missing import.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.leaving.is_empty() && self.missing.is_empty()
    }

    /// Returns whether the missing imports by which `from` writes `name`
    /// are cut.
    #[must_use]
    pub fn cuts_missing(&self, from: FileId<R>, name: &str) -> bool {
        !self.missing.is_empty() && self.missing.contains(&(from, name.to_owned()))
    }

    /// Returns whether the edges from `from` to the file `to` are cut.
    pub(crate) fn cuts(&self, from: FileId<R>, to: FileId<R>) -> bool {
        self.files.contains(&(from, to))
    }

    /// Returns whether the edges from `from` into `package` are cut.
    pub(crate) fn cuts_out(&self, from: FileId<R>, package: ExternalId<R>) -> bool {
        self.packages.contains(&(from, package))
    }

    /// Returns whether an edge from `file` is cut.
    pub(crate) fn leaves(&self, file: FileId<R>) -> bool {
        self.leaving.contains(&file)
    }

    /// Returns whether an edge between two files that goes to `file` is
    /// cut.
    pub(crate) fn enters(&self, file: FileId<R>) -> bool {
        self.entering.contains(&file)
    }
}
