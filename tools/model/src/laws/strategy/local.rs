// SPDX-License-Identifier: MIT OR Apache-2.0
//! Local files drawn for a head of [`paths`](super::paths): each an `ordy.toml` in a folder that a drawn match may make a unit of, or no unit's, with grants and rules written from its folder.

use crate::declarations::{Table, Value};

use super::super::random::Random;
use super::documents::lined;
use super::matched::{one, some, table, text};
use super::templated::given;

/// The folders of which [`locals`] draws some: units of the drawn matches,
/// their layers, a folder that no match names, one that the head lacks,
/// and the top's own `src`.
const FOLDERS: [&str; 9] = [
    "src/shop",
    "src/sales",
    "src/shop/domain",
    "src/sales/domain",
    "src/kernel",
    "lib/b",
    "src",
    "nowhere",
    "tests",
];

/// Returns none to two local files, each by its path and its document,
/// lined, in the order of their paths: its `reads` and `publishes` once in
/// two each, an entry with a `to` among them now and then, and up to two
/// rules, each as a template's is drawn, with no limit of exceptions but
/// once in a while. Once in a while it holds a key that stands in the root
/// alone, a key that no table holds, or a version that no reader reads.
#[must_use]
pub fn locals(random: &mut Random) -> Vec<(String, Table)> {
    let mut drawn: Vec<(String, Table)> = Vec::new();
    for _ in 0..random.below(3) {
        let Some(folder) = random.pick(&FOLDERS).copied() else {
            continue;
        };
        let file = format!("{folder}/ordy.toml");
        if drawn.iter().any(|(held, _)| *held == file) {
            continue;
        }
        drawn.push((file, lined(&local(random))));
    }
    drawn.sort_by(|one, other| one.0.cmp(&other.0));
    drawn
}

/// Returns one local file's top, as [`locals`] draws it.
fn local(random: &mut Random) -> Table {
    let mut entries: Vec<(&str, Value)> = Vec::new();
    if random.one_in(2) {
        let reads = [
            "..",
            "../kernel",
            "domain",
            "//lib",
            "ghost",
            "../sales/api",
        ];
        let reads: Vec<Value> = reads.iter().map(|choice| text(choice)).collect();
        entries.push(("reads", some(random, &reads)));
    }
    if random.one_in(2) {
        let to = |texts: &[&str]| -> Value {
            let texts = texts.iter().map(|each| (0, text(each))).collect();
            Value::List(texts)
        };
        let entry = |path: &str, consumers: &[&str]| {
            Value::Table(table(vec![("path", text(path)), ("to", to(consumers))]))
        };
        let mut published = vec![
            text("api"),
            text("domain"),
            text("../sales/domain"),
            text("ghost"),
            text("."),
        ];
        if random.one_in(3) {
            published.push(entry("api", &["../sales"]));
            published.push(entry("../shop/api", &["../*"]));
        }
        let mut drawn = some(random, &published);
        if let Value::Text(_) = &drawn
            && random.one_in(2)
        {
            drawn = Value::List(vec![(0, drawn)]);
        }
        entries.push(("publishes", drawn));
    }
    let mut forbid = Vec::new();
    for place in 0..random.below(3) {
        forbid.push((0, Value::Table(unlimited(random, "forbid", place))));
    }
    if !forbid.is_empty() {
        entries.push(("forbid", Value::List(forbid)));
    }
    if random.one_in(4) {
        let acyclic = vec![(0, Value::Table(unlimited(random, "acyclic", 2)))];
        entries.push(("acyclic", Value::List(acyclic)));
    }
    if random.one_in(30) {
        entries.push(("decline", one(random, &["ordy/no-cycle-at-import"])));
    }
    if random.one_in(30) {
        entries.push(("units", Value::List(Vec::new())));
    }
    if random.one_in(30) {
        entries.push(("templates", Value::Table(table(Vec::new()))));
    }
    if random.one_in(30) {
        entries.push(("impact", Value::Table(table(Vec::new()))));
    }
    if random.one_in(30) {
        entries.push(("reeds", text("..")));
    }
    if random.one_in(40) {
        entries.push(("format_version", Value::Whole(1)));
    }
    table(entries)
}

/// Returns a rule of the table `form` drawn as a template's is, with no
/// limit of exceptions but once in ten.
fn unlimited(random: &mut Random, form: &str, place: usize) -> Table {
    let mut drawn = given(random, form, place);
    if !random.one_in(10) {
        drawn.entries.retain(|entry| entry.key != "exceptions");
    }
    drawn
}
