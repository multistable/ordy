// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two rules that close a unit, `<unit>/reads` and `<unit>/publishes`, and the grant of each entry of its `reads` and `publishes` (13.4, 13.5 and 13.12 of `docs/spec/rules.md`).

use graph::{Followed, Kind, Point, Selector};
use rules::{Declaration, Forbids, Form, Grain, Grant, Place, Subject};

use crate::local::Beside;
use crate::places::echoed;
use crate::resolve::{Granted, Grants, Unit, files_of, read};
use crate::templates::Inherited;
use crate::units::Units;

/// Returns `set` less each of `granted`.
fn outside(set: &Selector, granted: &[&Selector]) -> Selector {
    granted
        .iter()
        .fold(set.clone(), |set, grant| set.except((*grant).clone()))
}

/// An entry that grants: what it is, its place among the entries of its
/// key, its line, and the texts of its `to`, where it has one.
type Entry<'t> = (Grants, usize, u32, Option<Consumers<'t>>);

/// How many entries of a key come before a unit's own: its template's, and
/// those that come before a local file's.
type Before = (fn(&Inherited) -> usize, fn(&Beside) -> usize);

/// The texts of the `to` of an entry of `publishes`.
struct Consumers<'t>(&'t [String]);

impl Consumers<'_> {
    /// Returns the texts as a finding echoes them, each read from the
    /// paths `homes`, joined by `, `.
    fn echoed(&self, homes: &[String]) -> String {
        let echoes = self.0.iter().map(|text| echoed(text, homes));
        echoes.collect::<Vec<_>>().join(", ")
    }
}

/// Returns where the entry of `units` at `slot` of its key stands, the code
/// of a finding about its template, where it is the template's, and the
/// paths that it is read from as a finding echoes it: of a local file's,
/// the file and its folder; of the template's, the template's place, code
/// and homes; else the table's place and match. `before` says how many
/// entries of the key the template states, and how many come before a
/// local file's.
fn placed(
    units: &Units,
    slot: usize,
    (theirs, before): Before,
) -> (Place, Option<String>, Vec<String>) {
    let template = units
        .inherited
        .as_ref()
        .filter(|inherited| slot < theirs(inherited));
    if let Some(beside) = units
        .beside
        .as_ref()
        .filter(|beside| slot >= before(beside))
    {
        return (beside.place.clone(), None, vec![beside.folder.clone()]);
    }
    match template {
        Some(held) => (
            held.place.clone(),
            Some(held.code.clone()),
            held.homes.clone(),
        ),
        None => (units.place.clone(), None, units.matched.clone()),
    }
}

/// Returns the source files of `set` outside `own`.
fn sources_outside(set: &Selector, own: &Selector) -> Selector {
    outside(set, &[own]).and(Selector::of_kind(Kind::Source))
}

/// What the entries of a unit's `reads` and `publishes` grant: the sets of
/// its `reads` and of its `publishes`, the grants of its rule of
/// `publishes`, one for each entry with a `to`, and the grant of each entry.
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

