// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `[[units]]`: what it declares, read from a table with no fault, and the faults that its text shows beyond those of its keys' shapes (section 3 and 5 of `docs/spec/documents.md`, section 13 of `docs/spec/rules.md`).

use crate::graph::Point;
use crate::selector;

use super::document::{Table, Value};
use super::faults::{Fault, Wrong};
use super::local::Beside;
use super::read::Mode;

/// One level of a unit's layers or of a match's levels: its members, by
/// their paths inside the unit or by their units' names, and whether they
/// may load each other: a text alone or a table's `open` may, peers in an
/// array may not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    /// The members, in the order written.
    pub members: Vec<String>,
    /// Whether they may load each other.
    pub open: bool,
}

/// What a `[[units]]` says of each kind of its structural rules, by the
/// keys of `why`, `fix` or `mechanisms`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Each<T> {
    /// Of `<unit>/reads`.
    pub reads: T,
    /// Of `<unit>/publishes`.
    pub publishes: T,
    /// Of each `<unit>/layers/<layer>`.
    pub layers: T,
    /// Of `<unit>/levels`.
    pub levels: T,
    /// Of a child that no layer declares.
    pub exhaustive: T,
}

/// What one `[[units]]` declares (13.1 to 13.8 of the rules page).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Units {
    /// The paths and globs that it matches, from the codebase's top.
    pub matched: Vec<String>,
    /// The pattern that names each unit, where it gives one.
    pub name: Option<String>,
    /// The layers of each unit, top first, by their paths inside it.
    pub layers: Vec<Level>,
    /// The levels of its units, top first, by their names.
    pub levels: Vec<Level>,
    /// The point of the rules of layers, where it states one.
    pub when_layers: Option<Point>,
    /// The point of the rule of levels, where it states one.
    pub when_levels: Option<Point>,
    /// The mechanisms that each kind of structural rule follows, none for
    /// every mechanism; never of `exhaustive`.
    pub mechanisms: Each<Vec<String>>,
    /// What each unit may name outside it, as written, read from the unit.
    pub reads: Vec<String>,
    /// What of each unit outsiders may name, as written, read from the unit.
    pub publishes: Vec<String>,
    /// What of each unit the units or folders of a `to` alone may name,
    /// each its path and its `to`, as written, read from the unit.
    pub publishes_to: Vec<(String, Vec<String>)>,
    /// Whether each unit is open.
    pub open: bool,
    /// The paths inside each unit that need no layer, where it is
    /// exhaustive.
    pub exhaustive: Option<Vec<String>>,
    /// What its rules do with their new breaches.
    pub mode: Mode,
    /// Why each kind of its rules holds.
    pub why: Each<Option<String>>,
    /// What to do with a breach of each.
    pub fix: Each<Option<String>>,
    /// The line at which it is declared.
    pub line: u32,
    /// The template that it applies, and what of its keys that template
    /// states.
    pub inherited: Option<Inherited>,
    /// Of one unit, the local file in its folder: where its grants stand
    /// among the unit's.
    pub beside: Option<Beside>,
}

/// The template that a `[[units]]` applies, and what of the units' keys it
/// states (14.2 of the rules page).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inherited {
    /// The template's name.
    pub name: String,
    /// The line of its name.
    pub line: u32,
    /// The matches of every `[[units]]` that applies it, each path from the
    /// top with `//`, sorted, each once, joined by `, `.
    pub code: String,
    /// The paths of those matches, in their order, each once.
    pub homes: Vec<String>,
    /// Whether the layers are the template's.
    pub layers: bool,
    /// Whether `exhaustive` is the template's.
    pub exhaustive: bool,
    /// How many of the first texts of `reads` are the template's.
    pub reads: usize,
    /// How many of the first texts of `publishes` are the template's.
    pub publishes: usize,
    /// How many of the first entries with a `to` are the template's.
    pub publishes_to: usize,
    /// What the rule of the match's levels does with its new breaches: by
    /// the table's own `mode` and `possible`.
    pub mode: Mode,
}

