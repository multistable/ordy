// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two rules that close a unit, `<unit>/reads` and `<unit>/publishes`, and the grant of each entry of its `reads` and `publishes`, each read from 13.4, 13.5 and 13.12 of `docs/spec/rules.md`.

use std::collections::BTreeSet;

use crate::graph::{Kind, Point};
use crate::rules::{Forbids, Form, Grain, Grant, Subject};
use crate::selector::{self, Selector};

use super::local::Beside;
use super::places::{Head, echoed, names_any};
use super::read::Declaration;
use super::resolve::{Granted, Grants, Unit, declared};
use super::units::Units;

/// What the entries of a unit grant: the sets of its `reads` and of its
/// `publishes`, the grants of its rule of `publishes`, one for each entry
/// with a `to`, and the grant of each entry.
#[derive(Default)]
struct Entries {
    /// The sets of `reads` that name a file.
    reads: Vec<Selector>,
    /// The sets of `publishes` that name a file.
    publishes: Vec<Selector>,
    /// The grants of the entries with a `to`.
    granted: Vec<Grant>,
    /// The grant of each entry.
    grants: Vec<Granted>,
}

/// Returns where an entry of `units` stands, and the paths that it is read
/// from as a finding echoes it: of a local file's, which `local` says, its
/// top and its folder; of its template's, which `theirs` says, the
/// template's line and homes; else the table's.
fn placed(units: &Units, (theirs, local): Owned) -> (u32, Vec<String>) {
    let template = units.inherited.as_ref().filter(|_| theirs);
    match units.beside.as_ref().filter(|_| local) {
        Some(beside) => (1, vec![beside.folder.clone()]),
        None => template.map_or_else(
            || (units.line, units.matched.clone()),
            |held| (held.line, held.homes.clone()),
        ),
    }
}

/// Whether an entry is its template's, and whether it is a local file's.
type Owned = (bool, bool);

/// Returns what the entries of `unit`, which `units` declares, grant on
/// `head`, each read from the unit's folder where it names a file: of
/// `reads`, from the unit's files to the source files that it names
/// outside it; of `publishes`, from every source file outside the unit to
/// what it names; of an entry with a `to`, from the source files of its
/// `to` outside the unit to its path (13.12).
fn entries(units: &Units, unit: &Unit, head: &Head<'_>, every: &BTreeSet<&str>) -> Entries {
    let names_any = |set: &Selector| names_any(set, head.paths, every);
    let read = |text: &String| selector::read(text, &unit.path).ok().filter(names_any);
    let own = Selector::Unit(unit.name.clone());
    let outside = |set: Selector| {
        let sources = Selector::Kind(Kind::Source);
        Selector::intersection(Selector::difference(set, own.clone()), sources)
    };
    let mut made = Entries::default();
    let inherited = units.inherited.as_ref();
    let grant =
        |(entry, theirs, local): (Grants, bool, bool), rule: &str, from: Selector, to: Selector| {
            let (line, homes) = placed(units, (theirs, local));
            Granted {
                line,
                echoed: echoed(entry.text(), &homes),
                entry,
                unit: unit.name.clone(),
                rule: format!("{}/{rule}", unit.name),
                from,
                to,
            }
        };
    let theirs = |count: fn(&super::units::Inherited) -> usize, slot: usize| {
        inherited.is_some_and(|held| slot < count(held))
    };
    let local = |count: fn(&Beside) -> usize, slot: usize| {
        units
            .beside
            .as_ref()
            .is_some_and(|held| slot >= count(held))
    };
    let files = Selector::files_of(own.clone());
    let everyone = Selector::difference(Selector::Kind(Kind::Source), own.clone());
    for (slot, text) in units.reads.iter().enumerate() {
        if let Some(set) = read(text) {
            let entry = (
                Grants::Reads(text.clone()),
                theirs(|held| held.reads, slot),
                local(|held| held.reads, slot),
            );
            made.grants
                .push(grant(entry, "reads", files.clone(), outside(set.clone())));
            made.reads.push(set);
        }
    }
    for (slot, text) in units.publishes.iter().enumerate() {
        if let Some(set) = read(text).map(|set| skipping(set, &names_any)) {
            let entry = (
                Grants::Publishes(text.clone()),
                theirs(|held| held.publishes, slot),
                local(|held| held.publishes, slot),
            );
            made.grants
                .push(grant(entry, "publishes", everyone.clone(), set.clone()));
            made.publishes.push(set);
        }
    }
    for (slot, (path, to)) in units.publishes_to.iter().enumerate() {
        let path_set = read(path).map(|set| skipping(set, &names_any));
        let to = to.iter().filter_map(read).reduce(Selector::union);
        if let (Some(path_set), Some(to)) = (path_set, to) {
            let entry = (
                Grants::PublishesTo(path.clone()),
                theirs(|held| held.publishes_to, slot),
                local(|held| held.publishes_to, slot),
            );
            made.grants.push(grant(
                entry,
                "publishes",
                outside(to.clone()),
                path_set.clone(),
            ));
            made.granted.push(Grant { path: path_set, to });
        }
    }
    made
}

