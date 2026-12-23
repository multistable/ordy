// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's name under a root, its module name and its package (1.8 to 1.11 and 2.23 of `docs/spec/graph.md`).

use super::codebase::TOP;
use super::order::NOTHING;
use super::walk::Lookups;

/// The keywords of Python, which no import statement can write as a part
/// of a dotted name.
pub(super) const KEYWORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

/// Returns whether an import statement can write `part` (1.9): it is an
/// identifier of Python, by the one rule of `facts::identifier`, which
/// takes the part as it is written, and it is no keyword.
pub(super) fn writable(part: &str) -> bool {
    facts::identifier(part) && !KEYWORDS.contains(&part)
}

/// Returns whether a root could give the file at `path`, a path from the
/// top, a name (1.8, 1.9): its own folder, or, for an `__init__.py`, the
/// folder above it, where an import statement can write the file's own
/// name, or its folder's.
#[must_use]
pub fn nameable(path: &str) -> bool {
    let mut parts = path.rsplit('/');
    let own = parts.next().unwrap_or_default();
    let named = if own == "__init__.py" {
        parts.next().map(|folder| format!("{folder}/{own}"))
    } else {
        Some(own.to_owned())
    };
    named.is_some_and(|named| Named::at(&named).is_some())
}

/// Returns the path of `file` from `root`; none where the root does not
/// hold it: a root holds the files under its folder, and no file of a
/// folder whose name its own name only opens.
fn under<'file>(root: &str, file: &'file str) -> Option<&'file str> {
    if root == TOP {
        Some(file)
    } else {
        file.strip_prefix(root)?.strip_prefix('/')
    }
}

/// A file's name under a root, in its parts, and whether the file is an
/// `__init__.py` (1.8): its module name, where the lookup gives the file
/// for it (1.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Named<'file> {
    /// The parts of the name.
    parts: Vec<&'file str>,
    /// Whether the file is an `__init__.py`, which names its folder.
    init: bool,
}

impl<'file> Named<'file> {
    /// Returns the name of the file at `path` from a root (1.8); none
    /// where it has no name under that root (1.9).
    fn at(path: &'file str) -> Option<Self> {
        let stem = path.strip_suffix(".py")?;
        let mut parts: Vec<&str> = stem.split('/').collect();
        let init = parts.last() == Some(&"__init__");
        if init {
            parts.pop();
        }
        let named = !parts.is_empty() && parts.iter().all(|part| writable(part));
        named.then_some(Self { parts, init })
    }

    /// Returns each name that a root of `roots` gives the file at `path`
    /// (1.8, 1.9), the name under the deepest root first.
    pub(super) fn under(path: &'file str, roots: &[String]) -> Vec<Self> {
        let mut paths: Vec<&str> = roots.iter().filter_map(|root| under(root, path)).collect();
        paths.sort_by_key(|from_root| from_root.len());
        paths.into_iter().filter_map(Self::at).collect()
    }

    /// Returns the module name of the file at `path`, the file `file` of
    /// the codebase of `lookups`: its name under the deepest root by which
    /// the lookup gives that file on an order that has its own project
    /// first, or on the order given (1.10, 2.36); none where no such
    /// order gives the file by a root's name (1.11).
    pub(super) fn of(path: &'file str, file: usize, lookups: &mut Lookups<'_, '_>) -> Option<Self> {
        let index = lookups.index();
        let first = index.stands_first(file);
        let mut names = Self::under(path, index.roots()).into_iter();
        names.find(|named| {
            let state = lookups.look_up(first, NOTHING, &named.module());
            let ways = lookups.ways(state);
            ways.iter().any(|way| way.gives() == Some(file))
        })
    }

    /// Returns the name, its parts joined by dots.
    pub(super) fn module(&self) -> String {
        self.parts.join(".")
    }

    /// Returns the parts of the file's package, which a relative name is
    /// read from (2.23): its module name where it is an `__init__.py`,
    /// and that name less its last part otherwise; none where that leaves
    /// no part.
    pub(super) fn package(&self) -> Option<&[&'file str]> {
        let kept = self.parts.len().saturating_sub(usize::from(!self.init));
        self.parts.get(..kept).filter(|parts| !parts.is_empty())
    }
}