/// Returns the texts that `value` holds: its one text, or the texts of its
/// list, each with its line, `line` for a text alone; none empty.
fn texts(value: &Value, line: u32) -> Vec<(u32, &str)> {
    match value {
        Value::Text(text) => vec![(line, text.as_str())],
        Value::List(items) => items
            .iter()
            .filter_map(|(at, item)| match item {
                Value::Text(text) => Some((*at, text.as_str())),
                Value::Whole(_)
                | Value::Boolean(_)
                | Value::List(_)
                | Value::Table(_)
                | Value::Other => None,
            })
            .collect(),
        Value::Whole(_) | Value::Boolean(_) | Value::Table(_) | Value::Other => Vec::new(),
    }
    .into_iter()
    .filter(|(_, text)| !text.is_empty())
    .collect()
}

/// An entry of `publishes` with a `to`: its path, with its line; the texts
/// of its `to`, each with its line; and the line of its `to`.
type PublishedTo<'t> = ((u32, &'t str), Vec<(u32, &'t str)>, u32);

/// Returns the entries of the `publishes` of `table` that are tables: none
/// of one whose path is no text.
fn published_to(table: &Table) -> Vec<PublishedTo<'_>> {
    let Some(Value::List(items)) = table.entry("publishes").map(|entry| &entry.value) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|(_, item)| {
            let Value::Table(entry) = item else {
                return None;
            };
            let path = entry.entry("path")?;
            let Value::Text(text) = &path.value else {
                return None;
            };
            let to = entry.entry("to");
            let texts = to.map_or_else(Vec::new, |to| texts(&to.value, to.line));
            Some((
                (path.line, text.as_str()),
                texts,
                to.map_or(entry.line, |to| to.line),
            ))
        })
        .collect()
}

/// Returns `entry`, an entry of `publishes` with a `to`, as [`Units`]
/// holds it: its path and the texts of its `to`, with no line.
fn owned(((_, path), to, _): PublishedTo<'_>) -> (String, Vec<String>) {
    let to = to.into_iter().map(|(_, text)| text.to_owned());
    (path.to_owned(), to.collect())
}

/// Returns whether `text`, read from each of `homes`, writes the units or
/// folders that a `to` may name: a path or a glob whose last part is no
/// module's file, or a set of units.
fn consumers(text: &str, homes: &[String]) -> bool {
    homes.iter().all(|home| {
        selector::read(text, &shallowest(home)).is_ok_and(|set| {
            let file = |path: &str| {
                let ending = std::path::Path::new(path).extension();
                ending.is_some_and(|ending| {
                    ending.eq_ignore_ascii_case("py") || ending.eq_ignore_ascii_case("pyi")
                })
            };
            if let selector::Selector::Paths(paths) = &set
                && let [path] = paths.as_slice()
            {
                !file(path)
            } else {
                set.names_units()
            }
        })
    })
}

/// Returns the texts of `key` in `table`, as [`texts`] gives them.
pub(super) fn of_key<'t>(table: &'t Table, key: &str) -> Vec<(u32, &'t str)> {
    table
        .entry(key)
        .map_or_else(Vec::new, |entry| texts(&entry.value, entry.line))
}

/// Returns the path that `text`, a match, writes from the top: a path or a
/// glob, not the top's own; none where it writes no such path.
fn home(text: &str) -> Option<String> {
    let selector::Selector::Paths(paths) = selector::read(text, "").ok()? else {
        return None;
    };
    let [path] = paths.as_slice() else {
        return None;
    };
    (!path.is_empty()).then(|| path.clone())
}

/// Returns the paths that the match of `table` writes.
pub(super) fn homes(table: &Table) -> Vec<String> {
    of_key(table, "match")
        .into_iter()
        .filter_map(|(_, text)| home(text))
        .collect()
}

