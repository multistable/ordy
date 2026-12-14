// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folders and modules of a head that may be units, what a match names of them, and each unit's name (13.1 and 13.2 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::Selector;

use crate::resolve::{Found, Says, Unit};
use crate::units::Units;

/// Returns each path that may be a unit, a folder or a module, with the
/// places of the files that it holds: those under the folder, and the
/// module's own; a package's `__init__.py` is its folder's, and no module
/// of its own.
pub(crate) fn candidates(paths: &[&str]) -> BTreeMap<String, Vec<usize>> {
    let mut places: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (place, path) in paths.iter().enumerate() {
        let parts: Vec<&str> = path.split('/').collect();
        for end in 1..parts.len() {
            let folder = parts.get(..end).unwrap_or_default().join("/");
            places.entry(folder).or_default().push(place);
        }
        let module = path
            .strip_suffix(".py")
            .or_else(|| path.strip_suffix(".pyi"));
        if let Some(module) = module.filter(|module| module.rsplit('/').next() != Some("__init__"))
        {
            places.entry(module.to_owned()).or_default().push(place);
        }
    }
    for files in places.values_mut() {
        files.sort_unstable();
        files.dedup();
    }
    places
}

/// Returns the paths that the match of `units` makes units of, each with
/// the parts that its `*` stand for, in their order; and finds each path or
/// glob of it that matches nothing.
pub(crate) fn matched(
    units: &Units,
    places: &BTreeMap<String, Vec<usize>>,
    found: &mut Vec<Found>,
) -> Vec<(String, Vec<String>)> {
    let mut matched: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for glob in &units.matched {
        let mut any = false;
        if glob.contains('*') {
            // Only the paths under the glob's folders before its first
            // `*` can be named, and they stand together in the order of
            // the paths.
            let fixed = glob.split('*').next().unwrap_or_default();
            let prefix = fixed.rsplit_once('/').map_or("", |(folder, _)| folder);
            let under = places.range(prefix.to_owned()..);
            let under = under.take_while(|(path, _)| path.starts_with(prefix));
            for path in under
                .map(|(path, _)| path)
                .filter(|path| Selector::stands_for(glob, path))
            {
                matched
                    .entry(path.clone())
                    .or_insert_with(|| captures(glob, path));
                any = true;
            }
        } else if places.contains_key(glob) {
            matched.entry(glob.clone()).or_default();
            any = true;
        }
        if !any {
            found.push(Found {
                place: units.place.clone(),
                code: units.name.clone().unwrap_or_else(|| glob.clone()),
                says: Says::MatchesNothing(Selector::written_path(glob)),
            });
        }
    }
    matched.into_iter().collect()
}

/// Returns the parts of `path` that the parts of `glob` with a `*` stand
/// for, in their order; every part where the glob has a `**`.
pub(crate) fn captures(glob: &str, path: &str) -> Vec<String> {
    if glob.split('/').any(|part| part == "**") {
        return path.split('/').map(str::to_owned).collect();
    }
    glob.split('/')
        .zip(path.split('/'))
        .filter(|(part, _)| part.contains('*'))
        .map(|(_, part)| part.to_owned())
        .collect()
}

/// Returns the name of the unit at `path` whose match's `*` stood for
/// `captures`: `pattern` with each `*` replaced by the next of them, or,
/// with no pattern, the captures joined by `/`, or the path's last part
/// where the match has no `*` (13.2 of `docs/spec/rules.md`).
pub(crate) fn name(pattern: Option<&str>, captures: &[String], path: &str) -> String {
    match pattern {
        Some(pattern) => {
            let mut taken = captures.iter();
            let mut name = String::new();
            for (place, piece) in pattern.split('*').enumerate() {
                if place > 0 {
                    name.push_str(taken.next().map_or("*", String::as_str));
                }
                name.push_str(piece);
            }
            name
        }
        None if captures.is_empty() => path.rsplit('/').next().unwrap_or(path).to_owned(),
        None => captures.join("/"),
    }
}

/// Returns whether `selector` may name a file on a head whose files are at
/// `paths`, folders and modules at `places`: a path or a glob names one of
/// them, and any other set may.
pub(crate) fn names_any(
    selector: &Selector,
    places: &BTreeMap<String, Vec<usize>>,
    paths: &[&str],
) -> bool {
    selector.glob().is_none_or(|glob| {
        if !glob.contains('*') {
            return places.contains_key(glob) || paths.contains(&glob);
        }
        let named = |path: &&str| Selector::stands_for(glob, path);
        paths.iter().any(named) || places.keys().map(String::as_str).any(|path| named(&path))
    })
}

/// Returns the paths one part below `path` that may be units, in their
/// order: its folders and its modules but `__init__`.
pub(crate) fn children(path: &str, places: &BTreeMap<String, Vec<usize>>) -> Vec<String> {
    let prefix = format!("{path}/");
    places
        .keys()
        .filter_map(|held| {
            held.strip_prefix(&prefix)
                .filter(|rest| !rest.contains('/'))
                .map(|_| held.clone())
        })
        .collect()
}