/// Returns the two rules that close `unit`, which `units` declares, each
/// a forbid with `direct = true` judged file by file: of its files, to every
/// source file outside it but those that its `reads` name; and of every
/// source file outside it, to its files but those that its `publishes`
/// name, a glob of which names no module whose name opens with `_`, and,
/// for the files of an entry's `to`, those of its path (13.4, 13.5); with
/// the grants of each entry, each the pairs that it takes out of its rule
/// (13.12).
pub(super) fn closure(
    units: &Units,
    unit: &Unit,
    head: &Head<'_>,
    every: &BTreeSet<&str>,
) -> (Vec<Declaration>, Vec<Granted>) {
    let made = entries(units, unit, head, every);
    let own = Selector::Unit(unit.name.clone());
    let outside = |set: Selector, granted: &[Selector]| {
        granted
            .iter()
            .fold(set, |set, grant| Selector::difference(set, grant.clone()))
    };
    let everyone = Selector::difference(Selector::Kind(Kind::Source), own.clone());
    let forbid = |subject, to, granted| Form::Forbid {
        subject: Subject {
            set: subject,
            grain: Grain::Files,
        },
        to,
        forbids: Forbids::Naming,
        avoiding: None,
        granted,
    };
    let (labels, why, fix) = (&units.mechanisms, &units.why, &units.fix);
    let rules = vec![
        declared(
            units,
            (
                format!("{}/reads", unit.name),
                forbid(
                    Selector::files_of(own.clone()),
                    outside(everyone.clone(), &made.reads),
                    Vec::new(),
                ),
            ),
            (Point::Mentioned, &labels.reads),
            (&why.reads, &fix.reads),
        ),
        declared(
            units,
            (
                format!("{}/publishes", unit.name),
                forbid(everyone, outside(own, &made.publishes), made.granted),
            ),
            (Point::Mentioned, &labels.publishes),
            (&why.publishes, &fix.publishes),
        ),
    ];
    (rules, made.grants)
}

/// Returns `set`, a path of `publishes`, less the modules whose name opens
/// with `_` where it is one glob whose last part opens with `*` and some
/// such module is named, as `names_any` says (13.5).
fn skipping(set: Selector, names_any: &impl Fn(&Selector) -> bool) -> Selector {
    let Selector::Paths(globs) = &set else {
        return set;
    };
    let [glob] = globs.as_slice() else {
        return set;
    };
    let (folder, last) = glob.rsplit_once('/').unwrap_or(("", glob));
    let skipped = if folder.is_empty() {
        format!("_{last}")
    } else {
        format!("{folder}/_{last}")
    };
    let underscored = selector::read(&format!("//{skipped}"), "")
        .ok()
        .filter(names_any);
    match underscored {
        Some(underscored) if last.starts_with('*') => {
            Selector::difference(set.clone(), underscored)
        }
        Some(_) | None => set,
    }
}