/// Returns what the entries of `unit`, which `units` declares, grant, each
/// read from the unit's folder where it names a file, as `names_any` says:
/// its own files being `files`, of the unit `own`, and the source files
/// outside it `everyone` (13.4, 13.5, 13.12 of `docs/spec/rules.md`).
fn entries(
    units: &Units,
    unit: &Unit,
    names_any: &impl Fn(&Selector) -> bool,
    (own, files, everyone): (&Selector, &Selector, &Selector),
) -> Entries {
    let mut made = Entries {
        reads: Vec::new(),
        publishes: Vec::new(),
        granted: Vec::new(),
        grants: Vec::new(),
    };
    let mut grant = |(entry, slot, line, to_echoed): Entry,
                     before: Before,
                     (rule, from, to): (&str, Selector, Selector)| {
        let (place, template, homes) = placed(units, slot, before);
        made.grants.push(Granted {
            place,
            template,
            echoed: echoed(entry.text(), &homes),
            entry,
            slot,
            line,
            to_echoed: to_echoed.map(|to| to.echoed(&homes)),
            unit: unit.name.clone(),
            rule: format!("{}/{rule}", unit.name),
            from,
            to,
        });
    };
    let read_here = |text: &String| read(text, &unit.path).filter(names_any);
    let mut reads = Vec::new();
    for (slot, text) in units.reads.iter().enumerate() {
        if let Some(set) = read_here(text) {
            let to = sources_outside(&set, own);
            let line = units
                .reads_at
                .get(slot)
                .copied()
                .unwrap_or(units.place.line);
            let entry = (Grants::Reads(text.clone()), slot, line, None);
            let before: Before = (|held| held.reads, |beside| beside.reads);
            grant(entry, before, ("reads", files.clone(), to));
            reads.push(set);
        }
    }
    let mut publishes = Vec::new();
    for (slot, text) in units.publishes.iter().enumerate() {
        if let Some(set) = read_here(text).map(|set| skipping(set, names_any)) {
            let line = units
                .publishes_at
                .get(slot)
                .copied()
                .unwrap_or(units.place.line);
            let entry = (Grants::Publishes(text.clone()), slot, line, None);
            let before: Before = (|held| held.publishes, |beside| beside.publishes);
            grant(entry, before, ("publishes", everyone.clone(), set.clone()));
            publishes.push(set);
        }
    }
    let mut granted = Vec::new();
    for (slot, entry) in units.publishes_to.iter().enumerate() {
        let path = read_here(&entry.path).map(|set| skipping(set, names_any));
        let to = entry.to.iter().filter_map(read_here).reduce(Selector::or);
        if let (Some(path), Some(to)) = (path, to) {
            let from = sources_outside(&to, own);
            let granted_entry = (
                Grants::PublishesTo(entry.path.clone()),
                slot,
                entry.line,
                Some(Consumers(&entry.to)),
            );
            let before: Before = (|held| held.publishes_to, |beside| beside.publishes_to);
            grant(granted_entry, before, ("publishes", from, path.clone()));
            granted.push(Grant { path, to });
        }
    }
    made.reads = reads;
    made.publishes = publishes;
    made.granted = granted;
    made
}

/// Returns the two rules that close `unit`, which `units` declares: what
/// it names outside it, but what its `reads` name, and what outsiders name
/// of it, but what its `publishes` name, a glob of which names no path
/// whose last part opens with `_`, and what an entry with `to` names for
/// the files of its `to` (13.4, 13.5 of `docs/spec/rules.md`); and the
/// grants of each entry, each the pairs that it takes out of its rule
/// (13.12).
pub(crate) fn closure(
    units: &Units,
    unit: &Unit,
    names_any: &impl Fn(&Selector) -> bool,
    declared: &impl Fn(String, Form, Followed, (&Option<String>, &Option<String>)) -> Declaration,
) -> (Vec<Declaration>, Vec<Granted>) {
    let own = Selector::unit(&unit.name);
    let files = files_of(&unit.name);
    let everyone = outside(&Selector::of_kind(Kind::Source), &[&own]);
    let made = entries(units, unit, names_any, (&own, &files, &everyone));
    let forbid = |set, to, granted| Form::Forbid {
        subject: Subject {
            set,
            grain: Grain::Files,
        },
        to,
        forbids: Forbids::Naming,
        avoiding: None,
        granted,
    };
    let mut rules = Vec::new();
    let reads: Vec<&Selector> = made.reads.iter().collect();
    rules.push(declared(
        format!("{}/reads", unit.name),
        forbid(files, outside(&everyone, &reads), Vec::new()),
        Followed::naming(Point::Mentioned, &units.mechanisms.reads),
        (&units.why.reads, &units.fix.reads),
    ));
    let publishes: Vec<&Selector> = made.publishes.iter().collect();
    rules.push(declared(
        format!("{}/publishes", unit.name),
        forbid(everyone, outside(&own, &publishes), made.granted),
        Followed::naming(Point::Mentioned, &units.mechanisms.publishes),
        (&units.why.publishes, &units.fix.publishes),
    ));
    (rules, made.grants)
}

/// Returns `selector`, a path of `publishes`, less the modules whose name
/// opens with `_` where it is a glob whose last part opens with `*` (13.5
/// of `docs/spec/rules.md`), of those that `names_any` says are named.
fn skipping(selector: Selector, names_any: &impl Fn(&Selector) -> bool) -> Selector {
    let skipped = selector.glob().and_then(|glob| {
        let (folder, last) = glob.rsplit_once('/').unwrap_or(("", glob));
        let skipped = if folder.is_empty() {
            format!("_{last}")
        } else {
            format!("{folder}/_{last}")
        };
        let underscored = Some(Selector::at(&skipped)).filter(names_any)?;
        last.starts_with('*')
            .then(|| selector.clone().except(underscored))
    });
    skipped.unwrap_or(selector)
}