/// What a match names on a head: its paths with their captures, the names
/// of its units, and the layers that one of them holds at least.
pub(crate) struct Unmatched<'m> {
    /// The paths that it matches, each with the parts that its `*` stand for.
    pub(crate) matched: &'m [(String, Vec<String>)],
    /// The names of its units.
    pub(crate) names: &'m BTreeSet<String>,
    /// The layers that a unit of it holds.
    pub(crate) held: &'m BTreeSet<&'m String>,
}

impl Unmatched<'_> {
    /// Returns what of `units` names nothing on a head whose files are at
    /// `paths`, folders and modules at `places`: a path of `reads` or
    /// `publishes`, or of a `to`, in every unit, a layer in every unit, and a level's
    /// name (13.9 of `docs/spec/rules.md`).
    pub(crate) fn found(
        &self,
        units: &Units,
        places: &BTreeMap<String, Vec<usize>>,
        paths: &[&str],
    ) -> Vec<Found> {
        let at = |code: String, pattern: String| Found {
            place: units.place.clone(),
            code,
            says: Says::MatchesNothing(pattern),
        };
        let code = units.matched.join(", ");
        let mut found = Vec::new();
        if !self.matched.is_empty() {
            let to = units.publishes_to.iter();
            let to = to.flat_map(|entry| std::iter::once(&entry.path).chain(&entry.to));
            for text in units.reads.iter().chain(&units.publishes).chain(to) {
                let any_file = self.matched.iter().any(|(path, _)| {
                    Selector::read(text, path).is_ok_and(|set| names_any(&set, places, paths))
                });
                if !any_file {
                    found.push(at(code.clone(), echoed(text, &units.matched)));
                }
            }
            for layer in units.layers.iter().flat_map(|level| &level.members) {
                if !self.held.contains(layer) {
                    found.push(at(code.clone(), echoed(layer, &units.matched)));
                }
            }
        }
        for member in units.levels.iter().flat_map(|level| &level.members) {
            if !self.names.contains(member) {
                found.push(at(member.clone(), Selector::written_unit(member)));
            }
        }
        found
    }
}

/// A part of a match's path that stands in for a part with a `*` while a
/// text is read from that path, so that `..` may climb above it.
const STANDS: char = '\u{e000}';

/// Returns `text`, a set read from the folder of each unit of a match whose
/// paths are `homes`, as a finding echoes it: in its canonical form from
/// the top, read from each path, each part with a `*` standing for one part
/// of its own; the forms that the paths give, each once, joined by `, `
/// (2.4 of `docs/spec/record.md`). So `api` of `shop/*` is `//shop/*/api`,
/// and `../kernel` is `//shop/kernel`.
pub(crate) fn echoed(text: &str, homes: &[String]) -> String {
    let mut echoes: Vec<String> = Vec::new();
    for home in homes {
        let parts: Vec<&str> = home.split('/').collect();
        let stand = |at: usize| format!("{STANDS}{at}{STANDS}");
        let held: Vec<String> = parts
            .iter()
            .enumerate()
            .map(|(at, part)| {
                if part.contains('*') {
                    stand(at)
                } else {
                    (*part).to_owned()
                }
            })
            .collect();
        let Ok(set) = Selector::read(text, &held.join("/")) else {
            continue;
        };
        let mut written = set.to_string();
        for (at, part) in parts.iter().enumerate() {
            written = written.replace(&stand(at), part);
        }
        let written = Selector::read(&written, "").map_or(written, |set| set.to_string());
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

/// Adds to `made` the units of `units`, the declaration at `at`, whose
/// match names `matched`, with the layer units of each; returns the names
/// of its units and the layers that one of them holds.
pub(crate) fn units_of_match<'u>(
    units: &'u Units,
    (at, matched): (usize, &[(String, Vec<String>)]),
    places: &BTreeMap<String, Vec<usize>>,
    made: &mut Vec<(Unit, usize)>,
) -> (BTreeSet<String>, BTreeSet<&'u String>) {
    let mut names = BTreeSet::new();
    let mut held = BTreeSet::new();
    for (path, captures) in matched {
        let name = name(units.name.as_deref(), captures, path);
        for layer in units.layers.iter().flat_map(|level| &level.members) {
            let inner = format!("{path}/{layer}");
            let Some(files) = places.get(&inner) else {
                continue;
            };
            held.insert(layer);
            let unit = Unit {
                name: format!("{name}/{layer}"),
                path: inner,
                files: files.clone(),
            };
            made.push((unit, usize::MAX));
        }
        let files = places.get(path).cloned().unwrap_or_default();
        names.insert(name.clone());
        let path = path.clone();
        made.push((Unit { name, path, files }, at));
    }
    (names, held)
}
