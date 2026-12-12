// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rule that takes a change's candidates, from the paths of its two sides and what the first keeps of its names; `mod.rs` says what it takes and why.

use std::collections::BTreeSet;
use std::ops::Bound;

use super::Asks;
use crate::kind::test_module;
use crate::link::codebase::TOP;
use crate::link::pytest::Folders;

/// The paths of the files of a codebase on two sides of a change: before
/// it and after it, and those that both hold with other bytes.
#[derive(Clone, Copy, Debug)]
pub struct PathChange<'change> {
    /// The paths before the change.
    pub base: &'change BTreeSet<&'change str>,
    /// The paths after it.
    pub head: &'change BTreeSet<&'change str>,
    /// The paths that both sides hold with other bytes.
    pub edited: &'change BTreeSet<&'change str>,
}

/// What the first side of a change keeps of its names, read with its
/// paths and never with its files' bytes: its roots, its basedirs and the
/// names that each file's lookups asked.
#[derive(Clone, Copy, Debug)]
pub struct NameLayer<'kept> {
    /// The folders of its roots, from the top, [`TOP`] for the top itself.
    pub roots: &'kept [&'kept str],
    /// Its basedirs (2.77), as [`basedirs`] gives them.
    pub basedirs: &'kept BTreeSet<&'kept str>,
    /// The names that each of its files asked.
    pub asks: &'kept Asks<'kept>,
}

/// The file name of a conftest.
const CONFTEST: &str = "conftest.py";

/// The file name of a package's file.
const INIT: &str = "__init__.py";

/// Returns whether the file at `path` is a Python file, whose path gives a
/// name (2.19).
fn python(path: &str) -> bool {
    path.strip_suffix(".py").is_some()
}

/// Returns the folder that holds `path`, empty for the top.
fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Returns the part of `path` beneath `folder`, a root or a basedir: the
/// whole path for the top.
fn beneath<'path>(path: &'path str, folder: &str) -> Option<&'path str> {
    if folder.is_empty() || folder == TOP {
        return Some(path);
    }
    path.strip_prefix(folder)?.strip_prefix('/')
}

/// Returns the dotted name that the Python file at `path` has beneath
/// `folder`, its package's for an `__init__.py`; none where it stands
/// beneath no such folder or is the top's own `__init__.py`.
fn named(path: &str, folder: &str) -> Option<String> {
    let part = beneath(path, folder)?;
    let part = part.strip_suffix(".py")?;
    let part = part.strip_suffix("/__init__").unwrap_or(part);
    (part != "__init__" && !part.is_empty()).then(|| part.replace('/', "."))
}

/// Returns the dotted name of the folder `held` beneath `folder`.
fn folder_named(held: &str, folder: &str) -> Option<String> {
    let part = beneath(held, folder)?;
    (!part.is_empty()).then(|| part.replace('/', "."))
}

/// Returns whether one of `paths` stands beneath the folder `folder`.
fn holds(paths: &BTreeSet<&str>, folder: &str) -> bool {
    if folder.is_empty() {
        return !paths.is_empty();
    }
    let start = format!("{folder}/");
    paths
        .range::<str, _>((Bound::Included(start.as_str()), Bound::Unbounded))
        .next()
        .is_some_and(|path| path.starts_with(&start))
}

/// Returns the paths of `paths` beneath the folder `folder`, every path
/// for the top.
fn under<'paths>(paths: &BTreeSet<&'paths str>, folder: &str) -> Vec<&'paths str> {
    if folder.is_empty() || folder == TOP {
        return paths.iter().copied().collect();
    }
    let start = format!("{folder}/");
    let mut held = Vec::new();
    for path in paths.range::<str, _>((Bound::Included(start.as_str()), Bound::Unbounded)) {
        if !path.starts_with(&start) {
            break;
        }
        held.push(*path);
    }
    held
}

/// Returns the basedirs of the codebase whose files stand at `paths`
/// (2.77): the folders that pytest puts on Python's path for its test
/// modules, its conftests and the packages above them.
#[must_use]
pub fn basedirs<'paths>(paths: &BTreeSet<&'paths str>) -> BTreeSet<&'paths str> {
    Folders::of(paths).basedirs(paths)
}

/// Returns whether the presence of the file at `path` moves the basedirs
/// (2.77): a conftest, a test module or a package's file.
fn loads_by_path(path: &str) -> bool {
    path.ends_with(CONFTEST) || path.ends_with(INIT) || test_module(path)
}

