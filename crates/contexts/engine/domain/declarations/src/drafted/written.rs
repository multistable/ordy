// SPDX-License-Identifier: MIT OR Apache-2.0
//! A draft written as the document that declares it: a `[[units]]` for each unit, and the text of each grant (3.1 to 3.4 of `docs/spec/init.md`).

use std::collections::BTreeSet;

use graph::Selector;
use rules::{Drafted, Needed};

use crate::document::{Entry, Table, Value};

/// Returns the entry of `key` that holds `value`, at no line of a file.
fn entry(key: &str, value: Value) -> Entry {
    Entry {
        key: key.to_owned(),
        line: 0,
        value,
    }
}

/// Returns `texts` as a list, in their order.
fn texts(texts: BTreeSet<String>) -> Value {
    Value::List(
        texts
            .into_iter()
            .map(|text| (0, Value::Text(text)))
            .collect(),
    )
}

/// Returns the text of `needed` in a unit's `reads` (3.2).
fn needed(needed: &Needed) -> String {
    match needed {
        Needed::Unit(name) => Selector::written_unit(name),
        Needed::File(path) => Selector::written_path(path),
    }
}

/// Returns the text of `child`, a path that the unit at `unit` publishes, in
/// its `publishes`: as the unit's folder names it, or, of a path that is not
/// below that folder or that reads as a word of a selector, from the top
/// (3.3).
fn published(unit: &str, child: &str) -> String {
    child
        .strip_prefix(unit)
        .and_then(|below| below.strip_prefix('/'))
        .filter(|below| Selector::read(below, unit).is_ok_and(|read| read.path() == Some(child)))
        .map_or_else(|| Selector::written_path(child), str::to_owned)
}

/// Returns the document that declares `units`, a draft: a `[[units]]` for
/// each, in their order, with its `match`, its `name` where the last part of
/// its path is not its name, and its `reads` and its `publishes` where they
/// hold something; nothing where there is no unit.
#[must_use]
pub fn drafted(units: &[Drafted]) -> Table {
    let table = |unit: &Drafted| {
        let matched = Selector::written_path(&unit.path);
        let mut entries = vec![entry("match", Value::Text(matched))];
        if unit.path.rsplit('/').next() != Some(unit.name.as_str()) {
            entries.push(entry("name", Value::Text(unit.name.clone())));
        }
        let reads = unit.reads.iter().map(needed).collect();
        let publishes = unit.publishes.iter();
        let publishes = publishes
            .map(|child| published(&unit.path, child))
            .collect();
        for (key, granted) in [("reads", reads), ("publishes", publishes)] {
            if !BTreeSet::is_empty(&granted) {
                entries.push(entry(key, texts(granted)));
            }
        }
        (0, Value::Table(Table { line: 0, entries }))
    };
    let tables: Vec<(u32, Value)> = units.iter().map(table).collect();
    Table {
        line: 0,
        entries: if tables.is_empty() {
            Vec::new()
        } else {
            vec![entry("units", Value::List(tables))]
        },
    }
}
