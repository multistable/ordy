// SPDX-License-Identifier: MIT OR Apache-2.0
//! The draft of `docs/spec/init.md`: the units of a codebase that declares none, with what each reads and publishes today, as the document that declares them; and the verdicts of the rules that a document's units make on a graph.

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::{Edge, File, Graph, IMPORT_STATEMENT, Kind, Unit};
use crate::rules::{Verdict, judge};
use crate::selector::{Selector, canonical, read as read_selector};

use super::document::{Entry, Table, Value};
use super::{read, resolve};

/// The module name of each file that has one (1.10 of `docs/spec/graph.md`).
pub type Modules = BTreeMap<File, String>;

/// Returns whether the unit at `unit` holds the file at `path` (13.2 of
/// `docs/spec/rules.md`).
fn holds(unit: &str, path: &str) -> bool {
    path.starts_with(&format!("{unit}/"))
        || path == format!("{unit}.py")
        || path == format!("{unit}.pyi")
}

/// Returns the places at which the file at `path`, whose module name is
/// `module`, stands in the package tree, one for each part of the name, the
/// root package first (2.1).
fn stands(path: &str, module: &str) -> Vec<String> {
    let own = path.strip_suffix(".py").or(path.strip_suffix(".pyi"));
    let own = own.unwrap_or(path);
    let own = own.strip_suffix("/__init__").unwrap_or(own);
    let parts: Vec<&str> = own.split('/').collect();
    let root = parts.len().saturating_sub(module.split('.').count());
    (root + 1..=parts.len())
        .filter_map(|end| Some(parts.get(..end)?.join("/")))
        .collect()
}

/// Returns the paths of the units: the first level of the package tree that
/// holds two or more, and none where a level that holds nothing comes first
/// (2.3, 2.4).
fn units(graph: &Graph, modules: &Modules) -> BTreeSet<String> {
    let tree: Vec<Vec<String>> = modules
        .iter()
        .filter(|(file, _)| graph.kind(file) == Kind::Source)
        .map(|(file, module)| stands(file, module))
        .collect();
    for depth in 0.. {
        let level: BTreeSet<String> = tree
            .iter()
            .filter_map(|places| places.get(depth).cloned())
            .collect();
        if level.len() != 1 {
            return level;
        }
    }
    BTreeSet::new()
}

/// Returns the last part of `path`.
fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Returns the name of the unit at `unit`, one of `units`: the last part of
/// its path, or, where another unit shares that part, its path (2.7).
fn named<'u>(unit: &'u str, units: &BTreeSet<String>) -> &'u str {
    let shared = units
        .iter()
        .filter(|other| last(other) == last(unit))
        .count();
    if shared > 1 { unit } else { last(unit) }
}

/// Returns the canonical form of `selector`, and nothing where none writes
/// it.
fn written(selector: &Selector) -> String {
    canonical(selector).unwrap_or_default()
}

/// Returns the canonical form of the path `path`.
fn at(path: &str) -> String {
    written(&Selector::Paths(vec![path.to_owned()]))
}

/// Returns what the unit at `unit` publishes so that another may name its
/// file at `path`: the child that holds it, as the unit's folder names it,
/// or, where that text reads as something else, from the top; and of a
/// module, its own file (3.3).
fn child(unit: &str, path: &str) -> String {
    let Some(below) = path.strip_prefix(&format!("{unit}/")) else {
        return at(path);
    };
    let child = below.split('/').next().unwrap_or(below);
    let whole = at(&format!("{unit}/{child}"));
    match read_selector(child, unit) {
        Ok(read) if written(&read) == whole => child.to_owned(),
        Ok(_) | Err(_) => whole,
    }
}

/// Returns the document that declares the draft of the codebase whose graph
/// is `graph`, its files' module names `modules`: a `[[units]]` for each
/// unit, in the order of their paths, and nothing where there is none.
#[must_use]
pub fn draft(graph: &Graph, modules: &Modules) -> Table {
    let units = units(graph, modules);
    let smallest = |path: &str| {
        let holding = units.iter().filter(|unit| holds(unit, path));
        holding.max_by_key(|unit| unit.len())
    };
    let source = |file: &File| graph.kind(file) == Kind::Source;
    let needed: Vec<&Edge> = graph
        .edges()
        .iter()
        .filter(|edge| edge.mechanism == IMPORT_STATEMENT)
        .filter(|edge| source(&edge.from) && source(&edge.to))
        .collect();
    let mut tables = Vec::new();
    for unit in &units {
        let reads = needed
            .iter()
            .filter(|edge| holds(unit, &edge.from) && !holds(unit, &edge.to))
            .map(|edge| match smallest(&edge.to) {
                Some(other) => written(&Selector::Unit(named(other, &units).to_owned())),
                None => at(&edge.to),
            });
        let publishes = needed
            .iter()
            .filter(|edge| !holds(unit, &edge.from) && holds(unit, &edge.to))
            .map(|edge| child(unit, &edge.to));
        let (reads, publishes): (BTreeSet<String>, BTreeSet<String>) =
            (reads.collect(), publishes.collect());
        let name = named(unit, &units);
        let mut entries = vec![entry("match", Value::Text(at(unit)))];
        if name != last(unit) {
            entries.push(entry("name", Value::text(name)));
        }
        for (key, granted) in [("reads", reads), ("publishes", publishes)] {
            if !granted.is_empty() {
                let texts = granted.into_iter().map(|text| (0, Value::Text(text)));
                entries.push(entry(key, Value::List(texts.collect())));
            }
        }
        tables.push((0, Value::Table(Table { line: 0, entries })));
    }
    let entries = if tables.is_empty() {
        Vec::new()
    } else {
        vec![entry("units", Value::List(tables))]
    };
    Table { line: 0, entries }
}

/// Returns the entry of `key` that holds `value`, at no line of a file.
fn entry(key: &str, value: Value) -> Entry {
    Entry {
        key: key.to_owned(),
        line: 0,
        value,
    }
}

/// Returns the verdict on `graph` of each rule that the units of `document`
/// make there, by its id; none where the document does not read, or a unit
/// of it, or a text, names nothing, or two units share a name. The units may
/// nest (4.2 of `docs/spec/graph.md`).
#[must_use]
pub fn verdicts(document: &Table, graph: &Graph) -> Option<BTreeMap<String, Verdict>> {
    let declared = read(document).ok()?;
    let mut paths = graph.files().to_vec();
    paths.sort();
    let made = resolve(&declared, &paths);
    if !made.found.is_empty() || !made.refused.is_empty() {
        return None;
    }
    let units = made.units.iter().map(|unit| Unit {
        name: unit.name.clone(),
        files: unit.files.clone(),
    });
    let united = Graph::unchecked(
        graph.files().to_vec(),
        graph.edges().to_vec(),
        units.collect(),
    );
    let united = united.with_tests(graph.tests().to_vec()).ok()?;
    made.rules
        .iter()
        .map(|made| {
            let judged = judge(&made.rule, &united).ok()?;
            Some((made.rule.id.clone(), judged.verdict))
        })
        .collect()
}
