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

/// What a change of paths moves of the names: the paths that it adds or
/// removes, the basedirs before and after it, the folders that names are
/// read beneath, its roots and both sides' basedirs, and the names that
/// moved beneath them.
struct Moving<'a> {
    /// The paths that the change adds or removes.
    paths: Vec<&'a str>,
    /// The basedirs of the first side.
    before: BTreeSet<&'a str>,
    /// The basedirs of the second side.
    after: BTreeSet<&'a str>,
    /// The roots and the basedirs of either side.
    folders: BTreeSet<&'a str>,
    /// The names that a path added or removed gives or hides beneath one
    /// of `folders`, and those of each folder that comes to hold its first
    /// file or loses its last.
    moved: BTreeSet<String>,
    /// Each name beneath a basedir that one side alone has, which a lookup
    /// through a basedir reads and the table of names does not.
    beneath: BTreeSet<String>,
}

impl<'a> Moving<'a> {
    /// Returns what `change` moves of the names, beneath the roots and
    /// basedirs that `kept` holds and those of its second side, read from
    /// its paths only where it adds or removes a conftest, a test module or
    /// a package's file.
    fn of(change: &PathChange<'a>, kept: &NameLayer<'a>) -> Self {
        let (base, head) = (change.base, change.head);
        let moving: Vec<&str> = head.symmetric_difference(base).copied().collect();
        let before: BTreeSet<&str> = kept.basedirs.iter().copied().collect();
        let after = if moving.iter().any(|path| loads_by_path(path)) {
            basedirs(head)
        } else {
            before.clone()
        };
        let mut folders: BTreeSet<&str> = kept.roots.iter().copied().collect();
        folders.extend(before.iter().chain(&after));
        let moved = moved_names(change, &moving, &folders);
        let mut beneath = BTreeSet::new();
        for basedir in before.symmetric_difference(&after) {
            for path in under(base, basedir).into_iter().chain(under(head, basedir)) {
                beneath.extend(folders.iter().filter_map(|folder| named(path, folder)));
            }
        }
        Self {
            paths: moving,
            before,
            after,
            folders,
            moved,
            beneath,
        }
    }
}

/// Returns the dotted names whose entries in the table of names `change`
/// may move, as `kept` holds the first side's names, under the projects
/// whose folders are `projects`: each name that a path added or removed
/// gives or hides beneath a root, each of a folder that comes to hold its
/// first file or loses its last, and the package's name of each
/// `__init__.py` that the change adds, removes or edits, which may extend
/// its path (2.37 of `docs/spec/graph.md`). An entry of a name that is
/// none of these, none above one and none beneath one is the same on both
/// sides, which `tests/it/link/head.rs` holds on drawn changes. None where
/// the change adds a project's first file standing first, or removes its
/// last: the files for which a project stands first ask the table's names
/// on orders of their own, so that every name may move (2.56), and the
/// table is read whole.
#[must_use]
pub fn names_moved(
    change: &PathChange<'_>,
    kept: &NameLayer<'_>,
    projects: &[&str],
) -> Option<BTreeSet<String>> {
    let Moving {
        paths: moving,
        folders,
        mut moved,
        ..
    } = Moving::of(change, kept);
    let asking_moves = |path: &&str| {
        let other = if change.head.contains(path) {
            change.base
        } else {
            change.head
        };
        standing_first(path, projects).is_some_and(|project| {
            let held = under(other, project).into_iter();
            !held
                .filter(|held| held != path)
                .any(|held| standing_first(held, projects) == Some(project))
        })
    };
    if moving.iter().any(asking_moves) {
        return None;
    }
    moved.extend(packages_of_inits(change, &moving, &folders));
    Some(moved)
}

