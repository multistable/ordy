// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's name under a root, its module name, read from its path, the roots and what the lookup gives the file itself, and its package (1.8 to 1.11 and 2.23 of `docs/spec/graph.md`).

use super::codebase::{Codebase, TOP};
use super::lookup::Lookup;

/// The keywords of Python, which no import statement can write as a part
/// of a dotted name (1.9).
pub const KEYWORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

/// Returns the path of `file` from `root`, or `None` where the root does
/// not hold it: a root holds the files under its folder, and no file of a
/// folder whose name its own name only opens.
pub(super) fn under<'f>(root: &str, file: &'f str) -> Option<&'f str> {
    if root == TOP {
        Some(file)
    } else {
        file.strip_prefix(root)?.strip_prefix('/')
    }
}

/// Returns whether an import statement can write `part`: an identifier of
/// Python, whose first character is `_` or one of Unicode's `XID_Start`
/// and whose others are of its `XID_Continue`, that is no keyword (1.9).
/// The part is taken as it is written: Python folds an identifier to its
/// normal form NFKC, and this reading does not.
#[must_use]
pub fn writable(part: &str) -> bool {
    let mut characters = part.chars();
    characters
        .next()
        .is_some_and(|first| first == '_' || unicode_ident::is_xid_start(first))
        && characters.all(unicode_ident::is_xid_continue)
        && !KEYWORDS.contains(&part)
}

/// A file's name under a root, by its parts, with whether the file is an
/// `__init__.py` (1.8).
pub(super) type Named<'f> = (Vec<&'f str>, bool);

/// Returns the parts of the name of the file at `path` from a root, and
/// whether the file is an `__init__.py` (1.8); `None` where it has no name
/// under that root (1.9).
fn name_at(path: &str) -> Option<Named<'_>> {
    let stem = path.strip_suffix(".py")?;
    let mut parts: Vec<&str> = stem.split('/').collect();
    let init = parts.last() == Some(&"__init__");
    if init {
        parts.pop();
    }
    (!parts.is_empty() && parts.iter().all(|part| writable(part))).then_some((parts, init))
}

/// Returns each name that a root of `codebase` gives the file at `file`
/// (1.8, 1.9), the name under the deepest root first.
pub(super) fn names<'f>(file: &'f str, codebase: &Codebase) -> Vec<Named<'f>> {
    let roots = codebase.roots();
    let mut paths: Vec<&str> = roots.iter().filter_map(|root| under(root, file)).collect();
    paths.sort_by_key(|path| path.len());
    paths.into_iter().filter_map(name_at).collect()
}

/// Returns the module name of `file` in `codebase` (1.10): its name under
/// the deepest root by which the lookup gives that file on an order of
/// the roots that has the file's own project first, or on the order
/// given (2.36), a name under a root being the file's path from it, its
/// ending `.py` dropped, its parts joined by dots, an `__init__.py`
/// naming its folder (1.8); and `None` where no such order gives the
/// file by a root's name: where no root holds it, where its ending is
/// another, where a part is one that no import statement can write, for
/// an `__init__.py` that stands in its root (1.9), and where each name
/// gives other files alone, or none (1.11).
#[must_use]
pub fn module_name(file: &str, codebase: &Codebase) -> Option<String> {
    let lookup = Lookup::of(file, codebase);
    lookup.named().map(|(parts, _)| parts.join("."))
}

/// Returns the package of `file` in `codebase`, which a relative name is
/// read from (2.23): its module name where it is an `__init__.py`, and
/// that name less its last part otherwise; `None` where it has no module
/// name, or its module name is one part and it is no `__init__.py`.
#[must_use]
pub fn package(file: &str, codebase: &Codebase) -> Option<String> {
    let lookup = Lookup::of(file, codebase);
    let (parts, init) = lookup.named()?;
    let kept = parts.len() - usize::from(!init && !parts.is_empty());
    let package: Vec<&str> = parts.iter().take(kept).copied().collect();
    (!package.is_empty()).then(|| package.join("."))
}