/// Returns the levels that `key` of `table` writes, each with the line of
/// its item: a text, an array of the texts of its peers, or a table's
/// `open`, where it holds an array or a text.
fn levels(table: &Table, key: &str) -> Vec<(u32, Level)> {
    let Some(Value::List(items)) = table.entry(key).map(|entry| &entry.value) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|(line, item)| {
            let level = match item {
                Value::Text(text) => Level {
                    members: vec![text.clone()],
                    open: true,
                },
                Value::List(peers) => Level {
                    members: peers
                        .iter()
                        .filter_map(|(_, peer)| match peer {
                            Value::Text(text) => Some(text.clone()),
                            Value::Whole(_)
                            | Value::Boolean(_)
                            | Value::List(_)
                            | Value::Table(_)
                            | Value::Other => None,
                        })
                        .collect(),
                    open: false,
                },
                Value::Table(held) => {
                    let open = held.entry("open")?;
                    if !matches!(open.value, Value::Text(_) | Value::List(_)) {
                        return None;
                    }
                    let members = texts(&open.value, open.line);
                    Level {
                        members: members
                            .into_iter()
                            .map(|(_, text)| text.to_owned())
                            .collect(),
                        open: true,
                    }
                }
                Value::Whole(_) | Value::Boolean(_) | Value::Other => return None,
            };
            Some((*line, level))
        })
        .collect()
}

/// Returns the folder of the shallowest unit that `home`, a path or a glob
/// of a match, may name: each part with a `*` stands for one part, and
/// `**` for none.
pub(super) fn shallowest(home: &str) -> String {
    home.split('/')
        .filter(|part| *part != "**")
        .map(|part| if part.contains('*') { "unit" } else { part })
        .collect::<Vec<_>>()
        .join("/")
}

/// Returns whether `path` is a path inside a unit: one part at least, none
/// empty, `.`, `..` or a glob.
fn inside(path: &str) -> bool {
    !path.is_empty()
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != ".." && !part.contains('*'))
}

/// Returns the faults of `table`, a `[[units]]` whose match's paths are
/// `homes`, that the shapes of its keys do not show (section 5 of the
/// documents page): a match that writes no path; a name with more `*` than
/// a path of the match, or with an empty part; and those of [`keyed`].
pub(super) fn faults(table: &Table, homes: &[String]) -> Vec<Fault> {
    let at = |line, wrong| Fault { line, wrong };
    let mut found = Vec::new();
    for (line, text) in of_key(table, "match") {
        if home(text).is_none() {
            found.push(at(line, Wrong::Match));
        }
    }
    if let Some(entry) = table.entry("name")
        && let Value::Text(name) = &entry.value
    {
        let stars = |text: &str| text.matches('*').count();
        let fewest = homes.iter().map(|home| stars(home)).min().unwrap_or(0);
        if stars(name) > fewest || name.split('/').any(str::is_empty) {
            found.push(at(entry.line, Wrong::Name));
        }
    }
    for (line, level) in levels(table, "levels") {
        if level.members.is_empty() || level.members.iter().any(String::is_empty) {
            found.push(at(line, Wrong::Empty));
        }
    }
    found.extend(twice(table, "levels"));
    found.extend(keyed(table, homes));
    found
}

/// Returns the faults of the members of the levels of `key` of `table`
/// that an earlier member writes, at the line of its level.
fn twice(table: &Table, key: &str) -> Vec<Fault> {
    let mut seen: Vec<String> = Vec::new();
    let mut found = Vec::new();
    for (line, level) in levels(table, key) {
        for member in level.members {
            if seen.contains(&member) {
                found.push(Fault {
                    line,
                    wrong: Wrong::Twice,
                });
            }
            seen.push(member);
        }
    }
    found
}

