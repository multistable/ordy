// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one reading of a name of a fingerprint as the module that it names, under a codebase's roots, as 4.4 to 4.6 of `docs/spec/record.md` state it.

/// The keywords of Python, which no import statement can write as a part of a dotted name.
pub(super) const KEYWORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

/// What a name of an external package opens with (2.26 of `docs/spec/graph.md`).
const EXTERNAL: &str = "ext:";

/// The root that is the codebase's top.
pub const TOP: &str = ".";

/// Why a path with an empty part is not read.
const EMPTY: &str = "a path with an empty part names no file of the codebase from its top";
/// Why a path with a part `.` or `..` is not read.
const RELATIVE: &str = "a path with a part `.` or `..` is not read from the codebase's top";
/// Why a name with a part that is no identifier, or is a keyword, is not read.
const UNWRITABLE: &str = "a part that no import statement can write, being no identifier of Python or being one of its keywords, is no part of a module's name";
/// Why a dotted name with an empty part is not read.
const HOLLOW: &str = "a dotted name with an empty part names no module";
/// Why a path that stands under no root is not read.
const OUTSIDE: &str = "no root of the codebase holds the path";
/// Why an `__init__.py` that stands in each root that holds it is not read.
const IN_ITS_ROOT: &str =
    "an `__init__.py` that stands in a root itself has no name under that root";

/// A codebase's roots, the folders in which Python looks a module up (1.7 of `docs/spec/graph.md`): each the path of a folder from the top, or [`TOP`] for the top itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roots(Vec<String>);

impl Roots {
    /// Returns the roots of a codebase whose one root is its top.
    #[must_use]
    pub fn top() -> Self {
        Self(vec![TOP.to_owned()])
    }

    /// Returns the roots `folders`, each the path of a folder from the top or [`TOP`], or the top alone where none is given.
    ///
    /// # Errors
    ///
    /// A sentence that names the first folder that is no such path, one
    /// with a part that is empty, `.` or `..`, or that is given a second
    /// time.
    pub fn given(folders: &[String]) -> Result<Self, String> {
        let mut roots: Vec<String> = Vec::new();
        for folder in folders {
            let parts = folder.split('/');
            if folder != TOP
                && parts
                    .into_iter()
                    .any(|part| matches!(part, "" | "." | ".."))
            {
                return Err(format!(
                    "The root `{folder}` is not the path of a folder from the codebase's top, nor `.` for the top itself."
                ));
            }
            if roots.contains(folder) {
                return Err(format!("The root `{folder}` is given twice."));
            }
            roots.push(folder.clone());
        }
        Ok(if roots.is_empty() {
            Self::top()
        } else {
            Self(roots)
        })
    }
}

/// Returns `name` without its ending `.py` or `.pyi`, and whether it had one: a name with the ending is a file's path.
fn stem(name: &str) -> (&str, bool) {
    name.strip_suffix(".py")
        .or_else(|| name.strip_suffix(".pyi"))
        .map_or((name, false), |stem| (stem, true))
}

/// Returns whether `name` is a file's path, one that ends `.py` or `.pyi`, and not a unit's name or a module's dotted name.
#[must_use]
pub fn is_file(name: &str) -> bool {
    stem(name).1
}

/// Returns whether an import statement can write `part`: an identifier of Python that is no keyword (1.9 of `docs/spec/graph.md`). Its first character is `_` or one of Unicode's `XID_Start`, and each other is one of `XID_Continue`; the part is read as it is written, and not in the normal form that Python brings an identifier to.
pub(super) fn writable(part: &str) -> bool {
    let mut characters = part.chars();
    characters
        .next()
        .is_some_and(|first| first == '_' || unicode_ident::is_xid_start(first))
        && characters.all(unicode_ident::is_xid_continue)
        && !KEYWORDS.contains(&part)
}

/// Returns the path of `path` from `root`, or none where the root does not hold it: a root holds what stands under its folder, and nothing of a folder whose name its own name only opens.
fn under<'p>(root: &str, path: &'p str) -> Option<&'p str> {
    if root == TOP {
        Some(path)
    } else {
        path.strip_prefix(root)?.strip_prefix('/')
    }
}

/// Returns the module that `name`, a name of a fingerprint or of a hop, names under `roots`, or why it names none.
///
/// A file's path, one that ends `.py` or `.pyi`, is read as the file's
/// name under the deepest root that holds it and gives it a name (1.8 to
/// 1.10 of `docs/spec/graph.md`): its path from that root, its ending
/// dropped, its parts joined by dots, an `__init__.py` naming its folder.
/// A stub is read as its source would be. A unit's name that holds a `/`
/// is read as a folder's path, in the same way. A name with no `/` and no
/// ending is a dotted name, and is read as itself, whatever the roots. An
/// external package's name, `ext:` and a dotted name, is read as that
/// name's first part, as import-linter names an external package (8.10).
/// Whether the lookup gives the file by that name is not read: the
/// comparer holds paths, and no codebase.
///
/// # Errors
///
/// Why the name names no module, as 4.6 of `docs/spec/record.md` states: a
/// path with an empty part or a part `.` or `..`; a part that no import
/// statement can write, under every root that holds the path; a path that
/// no root holds; an `__init__.py` that stands in each root that holds it;
/// and a dotted name with an empty part.
pub fn module(name: &str, roots: &Roots) -> Result<String, &'static str> {
    if let Some(package) = name.strip_prefix(EXTERNAL) {
        return match package.split('.').next() {
            Some("") | None => Err(HOLLOW),
            Some(first) if writable(first) => Ok(first.to_owned()),
            Some(_) => Err(UNWRITABLE),
        };
    }
    let (stem, file) = stem(name);
    if !file && !name.contains('/') {
        return match stem.split('.').find(|part| !writable(part)) {
            None => Ok(name.to_owned()),
            Some("") => Err(HOLLOW),
            Some(_) => Err(UNWRITABLE),
        };
    }
    let misshapen = stem.split('/').find_map(|part| match part {
        "" => Some(EMPTY),
        "." | ".." => Some(RELATIVE),
        _ => None,
    });
    if let Some(why) = misshapen {
        return Err(why);
    }
    // The parts of the name under each root that holds the path: a file's last part `__init__` names its folder.
    let mut held: Vec<Vec<&str>> = roots
        .0
        .iter()
        .filter_map(|root| under(root, stem))
        .map(|path| {
            let mut parts: Vec<&str> = path.split('/').collect();
            if file && parts.last() == Some(&"__init__") {
                parts.pop();
            }
            parts
        })
        .collect();
    held.sort_by_key(Vec::len);
    let named = |parts: &&Vec<&str>| !parts.is_empty() && parts.iter().all(|part| writable(part));
    match (held.iter().find(named), held.last()) {
        (Some(parts), _) => Ok(parts.join(".")),
        (None, None) => Err(OUTSIDE),
        (None, Some(outermost)) if outermost.iter().all(|part| writable(part)) => Err(IN_ITS_ROOT),
        (None, Some(_)) => Err(UNWRITABLE),
    }
}
