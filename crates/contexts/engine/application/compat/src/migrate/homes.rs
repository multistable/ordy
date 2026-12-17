// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where each drafted rule is declared, and what each unit is named: in the local file of the deepest module folder that holds every file its subject can name, else every file of its second set, and else at the top, so that a rule file speaks only of pairs with an end in its own subtree (15.5 of `docs/spec/rules.md`); a rule whose exceptions mask an import with no end there stays at the top, where an exception masks every import that it names (16.4).

use std::collections::{BTreeMap, BTreeSet};

use super::drafts::{Drafted, Form, Match, Target, Unit};
use super::places::{Places, folder};
use super::read::Aside as Kind;

/// Returns whether `path` is `folder` or stands below it.
pub(super) fn within(path: &str, folder: &str) -> bool {
    path == folder
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Returns the deepest module folder that holds each of `paths`, none
/// where none does or `paths` is empty.
fn deepest(paths: &[String], places: &Places) -> Option<String> {
    let mut common: Option<Vec<&str>> = None;
    for path in paths {
        let at = if places.is_module_folder(path) {
            path.as_str()
        } else {
            folder(path)
        };
        let parts: Vec<&str> = at.split('/').filter(|part| !part.is_empty()).collect();
        common = Some(match common {
            None => parts,
            Some(held) => held
                .iter()
                .zip(&parts)
                .take_while(|(one, other)| one == other)
                .map(|(one, _)| *one)
                .collect(),
        });
    }
    let mut parts = common?;
    while !parts.is_empty() {
        let candidate = parts.join("/");
        if places.is_module_folder(&candidate) {
            return Some(candidate);
        }
        parts.pop();
    }
    None
}

/// Returns `home`, or the folder of the unit whose layer it is, where a
/// unit of `units` or of `matches` has a layer there: a local file there
/// would declare of the layer's unit too.
fn above_layers(home: String, units: &BTreeMap<String, Unit>, matches: &[Match]) -> String {
    let folders = matches.iter().flat_map(|held| {
        let members = held.members.iter();
        members.map(move |path| (path, &held.unit))
    });
    for (path, unit) in units.iter().chain(folders) {
        let Some(inside) = home
            .strip_prefix(path.as_str())
            .and_then(|rest| rest.strip_prefix('/'))
        else {
            continue;
        };
        let mut layers = unit.layers.iter().flat_map(|(paths, _)| paths);
        if layers.any(|layer| within(inside, layer)) {
            return path.clone();
        }
    }
    home
}

/// Returns `home`, or the deepest module folder above it, where two tables
/// make it a unit, as `made` counts those of the matches: a local file there
/// would declare of each (15.1 of `docs/spec/rules.md`), and its rules be
/// judged twice; none where no folder above it is a module's.
fn once(
    home: String,
    (units, made): (&BTreeMap<String, Unit>, &BTreeMap<&str, usize>),
    places: &Places,
) -> Option<String> {
    let mut at = home;
    loop {
        let tables = made.get(at.as_str()).copied().unwrap_or_default()
            + usize::from(units.contains_key(&at));
        if tables <= 1 {
            return Some(at);
        }
        let mut up = at.clone();
        loop {
            let above = folder(&up).len();
            up.truncate(above);
            if up.is_empty() || places.is_module_folder(&up) {
                break;
            }
        }
        if up.is_empty() {
            return None;
        }
        at = up;
    }
}

/// Places each forbid of `contracts` in the local file of the folder that
/// it speaks for, where one does and its exceptions allow it, and declares
/// an open unit at each such folder among `units` that none of `matches`
/// makes a unit.
pub(super) fn placed(
    contracts: &mut [Drafted],
    (units, matches): (&mut BTreeMap<String, Unit>, &[Match]),
    places: &Places,
) {
    let mut made: BTreeMap<&str, usize> = BTreeMap::new();
    for path in matches.iter().flat_map(|held| &held.members) {
        *made.entry(path.as_str()).or_default() += 1;
    }
    for drafted in contracts.iter_mut() {
        for at in 0..drafted.rules.len() {
            let Some(rule) = drafted.rules.get(at) else {
                continue;
            };
            match rule.form {
                Form::Forbid { .. } => {}
                Form::Acyclic { .. } | Form::Siblings(_) => continue,
            }
            let home = deepest(&rule.subject, places)
                .or_else(|| deepest(&rule.second, places))
                .map(|home| above_layers(home, units, matches))
                .and_then(|home| once(home, (units, &made), places));
            let Some(home) = home else {
                continue;
            };
            let masked_there = drafted
                .asides
                .iter()
                .filter(|aside| {
                    aside.target == Target::Declared(at) && aside.kind == Kind::Exception
                })
                .all(|aside| {
                    let (from, to) = &aside.paths;
                    let inside = |paths: &Vec<String>| {
                        !paths.is_empty() && paths.iter().all(|path| within(path, &home))
                    };
                    inside(from) || inside(to)
                });
            if !masked_there {
                continue;
            }
            if !made.contains_key(home.as_str()) {
                units.entry(home.clone()).or_default();
            }
            if let Some(rule) = drafted.rules.get_mut(at) {
                rule.home = Some(home);
            }
        }
    }
}

/// Returns the runs of the last parts of `path`, each joined by `-`, the
/// shortest first, each once.
fn runs(path: &str) -> Vec<String> {
    let parts: Vec<&str> = path.split('/').collect();
    let mut runs: Vec<String> = Vec::new();
    for count in 1..=parts.len() {
        let run = parts
            .get(parts.len().saturating_sub(count)..)
            .unwrap_or_default()
            .join("-");
        if !runs.contains(&run) {
            runs.push(run);
        }
    }
    runs
}

/// Returns the name of each unit by its path, each unique: the shortest
/// run of its path's last parts, joined by `-`, that no other unit's path
/// gives as a run of any length; else its whole run, with `-2`, `-3` and
/// so on where that is taken, never a run that a path gives.
pub(super) fn names(units: &BTreeMap<String, Unit>) -> BTreeMap<String, String> {
    let runs: Vec<(&String, Vec<String>)> = units.keys().map(|path| (path, runs(path))).collect();
    let mut given: BTreeMap<&str, usize> = BTreeMap::new();
    for run in runs.iter().flat_map(|(_, runs)| runs) {
        *given.entry(run.as_str()).or_default() += 1;
    }
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let mut names = BTreeMap::new();
    for (path, own) in &runs {
        let alone = own.iter().find(|run| given.get(run.as_str()) == Some(&1));
        let name = alone.cloned().unwrap_or_else(|| {
            let whole = own.last().cloned().unwrap_or_default();
            let mut name = whole.clone();
            let mut count = 1_usize;
            while taken.contains(&name) || (count > 1 && given.contains_key(name.as_str())) {
                count += 1;
                name = format!("{whole}-{count}");
            }
            name
        });
        taken.insert(name.clone());
        names.insert((*path).clone(), name);
    }
    names
}

/// The names that a migration's units take.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Names {
    /// The name of each unit by its path: of a table of its own, as
    /// [`names`] gives it, and else of the first match that makes it.
    pub(super) units: BTreeMap<String, String>,
    /// What the names of each match's units open with.
    pub(super) prefixes: Vec<String>,
}

