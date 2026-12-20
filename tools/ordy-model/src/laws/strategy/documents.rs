// SPDX-License-Identifier: MIT OR Apache-2.0
//! The documents of a configuration: one that declares drawn rules, the same in another order, and one broken at a place or two.

use crate::declarations::{Entry, Table, Value};
use crate::graph::{Graph, IMPORT_STATEMENT, Point};
use crate::rules::{Forbids, Form, Grain, Plain, Rule, Universe};
use crate::selector::{Selector, canonical};

use super::super::implementation::Implementation;
use super::super::random::Random;
use super::judged::judged;
use super::rule;

/// How many rules are drawn, at most, for one that a table can declare.
const TRIES: usize = 8;

/// Returns the entry of `key` with `value`, whose line [`lined`] gives.
fn entry(key: &str, value: Value) -> Entry {
    Entry {
        key: key.to_owned(),
        line: 0,
        value,
    }
}

/// Returns `table` with a line of its own for the table, each entry and
/// each value of a list, in their order from 1, as a file that writes each
/// on a line of its own gives.
#[must_use]
pub fn lined(table: &Table) -> Table {
    fn table_at(line: &mut u32, table: &mut Table) {
        table.line = *line;
        for entry in &mut table.entries {
            *line += 1;
            entry.line = *line;
            value_at(line, &mut entry.value);
        }
    }
    fn value_at(line: &mut u32, value: &mut Value) {
        match value {
            Value::List(items) => {
                for (at, item) in items {
                    *line += 1;
                    *at = *line;
                    value_at(line, item);
                }
            }
            Value::Table(table) => table_at(line, table),
            Value::Text(_) | Value::Whole(_) | Value::Boolean(_) | Value::Other => {}
        }
    }
    let mut table = table.clone();
    table_at(&mut 1, &mut table);
    table
}

/// Returns a document that declares none to three rules, each a forbid or
/// an acyclic rule that `implementation` judges, drawn on `graph` as
/// [`rule`] draws one and written as a table, the first drawn that a table
/// can declare; it declines one default rule once in four, and states its
/// version once in three, as 0 or as 1.
#[must_use]
pub fn document(random: &mut Random, implementation: &dyn Implementation, graph: &Graph) -> Table {
    let mut tables: [(&str, Vec<(u32, Value)>); 2] = [("forbid", vec![]), ("acyclic", vec![])];
    for number in 0..random.below(4) {
        let drawn = (0..TRIES).find_map(|_| {
            let drawn = judged(random, implementation, |random| rule(random, graph));
            written(random, &drawn, number)
        });
        if let Some((name, table)) = drawn {
            for (of, items) in &mut tables {
                if *of == name {
                    items.push((0, Value::Table(table.clone())));
                }
            }
        }
    }
    let mut entries = Vec::new();
    if random.one_in(3) {
        let version = i64::from(random.one_in(2));
        entries.push(entry("format_version", Value::Whole(version)));
    }
    if random.one_in(4) {
        let ids = ["ordy/no-cycle-at-import", "ordy/no-missing-import"];
        let id = random.pick(&ids).copied().unwrap_or_default();
        let ids = Value::List(vec![(0, Value::text(id))]);
        entries.push(entry("decline", ids));
    }
    let held = tables.into_iter().filter(|(_, items)| !items.is_empty());
    entries.extend(held.map(|(name, items)| entry(name, Value::List(items))));
    lined(&Table { line: 1, entries })
}

