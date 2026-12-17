// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files of a codebase a build reads the bytes and the facts of: every file, or those that a check in the compatible reading can be answered by (2.11 of `docs/spec/compat.md`).

use compat::Packages;

/// The name of a package's own file, whose facts linking reads for the module name of every file beneath it (2.37 of `docs/spec/graph.md`).
const INIT: &str = "__init__.py";

/// Names which files of a codebase a build reads: every other file stands, a file of the graph with its kind and its module name, and says nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reads<'p> {
    /// Every file of the codebase.
    Every,
    /// The files that the root packages' folders may hold, wherever a root finds them, and every package's `__init__.py`: what a check in the compatible reading reads of a file's facts, its module table's files' imports and the module name of every file.
    Packages(&'p Packages),
}

impl Reads<'_> {
    /// Returns whether the build reads the file of the codebase at `path`.
    pub(crate) fn reads(self, path: &str) -> bool {
        match self {
            Self::Every => true,
            Self::Packages(packages) => {
                let name = path.rsplit_once('/').map_or(path, |(_, name)| name);
                name == INIT || packages.may_hold(path)
            }
        }
    }
}
