// SPDX-License-Identifier: MIT OR Apache-2.0
//! A template drawn for a configuration of units: the keys of a `[[units]]` that it may hold, its limits, and the rules that it gives each unit.

use crate::declarations::{Table, Value};

use super::super::random::Random;
use super::matched::{one, some, table, text, units};

/// Returns a template drawn on the paths of [`paths`]: the keys of a
/// `[[units]]` but `match`, `name` and `levels`, each as [`units`] draws it
/// and as often, but `mode` and `possible` half as often, and the keys of
/// `levels` of its `when`, `mechanisms`, `why` and `fix` once in twenty;
/// the limits of its structural rules once in three, below 0 once in a
/// while; and none to two rules that it gives, a forbid or an
/// acyclic rule, each written from the unit.
pub(super) fn template(random: &mut Random) -> Table {
    let mut drawn = units(random);
    let moded = random.one_in(2);
    drawn.entries.retain(|entry| {
        let key = entry.key.as_str();
        !["match", "name", "levels"].contains(&key)
            && (moded || !["mode", "possible"].contains(&key))
    });
    if !random.one_in(20) {
        for entry in &mut drawn.entries {
            if let Value::Table(held) = &mut entry.value
                && ["when", "mechanisms", "why", "fix"].contains(&entry.key.as_str())
            {
                held.entries.retain(|inner| inner.key != "levels");
            }
        }
    }
    if random.one_in(3) {
        let limit = |random: &mut Random| {
            if random.one_in(20) {
                Value::Whole(-1)
            } else {
                Value::Whole(i64::try_from(random.below(3)).unwrap_or(0))
            }
        };
        let limits = vec![("reads", limit(random)), ("layers", limit(random))];
        push(&mut drawn, "exceptions", Value::Table(table(limits)));
    }
    let mut forbid = Vec::new();
    for place in 0..random.below(3) {
        forbid.push((0, Value::Table(given(random, "forbid", place))));
    }
    if !forbid.is_empty() {
        push(&mut drawn, "forbid", Value::List(forbid));
    }
    if random.one_in(4) {
        let acyclic = vec![(0, Value::Table(given(random, "acyclic", 2)))];
        push(&mut drawn, "acyclic", Value::List(acyclic));
    }
    drawn
}

/// Adds `key` with `value` to `table`.
pub(super) fn push(table: &mut Table, key: &str, value: Value) {
    table.entries.push(crate::declarations::Entry {
        key: key.to_owned(),
        line: 0,
        value,
    });
}

/// Returns a rule that a template gives, of the table `form`, a forbid or
/// an acyclic rule, its paths written from the unit: an id,
/// sets of one or two texts, a set to avoid once in six, and each other
/// key now and then; its id the `place`th of three, or any once in ten;
/// once in a while an id kept for a later version, a path that a unit
/// cannot read, or a limit below 0.
pub(super) fn given(random: &mut Random, form: &str, place: usize) -> Table {
    let forbid = form == "forbid";
    let ids = ["out-of-domain", "no-infra", "apart"];
    let mut id = text(ids.get(place).copied().unwrap_or("apart"));
    if random.one_in(10) {
        id = one(random, &ids);
    }
    if random.one_in(60) {
        id = text("reads");
    }
    let from = ["domain", "api", ".", "domain/model.py", "ghost", "infra"];
    let to = [
        "infra",
        "../kernel",
        "unit:sales",
        "..",
        "ghost/x",
        "(api union infra) except .",
        "//lib",
    ];
    let mut choices: Vec<Value> = from.iter().map(|choice| text(choice)).collect();
    if random.one_in(50) {
        choices = vec![text("../../../..")];
    }
    let mut entries: Vec<(&str, Value)> = vec![("id", id)];
    let subject = some(random, &choices);
    if forbid {
        entries.push(("from", subject));
        let to: Vec<Value> = to.iter().map(|choice| text(choice)).collect();
        entries.push(("to", some(random, &to)));
        if random.one_in(2) {
            entries.push(("direct", Value::Boolean(true)));
        }
    } else {
        entries.push(("members", subject));
    }
    if random.one_in(6) {
        entries.push(("avoiding", text("api")));
    }
    if random.one_in(4) {
        entries.push(("when", one(random, &["at-import", "loaded", "mentioned"])));
    }
    if random.one_in(8) {
        entries.push(("tests", Value::Boolean(true)));
    }
    if random.one_in(10) {
        let universe = if random.one_in(5) { "reach(.)" } else { "." };
        entries.push(("universe", text(universe)));
    }
    if random.one_in(6) {
        entries.push(("mode", one(random, &["report", "hold"])));
    }
    if random.one_in(4) {
        let limit = if random.one_in(20) { -2 } else { 1 };
        entries.push(("exceptions", Value::Whole(limit)));
    }
    if random.one_in(5) {
        entries.push(("why", text("Its author says so.")));
    }
    table(entries)
}