/// Returns `rule`, the `number`th of a document, as the table that declares
/// it, and the name of that table; none where it is a bound, has members of
/// units, or holds a set that no text writes.
fn written(random: &mut Random, rule: &Rule, number: usize) -> Option<(&'static str, Table)> {
    let set = |set: &Selector| canonical(set);
    let mut entries = vec![entry("id", Value::text(&format!("rule-{number}")))];
    let name = match &rule.form {
        Form::Forbid {
            subject,
            to,
            forbids,
            avoiding,
            ..
        } if subject.grain == Grain::Files => {
            entries.push(entry("from", listed(random, &subject.set)?));
            entries.push(entry("to", listed(random, to)?));
            if let Some(avoided) = avoiding {
                entries.push(entry("avoiding", Value::Text(set(avoided)?)));
            }
            if *forbids == Forbids::Naming {
                entries.push(entry("direct", Value::Boolean(true)));
            }
            "forbid"
        }
        Form::Acyclic { subject, avoiding } if subject.grain == Grain::Files => {
            entries.push(entry("members", listed(random, &subject.set)?));
            if let Some(avoided) = avoiding {
                entries.push(entry("avoiding", Value::Text(set(avoided)?)));
            }
            "acyclic"
        }
        Form::Forbid { .. } | Form::Acyclic { .. } | Form::Bound { .. } => return None,
    };
    let unsaid = if entries.iter().any(|entry| entry.key == "direct") {
        Point::Mentioned
    } else {
        Point::Loaded
    };
    entries.extend(point(rule.followed.up_to, unsaid).map(|at| entry("when", Value::text(at))));
    let labels: Vec<(u32, Value)> = [IMPORT_STATEMENT, "parent package"]
        .into_iter()
        .filter(|label| {
            let named = rule.followed.mechanisms.as_ref();
            named.is_some_and(|named| named.contains(*label))
        })
        .map(|label| (0, Value::text(label)))
        .collect();
    if !labels.is_empty() {
        entries.push(entry("mechanisms", Value::List(labels)));
    }
    match &rule.universe {
        Universe::Sources => {}
        Universe::WithTests => entries.push(entry("tests", Value::Boolean(true))),
        Universe::Named(named) => {
            entries.push(entry("universe", Value::Text(set(&selector(named))?)));
        }
    }
    for (key, word) in [
        ("mode", ["hold", "report"]),
        ("possible", ["report", "hold"]),
    ] {
        let reports = entries
            .iter()
            .any(|entry| entry.key == "mode" && entry.value == Value::text("report"));
        if random.one_in(2) && !(reports && key == "possible") {
            let word = random.pick(&word).copied().unwrap_or_default();
            entries.push(entry(key, Value::text(word)));
        }
    }
    for key in ["why", "fix"] {
        if random.one_in(2) {
            entries.push(entry(key, Value::text("Its author says so.")));
        }
    }
    Some((name, Table { line: 1, entries }))
}

/// Returns the name of `point`, where a rule that counts it has to say it,
/// and none where the rule, which counts `unsaid` where it says nothing,
/// may say nothing (12.3 of `docs/spec/rules.md`).
fn point(point: Point, unsaid: Point) -> Option<&'static str> {
    (point != unsaid).then_some(match point {
        Point::AtImport => "at-import",
        Point::Loaded => "loaded",
        Point::Mentioned => "mentioned",
    })
}

/// Returns the value that names `set`: its text, or, once in two where it is
/// a union, the list of its two parts' texts.
fn listed(random: &mut Random, set: &Selector) -> Option<Value> {
    if let Selector::Union(first, second) = set
        && random.one_in(2)
    {
        let part = |part: &Selector| Some((0, Value::Text(canonical(part)?)));
        return Some(Value::List(vec![part(first)?, part(second)?]));
    }
    canonical(set).map(Value::Text)
}

/// Returns the selector that `plain` names a universe by.
fn selector(plain: &Plain) -> Selector {
    match plain {
        Plain::Paths(paths) => Selector::Paths(paths.clone()),
        Plain::Unit(name) => Selector::Unit(name.clone()),
        Plain::Kind(kind) => Selector::Kind(*kind),
        Plain::Union(one, other) => Selector::union(selector(one), selector(other)),
        Plain::Intersection(one, other) => Selector::intersection(selector(one), selector(other)),
        Plain::Difference(one, other) => Selector::difference(selector(one), selector(other)),
        Plain::Units(part) => Selector::units_of(selector(part)),
        Plain::Files(part) => Selector::files_of(selector(part)),
    }
}

/// Returns `document` with the keys of each table, the rules, and the values
/// of each list in another order, each on the line of its new place.
#[must_use]
pub fn reordered(random: &mut Random, document: &Table) -> Table {
    fn table(random: &mut Random, given: &mut Table) {
        random.shuffle(&mut given.entries);
        for entry in &mut given.entries {
            if let Value::List(items) = &mut entry.value {
                random.shuffle(items);
                for (_, item) in items {
                    if let Value::Table(held) = item {
                        table(random, held);
                    }
                }
            }
        }
    }
    let mut document = document.clone();
    table(random, &mut document);
    lined(&document)
}