/// Returns the faults of `table`, a `[[units]]` or a template whose
/// units' matches' paths are `homes`, beyond its keys' shapes: a level of
/// layers with no member, or an empty one, a layer written twice; a layer,
/// or a path of an exhaustive unit's `except`, that is no path inside a
/// unit; and a path of `reads`, `publishes` or `except` that no path of the
/// matches can read.
pub(super) fn keyed(table: &Table, homes: &[String]) -> Vec<Fault> {
    let at = |line, wrong| Fault { line, wrong };
    let mut found = Vec::new();
    for (line, level) in levels(table, "layers") {
        if level.members.is_empty() || level.members.iter().any(String::is_empty) {
            found.push(at(line, Wrong::Empty));
        }
        let outside = level.members.iter().filter(|member| !inside(member));
        if let Some(entry) = table.entry("layers") {
            found.extend(outside.map(|_| at(entry.line, Wrong::Layer)));
        }
    }
    found.extend(twice(table, "layers"));
    let read_from = |line: u32, text: &str| {
        let refused = homes
            .iter()
            .any(|home| selector::read(text, &shallowest(home)).is_err());
        refused.then_some(at(line, Wrong::Selector))
    };
    for key in ["reads", "publishes"] {
        found.extend(
            of_key(table, key)
                .into_iter()
                .filter_map(|(line, text)| read_from(line, text)),
        );
    }
    for ((line, path), to, at_to) in published_to(table) {
        found.extend(read_from(line, path));
        for (line, text) in to {
            match read_from(line, text) {
                Some(fault) => found.push(fault),
                None if !consumers(text, homes) => found.push(at(at_to, Wrong::Consumer)),
                None => {}
            }
        }
    }
    if let Some(Value::Table(exhaustive)) = table.entry("exhaustive").map(|entry| &entry.value)
        && let Some(except) = exhaustive.entry("except")
    {
        for (line, text) in texts(&except.value, except.line) {
            match read_from(line, text) {
                Some(fault) => found.push(fault),
                None if !inside(text) => found.push(at(except.line, Wrong::Layer)),
                None => {}
            }
        }
    }
    found
}

/// Returns the paths inside each unit of `table`, a `[[units]]`, that need
/// no layer, where it is exhaustive: none for `true`, and its `except`.
fn exhaustive(table: &Table) -> Option<Vec<String>> {
    match table.entry("exhaustive").map(|entry| &entry.value) {
        Some(Value::Boolean(true)) => Some(Vec::new()),
        Some(Value::Table(held)) => Some(held.entry("except").map_or_else(Vec::new, |except| {
            let texts = texts(&except.value, except.line).into_iter();
            texts.map(|(_, text)| text.to_owned()).collect()
        })),
        Some(_) | None => None,
    }
}

/// Returns what `table`, a `[[units]]` whose text has no fault, declares.
pub(super) fn units(table: &Table) -> Units {
    let words = |key: &str| {
        let held = match table.entry(key).map(|entry| &entry.value) {
            Some(Value::Table(held)) => Some(held.clone()),
            Some(_) | None => None,
        };
        let said = |kind: &str| {
            held.as_ref()
                .and_then(|held| held.text(kind))
                .map(str::to_owned)
        };
        Each {
            reads: said("reads"),
            publishes: said("publishes"),
            layers: said("layers"),
            levels: said("levels"),
            exhaustive: said("exhaustive"),
        }
    };
    let nested = |key: &str| match table.entry(key).map(|entry| &entry.value) {
        Some(Value::Table(held)) => held.clone(),
        Some(_) | None => Table::default(),
    };
    let (when, mechanisms) = (nested("when"), nested("mechanisms"));
    let point = |kind: &str| match when.text(kind) {
        Some("at-import") => Some(Point::AtImport),
        Some("loaded") => Some(Point::Loaded),
        Some("mentioned") => Some(Point::Mentioned),
        Some(_) | None => None,
    };
    let labels = |kind: &str| -> Vec<String> {
        mechanisms
            .texts(kind)
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    let paths = |key: &str| -> Vec<String> {
        of_key(table, key)
            .into_iter()
            .map(|(_, text)| text.to_owned())
            .collect()
    };
    let level = |key: &str| {
        levels(table, key)
            .into_iter()
            .map(|(_, level)| level)
            .collect()
    };
    Units {
        matched: homes(table),
        name: table.text("name").map(str::to_owned),
        layers: level("layers"),
        levels: level("levels"),
        when_layers: point("layers"),
        when_levels: point("levels"),
        mechanisms: Each {
            reads: labels("reads"),
            publishes: labels("publishes"),
            layers: labels("layers"),
            levels: labels("levels"),
            exhaustive: Vec::new(),
        },
        reads: paths("reads"),
        publishes: paths("publishes"),
        publishes_to: published_to(table).into_iter().map(owned).collect(),
        open: table.says("open"),
        exhaustive: exhaustive(table),
        mode: match (table.text("mode"), table.text("possible")) {
            (Some("report"), _) => Mode::Report,
            (_, Some("hold")) => Mode::HoldPossible,
            (_, _) => Mode::Hold,
        },
        why: words("why"),
        fix: words("fix"),
        line: table.line,
        inherited: None,
        beside: None,
    }
}
