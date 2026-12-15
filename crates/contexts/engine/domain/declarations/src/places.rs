// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folders and modules of a head that may be units, what a match names of them, and each unit's name (13.1 and 13.2 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Position, Selector, Sign};

use crate::findings::Emptied;
use crate::resolve::{Found, Of, Unit};
use crate::templates::Inherited;
use crate::units::{Level, PublishedTo, Units};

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
    let mut nothing = Vec::new();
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
            nothing.push(Selector::written_path(glob));
        }
    }
    let alone = emptied(nothing.len(), units.matched.len());
    found.extend(
        nothing
            .into_iter()
            .map(|glob| Found::nothing(units, (Of::Match, alone), glob)),
    );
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

/// Returns whether `selector`, a text of a `[[units]]` read from a unit's
/// folder, may name a file on a head whose files are at `paths`, in their
/// order, and whose units are named `units`: where an atom at its own sign
/// names one, a path a file at it or under it, a unit one that is made, and
/// any other atom, a kind or a walk of the graph, may (1.2 of
/// `docs/spec/selector.md`, 13.9 of `docs/spec/rules.md`). A module is
/// named by its `.py`, or as a unit.
pub(crate) fn names_any(selector: &Selector, paths: &[&str], units: &BTreeSet<&str>) -> bool {
    let mut own = selector
        .positions()
        .into_iter()
        .filter(|(_, sign)| *sign == Sign::Same)
        .map(|(position, _)| position)
        .peekable();
    if own.peek().is_none() {
        return true;
    }
    own.any(|position| match position {
        Position::Path(glob) => names_a_file(glob, paths),
        Position::Unit(name) => units.iter().any(|unit| Selector::stands_for(name, unit)),
        Position::External(_)
        | Position::Missing(_)
        | Position::Kind(_)
        | Position::Member
        | Position::Siblings
        | Position::Walk => true,
    })
}

/// Returns whether `glob`, a path or a glob from the top, names a file of
/// `paths`, which stand in their order: the file at it, or one under a
/// folder at it (1.8 and 1.11 of `docs/spec/selector.md`).
fn names_a_file(glob: &str, paths: &[&str]) -> bool {
    if glob.contains('*') {
        // Only the paths under the glob's folders before its first `*` can
        // be named, and they stand together in the order of the paths.
        let fixed = glob.split('*').next().unwrap_or_default();
        let folder = fixed.rsplit_once('/').map_or("", |(folder, _)| folder);
        let from = paths.partition_point(|path| *path < folder);
        let under = paths.get(from..).unwrap_or_default().iter();
        let set = Selector::at(glob);
        return under
            .take_while(|path| path.starts_with(folder))
            .any(|path| set.names_path(path) == Some(true));
    }
    if glob.is_empty() {
        return !paths.is_empty();
    }
    let at = paths.partition_point(|path| *path < glob);
    let folder = format!("{glob}/");
    let under = paths.partition_point(|path| *path < folder.as_str());
    paths.get(at).is_some_and(|path| *path == glob)
        || paths
            .get(under)
            .is_some_and(|path| path.starts_with(&folder))
}

/// Returns the match of `units` as a finding of the declarations names the
/// table where no rule is its subject: each path of it in its canonical
/// form, from the top with `//`, joined by `, `, which no rule's id can be
/// (6.9 of `docs/spec/record.md`).
pub(crate) fn matched_code(units: &Units) -> String {
    let paths = units
        .matched
        .iter()
        .map(|path| Selector::written_path(path));
    paths.collect::<Vec<_>>().join(", ")
}

/// Returns `child`, a folder or a module one part below a unit, as a
/// finding echoes it: from the top with `//`, a module with its file's
/// ending, as `paths`, in their order, hold it.
pub(crate) fn echoed_child(child: &str, paths: &[&str]) -> String {
    if names_a_file(child, paths) {
        return Selector::written_path(child);
    }
    let ending = [".py", ".pyi"].into_iter().find(|ending| {
        let file = format!("{child}{ending}");
        paths.binary_search(&file.as_str()).is_ok()
    });
    Selector::written_path(&format!("{child}{}", ending.unwrap_or_default()))
}

