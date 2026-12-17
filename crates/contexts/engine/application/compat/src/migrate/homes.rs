// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where each drafted rule is declared, and what each unit is named: in the local file of the deepest module folder that holds every file its subject can name, else every file of its second set, and else at the top, so that a rule file speaks only of pairs with an end in its own subtree (15.5 of `docs/spec/rules.md`); a rule whose exceptions mask an import with no end there stays at the top, where an exception masks every import that it names (16.4).

use std::collections::BTreeMap;

use super::drafts::{Drafted, Form, Target, Unit};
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
    for (path, unit) in units {
        let layer = unit
            .layers
            .iter()
            .flat_map(|(paths, _)| paths)
            .any(|layer| within(&home, &format!("{path}/{layer}")));
        if layer {
            return path.clone();
        }
    }
    home
}

/// Places each forbid of `contracts` in the local file of the folder that
/// it speaks for, where one does and its exceptions allow it, and declares
/// an open unit at each such folder among `units`.
pub(super) fn placed(
    contracts: &mut [Drafted],
    units: &mut BTreeMap<String, Unit>,
    places: &Places,
) {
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
                .map(|home| above_layers(home, units));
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
            units.entry(home.clone()).or_default();
            if let Some(rule) = drafted.rules.get_mut(at) {
                rule.home = Some(home);
            }
        }
    }
}

/// Returns the name of each unit by its path: the shortest run of its
/// path's last parts, joined by `-`, that no other unit's run of as many
/// parts is.
pub(super) fn names(units: &BTreeMap<String, Unit>) -> BTreeMap<String, String> {
    let parts: Vec<(&String, Vec<&str>)> = units
        .keys()
        .map(|path| (path, path.split('/').collect()))
        .collect();
    let last = |of: &[&str], count: usize| {
        of.get(of.len().saturating_sub(count)..)
            .unwrap_or(of)
            .join("-")
    };
    let mut names = BTreeMap::new();
    for (path, own) in &parts {
        let mut count = 1;
        while count < own.len()
            && parts
                .iter()
                .any(|(other, theirs)| other != path && last(theirs, count) == last(own, count))
        {
            count += 1;
        }
        names.insert((*path).clone(), last(own, count));
    }
    names
}
