// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the text of a configuration alone shows to be wrong: every fault, by each statement of section 5 of `docs/spec/documents.md` asked of every table and every key.

use std::collections::BTreeSet;

use crate::rules::Plain;
use crate::selector::{self, Selector};

use super::document::{Entry, Table, Value};
use super::keys::{Holds, KEYS, TOP};
use super::keys::{LOCAL, ROOT_ALONE};

/// A fault of a configuration, at its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fault {
    /// The line at which it stands.
    pub line: u32,
    /// What it is.
    pub wrong: Wrong,
}

/// What a fault of a configuration is, one for each row of section 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Wrong {
    /// A key that its table does not hold.
    UnknownKey,
    /// A value of another shape than its key's.
    Shape,
    /// A table that lacks a key that it must hold.
    Lacks,
    /// An id that is no id.
    Id,
    /// An id that a later version gives.
    Reserved,
    /// An id that an earlier rule has.
    SameId,
    /// A text that writes no selector.
    Selector,
    /// A list, or a text, that holds nothing where it must hold something.
    Empty,
    /// A universe that follows edges or names no file.
    Universe,
    /// A rule with both `tests` and `universe`.
    TwoUniverses,
    /// A text that is none of those that its key takes.
    Unknown,
    /// A rule that reports certain breaches and holds possible ones.
    PossibleUnderReport,
    /// Another version of the format.
    Version,
    /// A match that writes no path.
    Match,
    /// A unit's name with more `*` than its match, or an empty part.
    Name,
    /// A layer, or a path that needs no layer, that is no path inside its
    /// unit.
    Layer,
    /// A text of a `to` of `publishes` that names no unit and no folder.
    Consumer,
    /// A layer, or a level's name, written twice.
    Twice,
    /// A limit of exceptions below 0.
    Limit,
    /// A template's name that is no one part of lower-case letters, digits
    /// and `-`.
    TemplateName,
    /// A `template` that names no template.
    NoTemplate,
    /// A template that no `[[units]]` applies.
    Unapplied,
    /// `layers` that a `[[units]]` and its template both state.
    Replaces,
    /// A key of a `[[units]]` that loosens its template's, stated or by
    /// default.
    Loosens,
    /// A key of the top that a local file holds, which stands in the root
    /// alone.
    RootAlone,
    /// An end of an exception or an accept named by a set that follows
    /// edges, names the member in hand, or, of its first end, names an
    /// external package or a missing name.
    Ends,
    /// An exception that marks itself: it is design by being one, and
    /// debt is an accept's.
    Marked,
}

/// Returns the fault for which a configuration whose faults are `found` is
/// refused: its first unknown key, by line, since every key is closed
/// before any value is read; else its fault of the first line.
#[must_use]
pub fn refusing(found: &BTreeSet<Fault>) -> Option<Fault> {
    let unknown = found.iter().find(|fault| fault.wrong == Wrong::UnknownKey);
    unknown.or_else(|| found.first()).copied()
}

/// The ids that a later version gives to rules of its own.
const RESERVED: [&str; 4] = ["reads", "publishes", "layers", "levels"];

/// Returns every fault of `document`, a configuration's top.
pub(super) fn faults(document: &Table) -> BTreeSet<Fault> {
    let mut tables = vec![(TOP, document)];
    for name in ["forbid", "acyclic", "units", "exceptions", "accept"] {
        tables.extend(document.tables(name).into_iter().map(|rule| (name, rule)));
    }
    let templates = super::templates::declared(document);
    for (_, template, _) in &templates {
        tables.push(("template", template));
        for name in ["forbid", "acyclic"] {
            let forms = template.tables(name).into_iter();
            let named = if name == "forbid" {
                "template.forbid"
            } else {
                "template.acyclic"
            };
            tables.extend(forms.map(|form| (named, form)));
        }
    }
    let mut found: BTreeSet<Fault> = tables
        .iter()
        .flat_map(|(name, table)| of_table(name, table))
        .collect();
    found.extend(same_ids(
        &tables
            .iter()
            .filter(|(name, _)| !name.starts_with("template"))
            .copied()
            .collect::<Vec<_>>(),
    ));
    for (_, template, _) in &templates {
        let forms: Vec<(&str, &Table)> = ["forbid", "acyclic"]
            .into_iter()
            .flat_map(|name| {
                template
                    .tables(name)
                    .into_iter()
                    .map(move |form| (name, form))
            })
            .collect();
        found.extend(same_ids(&forms));
    }
    let units = document.tables("units").into_iter();
    found.extend(units.flat_map(|units| super::units::faults(units, &super::units::homes(units))));
    found.extend(super::templates::faults(document, &templates));
    found.extend(super::aside::faults(document, ""));
    found
}

