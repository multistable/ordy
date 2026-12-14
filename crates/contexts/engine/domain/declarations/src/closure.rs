// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two rules that close a unit, `<unit>/reads` and `<unit>/publishes`, and the grant of each entry of its `reads` and `publishes` (13.4, 13.5 and 13.12 of `docs/spec/rules.md`).

use graph::{Followed, Point, Selector};
use rules::{Declaration, Forbids, Form, Grain, Grant, Subject};

use crate::resolve::{Granted, Grants, Unit, files_of, read, units_of};
use crate::units::Units;

/// Returns `set` less each of `granted`; none where the text so written is
/// no selector.
fn outside(set: &Selector, granted: &[&Selector]) -> Option<Selector> {
    let text = granted.iter().fold(format!("({set})"), |text, grant| {
        text + " except (" + &grant.to_string() + ")"
    });
    read(&text, "")
}

/// Returns the source files of `set` outside `own`.
fn sources_outside(set: &Selector, own: &Selector) -> Option<Selector> {
    let outside = outside(set, &[own])?;
    read(&format!("({outside}) intersect kind:source"), "")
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
    (own, files, everyone): (&Selector, &Selector, Option<&Selector>),
) -> Entries {
    let mut made = Entries {
        reads: Vec::new(),
        publishes: Vec::new(),
        granted: Vec::new(),
        grants: Vec::new(),
    };
    let mut grant = |entry: Grants, rule: &str, from: Option<Selector>, to: Selector| {
        if let Some(from) = from {
            made.grants.push(Granted {
                place: units.place.clone(),
                code: units.matched.join(", "),
                entry,
                unit: unit.name.clone(),
                rule: format!("{}/{rule}", unit.name),
                from,
                to,
            });
        }
    };
    let read_here = |text: &String| read(text, &unit.path).filter(names_any);
    let mut reads = Vec::new();
    for text in &units.reads {
        if let Some(set) = read_here(text) {
            if let Some(to) = sources_outside(&set, own) {
                grant(
                    Grants::Reads(text.clone()),
                    "reads",
                    Some(files.clone()),
                    to,
                );
            }
            reads.push(set);
        }
    }
    let mut publishes = Vec::new();
    for text in &units.publishes {
        if let Some(set) = read_here(text).map(|set| skipping(set, names_any)) {
            let from = everyone.cloned();
            grant(
                Grants::Publishes(text.clone()),
                "publishes",
                from,
                set.clone(),
            );
            publishes.push(set);
        }
    }
    let mut granted = Vec::new();
    for entry in &units.publishes_to {
        let path = read_here(&entry.path).map(|set| skipping(set, names_any));
        let to = entry.to.iter().filter_map(read_here).reduce(Selector::or);
        if let (Some(path), Some(to)) = (path, to) {
            let from = sources_outside(&to, own);
            grant(
                Grants::PublishesTo(entry.path.clone()),
                "publishes",
                from,
                path.clone(),
            );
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
    let (Some(own), Some(sources)) = (units_of([&unit.name]), read("kind:source", "")) else {
        return (Vec::new(), Vec::new());
    };
    let files = files_of(&unit.name).unwrap_or_else(|| own.clone());
    let everyone = outside(&sources, &[&own]);
    let made = entries(units, unit, names_any, (&own, &files, everyone.as_ref()));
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
    if let Some(to) = everyone
        .as_ref()
        .and_then(|everyone| outside(everyone, &reads))
    {
        rules.push(declared(
            format!("{}/reads", unit.name),
            forbid(files, to, Vec::new()),
            Followed::naming(Point::Mentioned, &units.mechanisms.reads),
            (&units.why.reads, &units.fix.reads),
        ));
    }
    let publishes: Vec<&Selector> = made.publishes.iter().collect();
    if let (Some(from), Some(to)) = (everyone, outside(&own, &publishes)) {
        rules.push(declared(
            format!("{}/publishes", unit.name),
            forbid(from, to, made.granted),
            Followed::naming(Point::Mentioned, &units.mechanisms.publishes),
            (&units.why.publishes, &units.fix.publishes),
        ));
    }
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
        let underscored = read(&format!("//{skipped}"), "").filter(names_any)?;
        last.starts_with('*')
            .then(|| read(&format!("({selector}) except ({underscored})"), ""))
            .flatten()
    });
    skipped.unwrap_or(selector)
}