/// Returns `document` broken at one place, or, once in three, at two.
#[must_use]
pub fn misdeclared(random: &mut Random, document: &Table) -> Table {
    let mut document = document.clone();
    for _ in 0..if random.one_in(3) { 2 } else { 1 } {
        broken_once(random, &mut document);
    }
    lined(&document)
}

/// Breaks `document` at one of its tables, its top or one of its rules:
/// takes an entry out; renames one; gives one a value of another shape, or
/// one that its key may not take; or states a key again in a way that the
/// table's others refuse.
fn broken_once(random: &mut Random, document: &mut Table) {
    let mut tables: Vec<&mut Table> = Vec::new();
    let top = random.one_in(3);
    if top {
        tables.push(document);
    } else {
        for entry in &mut document.entries {
            if let Value::List(items) = &mut entry.value {
                let held = items.iter_mut().filter_map(|(_, item)| match item {
                    Value::Table(table) => Some(table),
                    Value::Text(_)
                    | Value::Whole(_)
                    | Value::Boolean(_)
                    | Value::List(_)
                    | Value::Other => None,
                });
                tables.extend(held);
            }
        }
    }
    let at = random.below(tables.len());
    let Some(table) = tables.into_iter().nth(at) else {
        return;
    };
    let place = random.below(table.entries.len());
    match random.below(4) {
        0 if place < table.entries.len() => {
            table.entries.remove(place);
        }
        1 => {
            let keys = ["form", "too", "unit", "modes", "exceptions", "x"];
            let key = random.pick(&keys).copied().unwrap_or_default();
            if let Some(entry) = table.entries.get_mut(place) {
                key.clone_into(&mut entry.key);
            }
        }
        2 => {
            let value = other(random);
            if let Some(entry) = table.entries.get_mut(place) {
                entry.value = value;
            }
        }
        _ => {
            let keys = if top { of_top() } else { of_rule() };
            let (key, value) = stated(random, &keys);
            table.entries.retain(|entry| entry.key != key);
            table.entries.push(entry(key, value));
        }
    }
}

/// Returns a value that most keys refuse: of another shape, empty, or a word
/// that none takes.
fn other(random: &mut Random) -> Value {
    match random.below(8) {
        0 => Value::Whole(1),
        1 => Value::Boolean(false),
        2 => Value::Other,
        3 => Value::List(Vec::new()),
        4 => Value::text(""),
        5 => Value::List(vec![(0, Value::text("nothing (")), (0, Value::Whole(2))]),
        6 => Value::Table(Table::default()),
        _ => Value::text("hold ("),
    }
}

/// A key with a value.
type Stated = (&'static str, Value);

/// Returns keys of the configuration's top, each with a value that the key
/// may hold and that this version may refuse.
fn of_top() -> Vec<Stated> {
    vec![
        ("format_version", Value::Whole(2)),
        ("decline", Value::List(vec![(0, Value::text("rule-0"))])),
        ("decline", Value::List(Vec::new())),
    ]
}

/// Returns keys of a rule, each with a value that the key may hold and that
/// this version or the rule's other keys may refuse.
fn of_rule() -> Vec<Stated> {
    vec![
        ("id", Value::text("rule-0")),
        ("id", Value::text("rule/1")),
        ("id", Value::text("-rule")),
        ("id", Value::text("layers")),
        ("universe", Value::text("reach(m0.py)")),
        ("universe", Value::text("ext:httpx")),
        ("universe", Value::text("kind:test")),
        ("tests", Value::Boolean(true)),
        ("mode", Value::text("report")),
        ("possible", Value::text("hold")),
        ("when", Value::text("later")),
        ("mechanisms", Value::List(vec![(0, Value::text("magic"))])),
        ("why", Value::text("")),
    ]
}

/// Returns one of `keys`.
fn stated(random: &mut Random, keys: &[Stated]) -> Stated {
    random
        .pick(keys)
        .cloned()
        .unwrap_or(("format_version", Value::Whole(2)))
}
