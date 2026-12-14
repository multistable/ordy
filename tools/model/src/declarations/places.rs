// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folders and modules of a head that may be units, what a match names of them, each unit's name, and what of a match names nothing (13.1 to 13.3, 13.5, 13.7 and 13.9 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use crate::selector::{self, Selector, is_named};

use super::resolve::{Found, Says, Unit};
use super::units::Units;

/// Returns each folder and module of a head whose files are at `paths`,
/// with the files that it holds: those under the folder, and the module's
/// `.py` and `.pyi`; a package's `__init__.py` is its folder's (13.2).
pub(super) fn places(paths: &[String]) -> BTreeMap<String, Vec<String>> {
    let mut places: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in paths {
        let parts: Vec<&str> = path.split('/').collect();
        for end in 1..parts.len() {
            let folder = parts.get(..end).unwrap_or_default().join("/");
            places.entry(folder).or_default().push(path.clone());
        }
        let module = path
            .strip_suffix(".py")
            .or_else(|| path.strip_suffix(".pyi"));
        if let Some(module) = module.filter(|module| module.rsplit('/').next() != Some("__init__"))
        {
            places
                .entry(module.to_owned())
                .or_default()
                .push(path.clone());
        }
    }
    for files in places.values_mut() {
        files.sort();
        files.dedup();
    }
    places
}

/// Returns the parts of `path` that the parts of `glob` with a `*` stand
/// for, in order; every part where a part of the glob is `**`.
fn captures(glob: &str, path: &str) -> Vec<String> {
    if glob.split('/').any(|part| part == "**") {
        return path.split('/').map(str::to_owned).collect();
    }
    glob.split('/')
        .zip(path.split('/'))
        .filter(|(part, _)| part.contains('*'))
        .map(|(_, part)| part.to_owned())
        .collect()
}

/// Returns the name of the unit at `path`, whose match's `*` stood for
/// `captures` (13.2).
fn name(pattern: Option<&str>, captures: &[String], path: &str) -> String {
    match pattern {
        Some(pattern) => {
            let mut taken = captures.iter();
            let mut pieces = pattern.split('*');
            let mut name = pieces.next().unwrap_or_default().to_owned();
            for piece in pieces {
                name.push_str(taken.next().map_or("*", String::as_str));
                name.push_str(piece);
            }
            name
        }
        None if captures.is_empty() => path.rsplit('/').next().unwrap_or(path).to_owned(),
        None => captures.join("/"),
    }
}

/// Returns whether `set` may name a file of the head: a path or a glob
/// that stands for a file's path, or a folder's or a module's, and any
/// other set.
pub(super) fn names_any(
    set: &Selector,
    places: &BTreeMap<String, Vec<String>>,
    paths: &[String],
) -> bool {
    let Selector::Paths(globs) = set else {
        return true;
    };
    let [glob] = globs.as_slice() else {
        return true;
    };
    paths
        .iter()
        .chain(places.keys())
        .any(|path| is_named(glob, path))
}

/// The head that units are made on: its folders and modules, and its
/// files' paths.
pub(super) struct Head<'h> {
    /// Each folder and module, with its files.
    pub(super) places: BTreeMap<String, Vec<String>>,
    /// The files' paths.
    pub(super) paths: &'h [String],
}

/// Returns the units that `units`, the declaration at `at`, makes on
/// `head`: for each path that its match names, in the order of their
/// paths, the unit of each layer that it holds and then the unit itself,
/// the last with `at`; and finds what of the declaration names nothing
/// (13.1 to 13.3, 13.5, 13.7, 13.9).
pub(super) fn matched(
    units: &Units,
    at: usize,
    head: &Head<'_>,
    found: &mut BTreeSet<Found>,
) -> Vec<(Unit, Option<usize>)> {
    let nothing = |code: &str, pattern: String| Found {
        line: units.line,
        code: code.to_owned(),
        says: Says::MatchesNothing(pattern),
    };
    let mut paths: BTreeMap<&String, Vec<String>> = BTreeMap::new();
    for glob in &units.matched {
        let named: Vec<&String> = head
            .places
            .keys()
            .filter(|path| {
                if glob.contains('*') {
                    is_named(glob, path)
                } else {
                    path == &glob
                }
            })
            .collect();
        if named.is_empty() {
            found.insert(nothing(units.name.as_deref().unwrap_or(glob), glob.clone()));
        }
        for path in named {
            paths.entry(path).or_insert_with(|| captures(glob, path));
        }
    }
    let layers: Vec<&String> = units
        .layers
        .iter()
        .flat_map(|level| &level.members)
        .collect();
    let mut made = Vec::new();
    let mut names = BTreeSet::new();
    let mut present = BTreeSet::new();
    for (path, captured) in &paths {
        let name = name(units.name.as_deref(), captured, path);
        for layer in &layers {
            let inner = format!("{path}/{layer}");
            if let Some(files) = head.places.get(&inner) {
                present.insert(*layer);
                let unit = Unit {
                    name: format!("{name}/{layer}"),
                    path: inner,
                    files: files.clone(),
                };
                made.push((unit, None));
            }
        }
        names.insert(name.clone());
        let files = head.places.get(*path).cloned().unwrap_or_default();
        let path = (*path).clone();
        made.push((Unit { name, path, files }, Some(at)));
    }
    let code = units.matched.join(", ");
    if !paths.is_empty() {
        let to = units.publishes_to.iter();
        let to = to.flat_map(|(path, to)| std::iter::once(path).chain(to));
        for text in units.reads.iter().chain(&units.publishes).chain(to) {
            let any = paths.keys().any(|path| {
                selector::read(text, path)
                    .is_ok_and(|set| names_any(&set, &head.places, head.paths))
            });
            if !any {
                found.insert(nothing(&code, text.clone()));
            }
        }
        for layer in layers.iter().filter(|layer| !present.contains(*layer)) {
            found.insert(nothing(&code, (*layer).clone()));
        }
    }
    for member in units.levels.iter().flat_map(|level| &level.members) {
        if !names.contains(member) {
            found.insert(nothing(member, format!("unit:{member}")));
        }
    }
    made
}
