// SPDX-License-Identifier: MIT OR Apache-2.0
//! Rules of units held to their units read the files of each unit of the graph once, and ask once a unit which units it holds, whatever the number of the rules.

use graph::{Atoms, Builder, FileId, Forest, Graph, Head, Kind};

use super::{UNITS_READ, Within, within};
use crate::document::{Entry, Table, Value};
use crate::read::read;

/// The two units that rules speak for, each with the first letter of the
/// names of the packages that it holds.
const UNITS: [(&str, char); 2] = [("sales", 'p'), ("billing", 'q')];

/// How many packages each of [`UNITS`] holds, each a unit, and how many
/// rules speak for each.
const EACH: usize = 10;

/// Returns the entry `key`, at line `line`, holding the text `text`.
fn text(key: &str, line: u32, text: &str) -> Entry {
    Entry {
        key: key.to_owned(),
        line,
        value: Value::Text(text.to_owned()),
    }
}

/// Returns how many times the rules held to their units on this thread
/// read a unit's files, from the graph or from what they read there, and
/// starts the count again.
fn units_read() -> usize {
    UNITS_READ.with(std::cell::Cell::take)
}

/// Many rules of units that speak for two units read the files of each unit of the graph once between them, and ask once a unit which of those units it holds, and not once a rule.
///
/// Scenario: the units `sales` and `billing` each hold 10 packages, each a unit of one file, `p00` to `p09` and `q00` to `q09`; ten acyclic rules whose members are `unit:p*` speak for `sales`, and ten whose members are `unit:q*` for `billing`.
///
/// Expected behavior:
/// - each of the twenty is held to its unit;
/// - a unit's files are read 68 times at most: of `sales` and of `billing` once each from the graph, of each of the 22 units of the graph once from the graph, and once more for each of the two to ask whether it holds them. Reading the graph's units again for each of the two would read them 90 times; asking again for each rule which units its unit holds, 464 times; and both, 882.
#[test]
fn rules_of_units_that_speak_for_two_units_read_each_units_files_once() {
    let packages = UNITS.iter().flat_map(|(unit, letter)| {
        (0..EACH).map(move |at| {
            (
                format!("{letter}{at:02}"),
                format!("{unit}/{letter}{at:02}/order.py"),
            )
        })
    });
    let packages: Vec<(String, String)> = packages.collect();
    let mut builder = Builder::default();
    for (_, path) in &packages {
        builder.file(path, Kind::Source);
    }
    let snapshot = builder.freeze().unwrap();
    let frozen: Graph<'_, Head> = Graph::of(&snapshot);
    let file = |path: &str| frozen.file(path).unwrap();
    let units = packages
        .iter()
        .map(|(name, path)| (name.clone(), vec![file(path)]));
    let wholes = UNITS.iter().map(|(unit, _)| {
        let inside = packages.iter().filter(|(_, path)| path.starts_with(unit));
        let files: Vec<FileId<Head>> = inside.map(|(_, path)| file(path)).collect();
        ((*unit).to_owned(), files)
    });
    let forest = Forest::of(&frozen, units.chain(wholes)).unwrap();
    let given = frozen.with_units(&forest);
    let rules = UNITS.iter().enumerate().flat_map(|(of, (_, letter))| {
        (0..EACH).map(move |at| {
            let line = u32::try_from(3 * (of * EACH + at) + 1).unwrap();
            let entries = vec![
                text("id", line, &format!("{letter}{at}")),
                text("members", line + 1, &format!("unit:{letter}*")),
            ];
            (line, Value::Table(Table { line, entries }))
        })
    });
    let document = Table {
        line: 1,
        entries: vec![Entry {
            key: "acyclic".to_owned(),
            line: 1,
            value: Value::List(rules.collect()),
        }],
    };
    let declared = read(&document, "ordy.toml").unwrap().rules;
    let scoped: Vec<Within> = declared
        .iter()
        .map(|rule| {
            let letter = rule.rule.id.chars().next();
            let unit = UNITS.iter().find(|(_, of)| Some(*of) == letter);
            Within {
                rule: rule.rule.id.clone(),
                unit: unit.map_or("", |(unit, _)| *unit).to_owned(),
                given: None,
            }
        })
        .collect();
    let _ = units_read();

    let held = within(&Atoms::of(&given), &scoped, &declared);

    assert_eq!(held.narrowed.len(), 2 * EACH);
    assert!(units_read() <= 2 + 22 + 2 * 22);
}