/// Returns the names that the paths `moving`, those that `change` adds or
/// removes, give or hide beneath each of `folders`, with those of each
/// folder that comes to hold its first file or loses its last (2.19 and
/// 2.20 of `docs/spec/graph.md`).
fn moved_names(
    change: &PathChange<'_>,
    moving: &[&str],
    folders: &BTreeSet<&str>,
) -> BTreeSet<String> {
    let mut moved: BTreeSet<String> = BTreeSet::new();
    for path in moving {
        if python(path) {
            moved.extend(folders.iter().filter_map(|folder| named(path, folder)));
        }
        let mut folder = parent(path);
        while !folder.is_empty() {
            if holds(change.base, folder) != holds(change.head, folder) {
                let names = folders.iter().filter_map(|root| folder_named(folder, root));
                moved.extend(names);
            }
            folder = parent(folder);
        }
    }
    moved
}

/// Returns the paths of the files whose rows `change` may move, those
/// that it adds or edits among them, every one a path of its second side:
/// names taken beneath each root at `roots` and each basedir of either
/// side, as `kept` holds them with the names that each file asked there.
/// The basedirs of the second side are read from its paths only where the
/// change adds or removes a conftest, a test module or a package's file,
/// and are otherwise the first side's: its time is then the paths that it
/// adds, removes and edits and the names and files that they move, and
/// never the codebase's.
#[must_use]
pub(crate) fn candidates(change: &PathChange<'_>, kept: &NameLayer<'_>) -> BTreeSet<String> {
    let (base, head, asks) = (change.base, change.head, kept.asks);
    let added: Vec<&str> = head.difference(base).copied().collect();
    let removed: Vec<&str> = base.difference(head).copied().collect();
    let moving: Vec<&str> = added.iter().chain(&removed).copied().collect();
    let before: BTreeSet<&str> = kept.basedirs.iter().copied().collect();
    let after = if moving.iter().any(|path| loads_by_path(path)) {
        basedirs(head)
    } else {
        before.clone()
    };
    let mut folders: BTreeSet<&str> = kept.roots.iter().copied().collect();
    folders.extend(before.iter().chain(&after));
    let mut taken: BTreeSet<&str> = added.iter().copied().collect();
    taken.extend(
        change
            .edited
            .iter()
            .copied()
            .filter(|path| head.contains(path)),
    );
    let mut moved = moved_names(change, &moving, &folders);
    for basedir in before.symmetric_difference(&after) {
        taken.extend(under(head, basedir));
        for path in under(base, basedir).into_iter().chain(under(head, basedir)) {
            moved.extend(folders.iter().filter_map(|folder| named(path, folder)));
        }
    }
    // An `__init__.py` added, removed or edited may make its package extend its path, or no longer: every name under it moved.
    let inits = moving
        .iter()
        .chain(change.edited)
        .filter(|path| path.ends_with(INIT));
    for init in inits {
        moved.extend(folders.iter().filter_map(|folder| named(init, folder)));
    }
    for name in &moved {
        taken.extend(asks.at_or_under(name));
        let spelled = name.replace('.', "/");
        for folder in &folders {
            let at = if folder.is_empty() || *folder == TOP {
                spelled.clone()
            } else {
                format!("{folder}/{spelled}")
            };
            taken.extend(under(head, &at));
            taken.extend(head.get(format!("{at}.py").as_str()).copied());
        }
    }
    for path in moving.iter().filter(|path| python(path)) {
        for name in folders.iter().filter_map(|folder| named(path, folder)) {
            let mut prefix = name.as_str();
            loop {
                taken.extend(asks.open_at(prefix));
                let Some((shorter, _)) = prefix.rsplit_once('.') else {
                    break;
                };
                prefix = shorter;
            }
        }
    }
    // A child pytest's paths, asked from the top after a `/`: a file added or removed at one, or beneath one, moves the file that runs it (2.88).
    for path in &moving {
        let mut at = *path;
        loop {
            taken.extend(asks.open_at(&format!("/{at}")));
            let Some((folder, _)) = at.rsplit_once('/') else {
                break;
            };
            at = folder;
        }
    }
    let loaders = moving
        .iter()
        .filter(|path| path.ends_with(CONFTEST) || path.ends_with(INIT));
    for path in loaders {
        taken.extend(under(head, parent(path)));
    }
    taken
        .into_iter()
        .filter(|path| head.contains(path))
        .map(str::to_owned)
        .collect()
}