/// Returns every fault of `document`, the top of a local file in `folder`:
/// those of its keys, each of a rule read as a template's is from its
/// folder, two rules of one id, and its texts of `reads` and `publishes`
/// read from its folder (section 8 of the documents page).
pub(super) fn of_local(document: &Table, folder: &str) -> BTreeSet<Fault> {
    let homes = [folder.to_owned()];
    let mut found: BTreeSet<Fault> = of_table(LOCAL, document).into_iter().collect();
    let mut forms = Vec::new();
    for (key, name) in [("forbid", "local.forbid"), ("acyclic", "local.acyclic")] {
        for form in document.tables(key) {
            found.extend(of_table(name, form));
            found.extend(super::templates::relative(form, &homes));
            forms.push((key, form));
        }
    }
    found.extend(same_ids(&forms));
    for name in ["exceptions", "accept"] {
        found.extend(
            document
                .tables(name)
                .into_iter()
                .flat_map(|table| of_table(name, table)),
        );
    }
    found.extend(super::aside::faults(document, folder));
    found.extend(super::units::keyed(document, &homes));
    found
}

/// Returns the faults of `table`, a table named `name`.
fn of_table(name: &str, table: &Table) -> Vec<Fault> {
    let at = |line, wrong| Fault { line, wrong };
    let mut found = Vec::new();
    for entry in &table.entries {
        let key = KEYS
            .iter()
            .find(|(of, key, ..)| *of == name && *key == entry.key);
        match key {
            Some((_, _, _, holds)) => found.extend(of_value(entry, *holds)),
            None if name == LOCAL && ROOT_ALONE.contains(&entry.key.as_str()) => {
                found.push(at(entry.line, Wrong::RootAlone));
            }
            None => found.push(at(entry.line, Wrong::UnknownKey)),
        }
    }
    let lacking = KEYS
        .iter()
        .filter(|(of, key, must, _)| *of == name && *must && table.entry(key).is_none());
    found.extend(lacking.map(|_| at(table.line, Wrong::Lacks)));
    if let (Some(tests), Some(universe)) = (table.entry("tests"), table.entry("universe")) {
        found.push(at(tests.line.max(universe.line), Wrong::TwoUniverses));
    }
    if let Some(possible) = table.entry("possible")
        && table.text("possible") == Some("hold")
        && table.text("mode") == Some("report")
    {
        found.push(at(possible.line, Wrong::PossibleUnderReport));
    }
    found
}

/// Returns the faults of the value of `entry`, whose key `holds` so, and of
/// a table that it holds.
fn of_value(entry: &Entry, holds: Holds) -> Vec<Fault> {
    let at = |wrong| Fault {
        line: entry.line,
        wrong,
    };
    let mut found: Vec<Fault> = Vec::new();
    if holds == Holds::Elsewhere {
        return found;
    }
    let wrong = wrong_of(entry, holds, &mut found);
    found.extend(wrong.map(at));
    found.extend(of_items(&entry.value, holds));
    if found.is_empty() && holds == Holds::Universe && universe(&entry.value).is_none() {
        found.push(at(Wrong::Universe));
    }
    found
}

/// Returns what is wrong with the value of `entry`, whose key `holds` so,
/// adding to `found` the faults of a table that it holds.
fn wrong_of(entry: &Entry, holds: Holds, found: &mut Vec<Fault>) -> Option<Wrong> {
    match (holds, &entry.value) {
        (Holds::Marked, _) => Some(Wrong::Marked),
        (Holds::Limit, Value::Whole(..0)) => Some(Wrong::Limit),
        (Holds::Table(name), Value::Table(table)) => {
            found.extend(of_table(name, table));
            None
        }
        (Holds::Exhaustive, Value::Table(table)) => {
            found.extend(of_table("units.exhaustive", table));
            None
        }
        (Holds::Elsewhere, _)
        | (Holds::Version, Value::Whole(0 | 1))
        | (Holds::Templates, Value::Table(_))
        | (Holds::Limit, Value::Whole(_))
        | (Holds::Flag | Holds::Exhaustive, Value::Boolean(_))
        | (Holds::EachOf(_, true), Value::List(_)) => None,
        (Holds::Version, Value::Whole(_)) => Some(Wrong::Version),
        (
            Holds::Words
            | Holds::Set
            | Holds::Universe
            | Holds::Paths
            | Holds::Published
            | Holds::Relative,
            Value::Text(text),
        ) if text.is_empty() => Some(Wrong::Empty),
        (Holds::Id, Value::Text(text)) => of_id(text),
        (Holds::OneOf(takes), Value::Text(text)) => {
            (!takes.contains(&text.as_str())).then_some(Wrong::Unknown)
        }
        (Holds::Set | Holds::Universe, Value::Text(text)) => of_set(text),
        (
            Holds::EachOf(_, false)
            | Holds::Set
            | Holds::Universe
            | Holds::Paths
            | Holds::Levels
            | Holds::Published
            | Holds::Relative,
            Value::List(items),
        ) if items.is_empty() => Some(Wrong::Empty),
        (Holds::Words | Holds::Paths | Holds::Published | Holds::Relative, Value::Text(_))
        | (
            Holds::EachOf(..)
            | Holds::Set
            | Holds::Universe
            | Holds::Tables
            | Holds::Paths
            | Holds::Levels
            | Holds::Published
            | Holds::Relative,
            Value::List(_),
        ) => None,
        (
            Holds::Version
            | Holds::Flag
            | Holds::Words
            | Holds::Id
            | Holds::OneOf(_)
            | Holds::EachOf(..)
            | Holds::Set
            | Holds::Universe
            | Holds::Tables
            | Holds::Paths
            | Holds::Table(_)
            | Holds::Levels
            | Holds::Exhaustive
            | Holds::Published
            | Holds::Templates
            | Holds::Limit
            | Holds::Relative,
            _,
        ) => Some(Wrong::Shape),
    }
}

