// SPDX-License-Identifier: MIT OR Apache-2.0
//! A document as a migration writes it: each table under its key, in the order of the page, and each entry at a line of its own, so that what reads it back tells where each stands.

use std::collections::BTreeMap;

use declarations::{Entry, Table, Value};

/// The tables of a document as it is written, by the place of their key
/// among the page's, each with its line.
type Tables = BTreeMap<usize, (&'static str, Vec<(u32, Value)>)>;

/// A document as it is written: its tables by key, each entry given the
/// next line.
#[derive(Default)]
pub(super) struct Writing {
    /// The next line.
    line: u32,
    /// The tables of each key, in the order of the page.
    tables: Tables,
}

/// The keys of a document's arrays of tables, in the order of the page.
const KEYS: [&str; 5] = ["forbid", "acyclic", "units", "exceptions", "accept"];

impl Writing {
    /// Returns the next line.
    fn next(&mut self) -> u32 {
        self.line += 1;
        self.line
    }

    /// Adds the table of `entries` under `key`, at the next line, and
    /// returns its line.
    pub(super) fn add(&mut self, key: &'static str, entries: Vec<(&'static str, Value)>) -> u32 {
        let line = self.next();
        let entries = entries
            .into_iter()
            .map(|(key, value)| Entry {
                key: key.to_owned(),
                line: self.next(),
                value,
            })
            .collect();
        let at = KEYS
            .iter()
            .position(|held| *held == key)
            .unwrap_or(KEYS.len());
        self.tables
            .entry(at)
            .or_insert((key, Vec::new()))
            .1
            .push((line, Value::Table(Table { line, entries })));
        line
    }

    /// Returns the document.
    pub(super) fn document(self) -> Table {
        let entries = self
            .tables
            .into_values()
            .map(|(key, tables)| Entry {
                key: key.to_owned(),
                line: tables.first().map_or(1, |(line, _)| *line),
                value: Value::List(tables),
            })
            .collect();
        Table { line: 1, entries }
    }
}
