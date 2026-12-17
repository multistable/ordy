// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folders and modules of a head that may be units, what a match names of them, each unit's name, and what of a match names nothing (13.1 to 13.3, 13.5, 13.7 and 13.9 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use crate::selector::{self, Selector, is_named, path_names};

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

/// Returns whether `set`, a text of a `[[units]]` read from a unit's
/// folder, may name a file of the head whose files are at `paths` and whose
/// units are named `units`: where an atom at its own sign names one, a path
/// a file at it or under it, a unit one that is made, and any other atom
/// may (13.9).
pub(super) fn names_any(set: &Selector, paths: &[String], units: &BTreeSet<&str>) -> bool {
    let mut own = Vec::new();
    atoms(set, Side::Own, &mut own);
    own.is_empty()
        || own.into_iter().any(|atom| match atom {
            Selector::Paths(globs) => globs
                .iter()
                .any(|glob| paths.iter().any(|path| path_names(glob, path))),
            Selector::Unit(name) => units.iter().any(|unit| is_named(name, unit)),
            Selector::Kind(_)
            | Selector::External(_)
            | Selector::Missing(_)
            | Selector::Union(..)
            | Selector::Intersection(..)
            | Selector::Difference(..)
            | Selector::Reach(..)
            | Selector::Dependents(..)
            | Selector::Imports(..)
            | Selector::Importers(..)
            | Selector::Units(_)
            | Selector::Files(_)
            | Selector::Member
            | Selector::Siblings => true,
        })
}

/// The side of the place where a set stands, against the selector's own.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    /// The selector's own sign.
    Own,
    /// The other sign, as the operand of an `except` after its first.
    Other,
}

impl Side {
    /// Returns the other side.
    const fn flipped(self) -> Self {
        match self {
            Self::Own => Self::Other,
            Self::Other => Self::Own,
        }
    }
}

/// Puts into `own` each atom of `set` at its own sign, `side` saying where
/// `set` stands, and each walk of the graph there.
fn atoms<'s>(set: &'s Selector, side: Side, own: &mut Vec<&'s Selector>) {
    let same = side == Side::Own;
    match set {
        Selector::Paths(globs) => {
            if same && !globs.is_empty() {
                own.push(set);
            }
        }
        Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => {
            if same {
                own.push(set);
            }
        }
        Selector::Union(one, other) | Selector::Intersection(one, other) => {
            atoms(one, side, own);
            atoms(other, side, own);
        }
        Selector::Difference(one, other) => {
            atoms(one, side, own);
            atoms(other, side.flipped(), own);
        }
        Selector::Reach(inner, _)
        | Selector::Dependents(inner, _)
        | Selector::Imports(inner, _)
        | Selector::Importers(inner, _) => {
            if same {
                own.push(set);
            }
            atoms(inner, side, own);
        }
        Selector::Units(inner) | Selector::Files(inner) => atoms(inner, side, own),
    }
}

/// Returns the match of `units` as a finding names the table where no rule
/// is its subject: each path of it from the top with `//`, joined by `, `.
pub(super) fn matched_code(units: &Units) -> String {
    let paths = units.matched.iter().map(|path| written_path(path));
    paths.collect::<Vec<_>>().join(", ")
}

/// Returns `child`, a folder or a module one part below a unit, as a
/// finding echoes it: from the top with `//`, a module with its file's
/// ending.
pub(super) fn echoed_child(child: &str, paths: &[String]) -> String {
    if paths.iter().any(|path| path_names(child, path)) {
        return written_path(child);
    }
    let ending = [".py", ".pyi"]
        .into_iter()
        .find(|ending| paths.contains(&format!("{child}{ending}")));
    written_path(&format!("{child}{}", ending.unwrap_or_default()))
}