/// Returns the faults of the items of `value`, the value of a key that
/// `holds` so, where it is a list: of each item, and of each level's table
/// or peers.
fn of_items(value: &Value, holds: Holds) -> Vec<Fault> {
    let Value::List(items) = value else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (line, item) in items {
        found.extend(of_item(item, holds).map(|wrong| Fault { line: *line, wrong }));
        match (holds, item) {
            (Holds::Levels, Value::Table(level)) => found.extend(of_table("units.level", level)),
            (Holds::Published, Value::Table(entry)) => {
                found.extend(of_table("units.publishes", entry));
            }
            (Holds::Levels, Value::List(peers)) => {
                let shaped = peers
                    .iter()
                    .filter(|(_, peer)| !matches!(peer, Value::Text(_)));
                found.extend(shaped.map(|(line, _)| Fault {
                    line: *line,
                    wrong: Wrong::Shape,
                }));
            }
            _ => {}
        }
    }
    found
}

/// Returns what is wrong with `item`, a value of the list of a key that
/// `holds` so.
fn of_item(item: &Value, holds: Holds) -> Option<Wrong> {
    match (holds, item) {
        (Holds::EachOf(takes, _), Value::Text(text)) => {
            (!takes.contains(&text.as_str())).then_some(Wrong::Unknown)
        }
        (Holds::Set | Holds::Universe, Value::Text(text)) => of_set(text),
        (Holds::Paths | Holds::Published, Value::Text(text)) => {
            text.is_empty().then_some(Wrong::Empty)
        }
        (Holds::Tables | Holds::Published, Value::Table(_))
        | (Holds::Levels, Value::Text(_) | Value::Table(_) | Value::List(_))
        | (Holds::Relative, Value::Text(_))
        | (
            Holds::Version
            | Holds::Flag
            | Holds::Words
            | Holds::Id
            | Holds::OneOf(_)
            | Holds::Elsewhere
            | Holds::Marked
            | Holds::Table(_)
            | Holds::Exhaustive
            | Holds::Templates
            | Holds::Limit,
            _,
        ) => None,
        (
            Holds::EachOf(..)
            | Holds::Set
            | Holds::Universe
            | Holds::Tables
            | Holds::Paths
            | Holds::Levels
            | Holds::Published
            | Holds::Relative,
            _,
        ) => Some(Wrong::Shape),
    }
}

/// Returns what is wrong with `text` as a selector, its paths read from the
/// top.
fn of_set(text: &str) -> Option<Wrong> {
    selector::read(text, "").err().map(|_| Wrong::Selector)
}

/// Returns what is wrong with `id` as a rule's id: one part of lower-case
/// letters, digits and `-`, whose first is none of the last, and none of
/// those kept for a later version.
fn of_id(id: &str) -> Option<Wrong> {
    let part = |letter: char| "abcdefghijklmnopqrstuvwxyz0123456789-".contains(letter);
    if id.is_empty() || id.starts_with('-') || !id.chars().all(part) {
        return Some(Wrong::Id);
    }
    RESERVED.contains(&id).then_some(Wrong::Reserved)
}

/// Returns the set that `value`, a selector's text or a list of them,
/// names: their union, in their order.
pub(super) fn set(value: &Value) -> Option<Selector> {
    let texts = match value {
        Value::Text(text) => vec![text.as_str()],
        Value::List(items) => items
            .iter()
            .map(|(_, item)| match item {
                Value::Text(text) => Some(text.as_str()),
                Value::Whole(_)
                | Value::Boolean(_)
                | Value::List(_)
                | Value::Table(_)
                | Value::Other => None,
            })
            .collect::<Option<_>>()?,
        Value::Whole(_) | Value::Boolean(_) | Value::Table(_) | Value::Other => return None,
    };
    let sets: Vec<Selector> = texts
        .into_iter()
        .map(|text| selector::read(text, "").ok())
        .collect::<Option<_>>()?;
    sets.into_iter().reduce(Selector::union)
}

/// Returns the universe that `value` names.
pub(super) fn universe(value: &Value) -> Option<Plain> {
    Plain::of(&set(value)?)
}

/// Returns the fault of each rule of `tables` whose id a rule of an earlier
/// line has.
fn same_ids(tables: &[(&str, &Table)]) -> Vec<Fault> {
    let ids = || {
        tables
            .iter()
            .filter(|(name, _)| *name != TOP)
            .filter_map(|(_, table)| Some((table.line, table.entry("id")?, table.text("id")?)))
    };
    ids()
        .filter(|(line, _, id)| ids().any(|(first, _, other)| first < *line && other == *id))
        .map(|(_, entry, _)| Fault {
            line: entry.line,
            wrong: Wrong::SameId,
        })
        .collect()
}