/// Returns the files that asked a name of a file that a moved name gives
/// at `at`, beneath one of `folders`, on either side of `change`: the
/// file's other names, under the other roots and basedirs, give it as
/// well, and whether an edge into it is certain, and which of its lines is
/// kept, reads whether several files bear the moved name (2.3, 2.32 and
/// 2.59 of `docs/spec/graph.md`).
fn bearing<'k>(
    change: &PathChange<'_>,
    (at, folders): (&str, &BTreeSet<&str>),
    asks: &Asks<'k>,
) -> Vec<&'k str> {
    let files = [format!("{at}.py"), format!("{at}/{INIT}")];
    let given = files
        .iter()
        .filter(|file| change.base.contains(file.as_str()) || change.head.contains(file.as_str()));
    given
        .flat_map(|file| folders.iter().filter_map(move |folder| named(file, folder)))
        .flat_map(|name| asks.at_or_under(&name).collect::<Vec<_>>())
        .collect()
}

/// Returns the folder of the project that stands first for the file at
/// `path`, the deepest of `projects` that it stands under (2.56); none
/// where no project is read.
fn standing_first<'p>(path: &str, projects: &[&'p str]) -> Option<&'p str> {
    let holds = |project: &&&str| {
        **project == TOP
            || path
                .strip_prefix(**project)
                .is_some_and(|rest| rest.starts_with('/'))
    };
    projects
        .iter()
        .filter(holds)
        .max_by_key(|project| if **project == TOP { 0 } else { project.len() })
        .copied()
}

/// Returns the package's name, beneath each of `folders`, of each
/// `__init__.py` that `change` adds, removes or edits, those that it adds
/// or removes at `moving`: what each makes, and whether it extends its
/// path (2.37 of `docs/spec/graph.md`), may move every name beneath it.
fn packages_of_inits(
    change: &PathChange<'_>,
    moving: &[&str],
    folders: &BTreeSet<&str>,
) -> BTreeSet<String> {
    let inits = moving
        .iter()
        .chain(change.edited)
        .filter(|path| path.ends_with(INIT));
    inits
        .flat_map(|init| folders.iter().filter_map(|folder| named(init, folder)))
        .collect()
}

/// Returns the paths of the files whose rows `change` may move, those
/// that it adds or edits among them, every one a path of its second side,
/// in two: those taken for a reason other than an open start, and those
/// taken as the files that asked an open start, or the start of a call
/// listing modules, of a name above a path that it adds or removes, which
/// may be taken for another reason too:
/// names taken beneath each root at `roots` and each basedir of either
/// side, as `kept` holds them with the names that each file asked there.
/// The basedirs of the second side are read from its paths only where the
/// change adds or removes a conftest, a test module or a package's file,
/// and are otherwise the first side's: its time is then the paths that it
/// adds, removes and edits and the names and files that they move, and
/// never the codebase's.
#[must_use]
pub(crate) fn candidates(
    change: &PathChange<'_>,
    kept: &NameLayer<'_>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let (head, asks) = (change.head, kept.asks);
    let Moving {
        paths: moving,
        before,
        after,
        folders,
        mut moved,
        beneath,
    } = Moving::of(change, kept);
    moved.extend(packages_of_inits(change, &moving, &folders));
    moved.extend(beneath);
    let mut taken: BTreeSet<&str> = head.difference(change.base).copied().collect();
    taken.extend(
        change
            .edited
            .iter()
            .copied()
            .filter(|path| head.contains(path)),
    );
    for basedir in before.symmetric_difference(&after) {
        taken.extend(under(head, basedir));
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
            taken.extend(bearing(change, (&at, &folders), asks));
        }
    }
    let mut opened: BTreeSet<&str> = BTreeSet::new();
    for path in moving.iter().filter(|path| python(path)) {
        for name in folders.iter().filter_map(|folder| named(path, folder)) {
            let mut prefix = name.as_str();
            loop {
                opened.extend(asks.open_at(prefix));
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
    let on_the_head = |paths: BTreeSet<&str>| -> BTreeSet<String> {
        let standing = paths.into_iter().filter(|path| head.contains(path));
        standing.map(str::to_owned).collect()
    };
    (on_the_head(taken), on_the_head(opened))
}