impl Names {
    /// Returns the name of the unit at `path`, that the match at `at` of
    /// `matches` makes where one does.
    pub(super) fn of(&self, (at, path): (Option<usize>, &str), matches: &[Match]) -> String {
        let name = match at {
            Some(at) => matches
                .get(at)
                .zip(self.prefixes.get(at))
                .and_then(|(held, prefix)| held.name(prefix, path)),
            None => self.units.get(path).cloned(),
        };
        name.unwrap_or_default()
    }
}

/// Returns the names of `units` and of the units of `matches`, whose names
/// open with the shortest run of the parts of their match that are names
/// that no other match takes, and then `/`, which no name of a unit of a
/// table of its own holds: so the units below `shop` are `shop/a` and
/// `shop/b` beside the unit `shop`, save where one would be `shop/layers`,
/// which opens the ids of that unit's own layers' rules.
pub(super) fn named(units: &BTreeMap<String, Unit>, matches: &[Match]) -> Names {
    let own = names(units);
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let mut prefixes = Vec::new();
    for held in matches {
        let free = |run: &String| {
            let layers = format!("{run}/layers");
            let mut names = held.members.iter().filter_map(|path| held.name(run, path));
            !taken.contains(run)
                && !(own.values().any(|name| name == run) && names.any(|name| name == layers))
        };
        let named = held.parts.iter().filter(|part| *part != "*");
        let parts: Vec<&str> = held
            .top
            .split('/')
            .chain(named.map(String::as_str))
            .collect();
        let runs = runs(&parts.join("/"));
        let shortest = runs.iter().find(|run| free(run)).cloned();
        let prefix = shortest.unwrap_or_else(|| {
            let whole = runs.last().cloned().unwrap_or_default();
            let mut counted = (2_usize..).map(|count| format!("{whole}-{count}"));
            counted.find(free).unwrap_or(whole)
        });
        taken.insert(prefix.clone());
        prefixes.push(prefix);
    }
    let mut given = Names {
        units: own,
        prefixes,
    };
    for (held, prefix) in matches.iter().zip(&given.prefixes) {
        for path in &held.members {
            if let Some(name) = held.name(prefix, path) {
                given.units.entry(path.clone()).or_insert(name);
            }
        }
    }
    given
}
