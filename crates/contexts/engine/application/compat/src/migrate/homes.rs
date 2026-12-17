// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where each drafted rule is declared, and what each unit is named: in the local file of the deepest module folder that holds every file its subject can name, else every file of its second set, and else at the top, so that a rule file speaks only of pairs with an end in its own subtree (15.5 of `docs/spec/rules.md`); a rule whose exceptions mask an import with no end there stays at the top, where an exception masks every import that it names (16.4).

use std::collections::{BTreeMap, BTreeSet};

use super::drafts::{Drafted, Form, Pattern, Target, Unit};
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
/// unit of `units` has a layer there: a local file there would declare of
/// the layer's unit too.
fn above_layers(home: String, units: &BTreeMap<String, Unit>) -> String {
    let layered = units.iter().filter(|(_, unit)| !unit.layers.is_empty());
    for (path, unit) in layered {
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
/// make it a unit, as `made` counts those of `patterns`: a local file there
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
/// an open unit at each such folder among `units` that no match of
/// `patterns` makes a unit.
pub(super) fn placed(
    contracts: &mut [Drafted],
    (units, patterns): (&mut BTreeMap<String, Unit>, &[Pattern]),
    places: &Places,
) {
    let mut made: BTreeMap<&str, usize> = BTreeMap::new();
    for path in patterns.iter().flat_map(|pattern| &pattern.members) {
        *made.entry(path.as_str()).or_default() += 1;
    }
    for drafted in contracts.iter_mut() {
        for at in 0..drafted.rules.len() {
            let Some(rule) = drafted.rules.get(at) else {
                continue;
            };
            if matches!(rule.form, Form::Acyclic { .. }) {
                continue;
            }
            let home = deepest(&rule.subject, places)
                .or_else(|| deepest(&rule.second, places))
                .map(|home| above_layers(home, units))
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

/// Returns the name of each unit by its path: those of `units` as `names`
/// gives them, and each other unit that a match of `patterns` makes, by its
/// match's prefix and its parts below the match's folder, which hold a `/`
/// that no name of `names` holds.
pub(super) fn named(
    units: &BTreeMap<String, Unit>,
    patterns: &[Pattern],
) -> BTreeMap<String, String> {
    let mut named = names(units);
    for pattern in patterns {
        for path in &pattern.members {
            if let Some(name) = pattern.name(path) {
                named.entry(path.clone()).or_insert(name);
            }
        }
    }
    named
}