/// Returns the paths one part below `path` that may be units, in their
/// order: its folders and its modules but `__init__`.
pub(crate) fn children(path: &str, places: &BTreeMap<String, Vec<usize>>) -> Vec<String> {
    let prefix = format!("{path}/");
    places
        .range(prefix.clone()..)
        .take_while(|(held, _)| held.starts_with(&prefix))
        .filter_map(|(held, _)| {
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
    /// The children of its exhaustive units, by their last parts.
    pub(crate) children: &'m BTreeSet<String>,
}

impl Unmatched<'_> {
    /// Returns what of `units` names nothing on a head whose files are at
    /// `paths`, in their order, and whose units are named `every`: a path
    /// of `reads` or `publishes`, or of a `to`, in every unit, a layer in
    /// every unit, a level's name, and a path of `exhaustive.except` that
    /// names a child of no unit (13.9 of `docs/spec/rules.md`). Each is
    /// about the table, by its match.
    pub(crate) fn found(
        &self,
        units: &Units,
        paths: &[&str],
        every: &BTreeSet<&str>,
    ) -> Vec<Found> {
        let mut found = Vec::new();
        let echo = |text: &String| echoed(text, &units.matched);
        let inherited = units.inherited.as_ref();
        let theirs = |count: fn(&Inherited) -> usize| inherited.map_or(0, count);
        let (layered, excepted) =
            inherited.map_or((false, false), |held| (held.layers, held.exhaustive));
        if !self.matched.is_empty() {
            let names = |text: &String| {
                self.matched.iter().any(|(home, _)| {
                    Selector::read(text, home).is_ok_and(|set| names_any(&set, paths, every))
                })
            };
            let mut key = |of, texts: Vec<&String>, others: bool| {
                let nothing: Vec<&&String> = texts.iter().filter(|text| !names(text)).collect();
                let alone = emptied(nothing.len(), texts.len() + usize::from(others));
                for text in nothing {
                    found.push(Found::nothing(units, (of, alone), echo(text)));
                }
            };
            let reads = units.reads.iter().skip(theirs(|held| held.reads));
            key(Of::Reads, reads.collect(), false);
            let entries = units
                .publishes_to
                .iter()
                .skip(theirs(|held| held.publishes_to));
            let entries: Vec<&PublishedTo> = entries.collect();
            let publishes = units.publishes.iter().skip(theirs(|held| held.publishes));
            key(Of::Publishes, publishes.collect(), !entries.is_empty());
            for entry in entries {
                key(Of::Path, vec![&entry.path], false);
                key(Of::To, entry.to.iter().collect(), false);
            }
            if !layered {
                let held = |layer: &String| self.held.contains(layer);
                for (layer, alone) in lacking(&units.layers, held) {
                    found.push(Found::nothing(units, (Of::Layer, alone), echo(layer)));
                }
            }
            let except: Vec<&String> = if excepted {
                Vec::new()
            } else {
                units.exhaustive.iter().flatten().collect()
            };
            let childless: Vec<&&String> = except
                .iter()
                .filter(|text| !self.children.contains(text.trim_matches('/')))
                .collect();
            let alone = emptied(childless.len(), except.len());
            for text in childless {
                found.push(Found::nothing(units, (Of::Except, alone), echo(text)));
            }
        }
        let named = |member: &String| self.names.contains(member);
        for (member, alone) in lacking(&units.levels, named) {
            let unit = Selector::written_unit(member);
            found.push(Found::nothing(units, (Of::Level, alone), unit));
        }
        found
    }
}

/// Returns what taking out the `lacking` texts of a key of `held` texts,
/// those that name nothing, leaves empty: the key where they are all of
/// them, and nothing else.
pub(crate) const fn emptied(lacking: usize, held: usize) -> Emptied {
    if lacking == held {
        Emptied::Key
    } else {
        Emptied::Nothing
    }
}

/// Returns each member of `levels` that `names` says names nothing, with
/// what taking out every such member leaves empty: `layers` or `levels`
/// where none names anything; else its level where none of its level does
/// (13.9 of `docs/spec/rules.md`).
pub(crate) fn lacking(
    levels: &[Level],
    names: impl Fn(&String) -> bool,
) -> Vec<(&String, Emptied)> {
    let every = levels
        .iter()
        .flat_map(|level| &level.members)
        .all(|member| !names(member));
    let mut found = Vec::new();
    for level in levels {
        let lacking: Vec<&String> = level
            .members
            .iter()
            .filter(|member| !names(member))
            .collect();
        let alone = if every {
            Emptied::Key
        } else if lacking.len() == level.members.len() {
            Emptied::Level
        } else {
            Emptied::Nothing
        };
        found.extend(lacking.into_iter().map(|member| (member, alone)));
    }
    found
}

/// A part of a match's path that stands in for a part with a `*` while a
/// text is read from that path, so that `..` may climb above it.
const STANDS: char = '\u{e000}';

/// Returns `home`, a path or a glob of a match, with each part that holds a
/// `*` standing for one part of its own, so that a text may be read from
/// it; and what writes a text read from it back with those parts, in its
/// canonical form from the top.
pub(crate) fn standing(home: &str) -> (String, impl Fn(&str) -> String) {
    let parts: Vec<String> = home.split('/').map(str::to_owned).collect();
    let stand = |at: usize| format!("{STANDS}{at}{STANDS}");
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
        Selector::read(&written, "").map_or(written, |set| set.to_string())
    };
    (held.join("/"), stood)
}

/// Returns `text`, a set read from the folder of each unit of a match whose
/// paths are `homes`, as a finding echoes it: in its canonical form from
/// the top, read from each path, each part with a `*` standing for one part
/// of its own; the forms that the paths give, each once, joined by `, `
/// (2.4 of `docs/spec/record.md`). So `api` of `shop/*` is `//shop/*/api`,
/// and `../kernel` is `//shop/kernel`.
pub(crate) fn echoed(text: &str, homes: &[String]) -> String {
    let mut echoes: Vec<String> = Vec::new();
    for home in homes {
        let (held, stood) = standing(home);
        let Ok(set) = Selector::read(text, &held) else {
            continue;
        };
        let written = stood(&set.to_string());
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
