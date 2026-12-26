// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written: its files, each with its kind and its facts, and what is found of its roots; and why one is not linked, a path given twice.

use std::fmt;

use facts::Facts;

use crate::kind::Kind;
use crate::roots::Found;

/// The root that is the codebase's top: every file stands under it.
pub const TOP: &str = ".";

/// A file of a codebase as written: its path from the top, its kind, and
/// what the file says.
#[derive(Clone, Copy, Debug)]
pub struct Written<'given> {
    /// The file's path from the codebase's top, its parts joined by `/`.
    pub path: &'given str,
    /// The file's kind, as whoever lists the files read it from the path.
    pub kind: Kind,
    /// What the file says: its imports, and the names that it defines.
    pub facts: &'given Facts,
}

/// The lazy mode that a project declares for its runs: under what a hop
/// word is read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LazyMode {
    /// An import is lazy where its statement is written `lazy`, or names
    /// a module of its file's `__lazy_modules__`.
    #[default]
    Normal,
    /// Every import is lazy, save where Python keeps one eager.
    All,
}

/// A codebase as written: what a graph's content is read from.
///
/// The list of files is whole: a folder holds a file only where the list
/// gives one under it, so a file added later is another codebase.
#[derive(Clone, Debug)]
pub struct Codebase<'given> {
    /// The files, in any order. A path given twice, of one kind and with
    /// the same facts, is one file; given twice with two kinds or with
    /// facts that differ, it is refused, as [`Twice`](crate::Twice).
    pub files: Vec<Written<'given>>,
    /// What is found of its roots: those given, in the order given, or
    /// each project with how it is rooted. The codebase's roots in their
    /// order, and the orders of them that are allowed for each file, are
    /// read from it (1.7 and 2.36 of `docs/spec/graph.md`).
    pub found: &'given Found,
    /// The lazy mode that the project declares for its runs.
    pub lazy: LazyMode,
}

/// Why a codebase is not linked: one path is given twice, and its two
/// files are of two kinds or say two things, so that the graph would
/// depend on which of them came first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Twice {
    /// The path: the first such, in the order of the paths.
    pub path: String,
}

impl fmt::Display for Twice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = &self.path;
        write!(
            formatter,
            "The file `{path}` is given twice, of two kinds or with facts that differ. Give each file of the codebase once."
        )
    }
}

impl std::error::Error for Twice {}

/// Returns whether linking reads the same of `one` and `other`, two files'
/// facts: every part but their headers, which say what read the bytes,
/// which bytes and how far, and which linking never reads; so that a file
/// whose facts are read alike to the facts that it was linked from links
/// as it did.
#[must_use]
pub fn read_alike(one: &Facts, other: &Facts) -> bool {
    // Each part is named, so that a part added to the facts is read here, or said not to be.
    let Facts {
        header: _,
        enclosures,
        definitions,
        imports,
        lazy_modules,
        all,
        strings,
        chains,
        fixtures,
        requests,
        pytest_plugins,
        pragmas,
        folded,
        catching,
        installs,
        main_guards,
        calls,
        pragmas_within,
        named_guards,
    } = one;
    *enclosures == other.enclosures
        && *definitions == other.definitions
        && *imports == other.imports
        && *lazy_modules == other.lazy_modules
        && *all == other.all
        && *strings == other.strings
        && *chains == other.chains
        && *fixtures == other.fixtures
        && *requests == other.requests
        && *pytest_plugins == other.pytest_plugins
        && *pragmas == other.pragmas
        && *folded == other.folded
        && *catching == other.catching
        && *installs == other.installs
        && *main_guards == other.main_guards
        && *calls == other.calls
        && *pragmas_within == other.pragmas_within
        && *named_guards == other.named_guards
}

/// Returns whether `first` and `second`, two files given for one path,
/// are of one kind and say the same.
fn same(first: &Written<'_>, second: &Written<'_>) -> bool {
    first.kind == second.kind
        && (std::ptr::eq(first.facts, second.facts) || first.facts == second.facts)
}

/// Returns the first path, in the order of the paths, that `codebase`
/// gives twice with two kinds or with facts that differ, as refused;
/// `first` gives the place in the codebase's list of a path's first file.
///
/// # Errors
///
/// That path, as [`Twice`].
pub(super) fn twice(
    codebase: &Codebase<'_>,
    first: impl Fn(&str) -> Option<usize>,
) -> Result<(), Twice> {
    let first = |file: &Written<'_>| first(file.path).and_then(|at| codebase.files.get(at));
    let path = codebase
        .files
        .iter()
        .filter(|file| first(file).is_some_and(|first| !same(first, file)))
        .map(|file| file.path)
        .min();
    path.map_or(Ok(()), |path| {
        Err(Twice {
            path: path.to_owned(),
        })
    })
}
