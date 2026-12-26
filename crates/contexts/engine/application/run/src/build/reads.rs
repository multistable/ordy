// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files of a codebase a build reads the bytes and the facts of: every file, or those that a check in the compatible reading can be answered by (2.11 of `docs/spec/compat.md`).

use compat::Packages;
use facts::{Facts, Guard, Within};
use ports::{Cache, Stored};

/// The name of a package's own file, whose facts linking reads for the module name of every file beneath it (2.37 of `docs/spec/graph.md`).
const INIT: &str = "__init__.py";

/// Names which files of a codebase a build reads: every other file stands, a file of the graph with its kind and its module name, and says nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reads<'p> {
    /// Every file of the codebase.
    Every,
    /// The files that the root packages' folders may hold, wherever a root finds them, and every package's `__init__.py`: what a check in the compatible reading reads of a file's facts, its module table's files' imports and the module name of every file.
    Packages(&'p Packages),
    /// The files of `Packages`, a guard for type checking told by its name: what a check reads that leaves out the imports for type checking, as grimp leaves them out (2.10 there).
    Named(&'p Packages),
}

impl Reads<'_> {
    /// Makes each named guard of `files` one for type checking, where this reading tells a guard by its name: in memory alone, once what was read of the files is kept and before it is linked.
    pub(crate) fn told(self, files: &mut [(String, Facts)]) {
        let Self::Named(_) = self else { return };
        for (_, facts) in files {
            let guards = facts.named_guards.iter();
            for at in guards.filter_map(|guard| usize::try_from(*guard).ok()) {
                if let Some(held) = facts.enclosures.get_mut(at) {
                    held.within = Within::Guard(Guard::TypeChecking);
                }
            }
        }
    }

    /// Returns whether the build reads the file of the codebase at `path`.
    pub(crate) fn reads(self, path: &str) -> bool {
        match self {
            Self::Every => true,
            Self::Packages(packages) | Self::Named(packages) => {
                let name = path.rsplit_once('/').map_or(path, |(_, name)| name);
                name == INIT || packages.may_hold(path)
            }
        }
    }

    /// Writes what a build that reads these files kept in `cache`: as a part where it reads a part, so that a tree that no run wrote starts from it only where the repository's newest is no longer kept, or there is none.
    pub(crate) fn written(self, cache: impl Cache) -> Stored {
        match self {
            Self::Every => cache.write(),
            Self::Packages(_) | Self::Named(_) => cache.write_part(),
        }
    }
}
