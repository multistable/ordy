// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dotted names that each file's lookups asked, kept beside a graph's content: what tells which files a change of the paths may move.

use super::builder::Builder;

/// How a file's lookup asked a dotted name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AskedBy {
    /// Looked up on the roots, from an import, a string or a declaration
    /// of the file (2.56 of `docs/spec/graph.md`).
    Roots,
    /// Looked up through a basedir before the roots (2.79).
    Basedir,
    /// The start of a folded string whose value is open, which loads
    /// every file under the package that it names (2.71); or a path that a
    /// child pytest is given, written from the top after a `/`, which loads
    /// the file at it or the files beneath it (2.88).
    Open,
    /// The start of the names that a call listing modules gives, which
    /// loads every file under the package that it names (2.84).
    Discovery,
}

impl Builder {
    /// Keeps that the file at `path` asked the dotted name `name`, as `by`
    /// says, beside the content: a name asked twice alike is kept once.
    pub fn asked(&mut self, path: &str, name: &str, by: AskedBy) {
        self.asks.insert((path.into(), name.into(), by));
    }

    /// Returns the bytes that keep each dotted name that a file asked, as
    /// [`Asks::written`](crate::Asks::written) writes them, of a codebase
    /// whose paths are `paths`, in order: none where a file that asked is
    /// not among them, or the asks are more than the bytes count.
    #[must_use]
    pub fn asks_written(&self, paths: &[&str]) -> Option<Vec<u8>> {
        let asked = self
            .asks
            .iter()
            .map(|(path, name, by)| (&**path, &**name, *by));
        crate::Asks::written(asked, paths)
    }

    /// Returns each dotted name that a file asked, by the file's path,
    /// with how, each once, in the order of the paths, then the names.
    #[must_use]
    pub fn asks(&self) -> Vec<(String, String, AskedBy)> {
        let ask = |(path, name, by): &(Box<str>, Box<str>, AskedBy)| {
            (path.to_string(), name.to_string(), *by)
        };
        self.asks.iter().map(ask).collect()
    }
}