/// Returns what of `units` names nothing on `head`, whose units are named
/// `every`, beside the paths of the units of its match, `homes`: a path of
/// `reads` or `publishes`, or of a `to`, in every unit, and a path of
/// `exhaustive.except` that names a child of no unit (13.9).
pub(super) fn unmatched(
    units: &Units,
    homes: &[&String],
    head: &Head<'_>,
    every: &BTreeSet<&str>,
) -> Vec<Found> {
    let mut found = Vec::new();
    if homes.is_empty() {
        return found;
    }
    let nothing = |text: &str| Found {
        line: units.line,
        code: matched_code(units),
        says: Says::MatchesNothing(echoed(text, &units.matched)),
    };
    let inherited = units.inherited.as_ref();
    let theirs = |count: fn(&super::units::Inherited) -> usize| inherited.map_or(0, count);
    let to = units
        .publishes_to
        .iter()
        .skip(theirs(|held| held.publishes_to));
    let to = to.flat_map(|(path, to)| std::iter::once(path).chain(to));
    let reads = units.reads.iter().skip(theirs(|held| held.reads));
    let publishes = units.publishes.iter().skip(theirs(|held| held.publishes));
    for text in reads.chain(publishes).chain(to) {
        let any = homes.iter().any(|home| {
            selector::read(text, home).is_ok_and(|set| names_any(&set, head.paths, every))
        });
        if !any {
            found.push(nothing(text));
        }
    }
    let mut children: BTreeSet<&str> = BTreeSet::new();
    for home in homes {
        let prefix = format!("{home}/");
        let below = head
            .places
            .keys()
            .filter_map(|path| path.strip_prefix(&prefix));
        children.extend(below.filter(|rest| !rest.contains('/')));
    }
    let excepted = inherited.is_some_and(|held| held.exhaustive);
    let except = units.exhaustive.iter().flatten().filter(|_| !excepted);
    for text in except {
        if !children.contains(text.trim_matches('/')) {
            found.push(nothing(text));
        }
    }
    found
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
    let nothing = |pattern: String| Found {
        line: units.line,
        code: matched_code(units),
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
            found.insert(nothing(written_path(glob)));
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
    let layered = units.inherited.as_ref().is_some_and(|held| held.layers);
    if !paths.is_empty() && !layered {
        for layer in layers.iter().filter(|layer| !present.contains(*layer)) {
            found.insert(nothing(echoed(layer, &units.matched)));
        }
    }
    for member in units.levels.iter().flat_map(|level| &level.members) {
        if !names.contains(member) {
            found.insert(nothing(written_unit(member)));
        }
    }
    made
}

/// Returns the path from the top `path` in its canonical form, as an answer
/// echoes it: `//` and the path.
pub(super) fn written_path(path: &str) -> String {
    selector::canonical(&Selector::Paths(vec![path.to_owned()]))
        .unwrap_or_else(|| format!("//{path}"))
}

/// Returns the unit named `name` in its canonical form: `unit:` and its name.
pub(super) fn written_unit(name: &str) -> String {
    selector::canonical(&Selector::Unit(name.to_owned())).unwrap_or_else(|| format!("unit:{name}"))
}

/// Returns `home`, a path or a glob of a match, with each part that holds a
/// `*` standing for one part of its own, and what writes a text read from
/// it back with those parts, in its canonical form from the top.
pub(super) fn standing(home: &str) -> (String, impl Fn(&str) -> String) {
    let stand = |at: usize| format!("\u{e000}{at}\u{e000}");
    let parts: Vec<String> = home.split('/').map(str::to_owned).collect();
    let held: Vec<String> = parts
        .iter()
        .enumerate()
        .map(|(at, part)| {
            if part.contains('*') {
                stand(at)
            } else {
                part.clone()
            }
        })
        .collect();
    let stood = move |written: &str| {
        let mut written = written.to_owned();
        for (at, part) in parts.iter().enumerate() {
            written = written.replace(&stand(at), part);
        }
        let again = selector::read(&written, "").ok();
        again
            .and_then(|set| selector::canonical(&set))
            .unwrap_or(written)
    };
    (held.join("/"), stood)
}

/// Returns `text`, a set read from the folder of each unit of a match whose
/// paths are `homes`, as a finding echoes it: in its canonical form from
/// the top, read from each path, each part with a `*` standing for one part
/// of its own; the forms that the paths give, each once, joined by `, `
/// (2.4 of `docs/spec/record.md`).
pub(super) fn echoed(text: &str, homes: &[String]) -> String {
    let mut echoes: Vec<String> = Vec::new();
    for home in homes {
        let (held, stood) = standing(home);
        let Some(written) = selector::read(text, &held)
            .ok()
            .and_then(|set| selector::canonical(&set))
        else {
            continue;
        };
        let written = stood(&written);
        if !echoes.contains(&written) {
            echoes.push(written);
        }
    }
    if echoes.is_empty() {
        text.to_owned()
    } else {
        echoes.join(", ")
    }
}
