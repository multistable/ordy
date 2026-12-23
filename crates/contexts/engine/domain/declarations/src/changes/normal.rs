// SPDX-License-Identifier: MIT OR Apache-2.0
//! A key's value in its normal form, which two rule files compare: no line, a table's keys in their order, each text of a set, a match, a grant or a path in its canonical form, and a list that is a set as the set that it is (3.12 of `docs/spec/check.md`).

use graph::Selector;

use crate::document::{Table, Value};
use crate::keys::{Holds, Keyed};

/// A value in its normal form.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Normal {
    /// A text: of a set, a match, a grant or a path, in its canonical form.
    Text(String),
    /// A whole number.
    Whole(i64),
    /// A boolean.
    Flag(bool),
    /// A list, in its order, or a set, in the order of its members.
    List(Vec<Normal>),
    /// A table, its keys in their order.
    Table(Vec<(String, Normal)>),
    /// A value of a shape that no key holds, by its shape's name.
    Other(&'static str),
}

/// Returns `text`, a text of a set, a match, a grant or a path, read from
/// the folder at `home`, in its canonical form, as an answer echoes it, or
/// as written where it does not read so from there: a grant's `..` that
/// climbs past the top, read from each unit's folder, is written as it is
/// on both sides.
pub(super) fn canonical(text: &str, home: &str) -> String {
    Selector::read(text, home).map_or_else(|_| text.to_owned(), |read| read.to_string())
}

/// Returns `value`, which a key holding `holds` holds in a table of a
/// file in the folder at `home`, in its normal form.
pub(super) fn normal(value: &Value, holds: Option<Holds>, home: &str) -> Normal {
    match (holds, value) {
        (Some(Holds::Texts), _) => set(value, |item| texts(item, home)),
        (Some(Holds::EachOf(_) | Holds::SomeOf(_)), _) => set(value, |item| plain(item, home)),
        (Some(Holds::Published(keyed)), _) => set(value, |item| match item {
            Value::Table(table) => table_of(table, Some(keyed), home),
            Value::Text(_)
            | Value::Whole(_)
            | Value::Boolean(_)
            | Value::List(_)
            | Value::Other(_) => texts(item, home),
        }),
        (Some(Holds::Levels(keyed)), Value::List(levels)) => Normal::List(
            levels
                .iter()
                .map(|(_, level)| match level {
                    Value::Table(table) => table_of(table, Some(keyed), home),
                    Value::Text(_)
                    | Value::Whole(_)
                    | Value::Boolean(_)
                    | Value::List(_)
                    | Value::Other(_) => set(level, |item| texts(item, home)),
                })
                .collect(),
        ),
        (
            Some(Holds::Table(keyed) | Holds::FlagOr(keyed) | Holds::Tables(keyed)),
            Value::Table(_) | Value::List(_),
        ) => shaped(value, Some(keyed), home),
        (Some(Holds::Named(keyed)), Value::Table(table)) => Normal::Table(
            sorted(table)
                .map(|entry| (entry.key.clone(), shaped(&entry.value, Some(keyed), home)))
                .collect(),
        ),
        (
            Some(
                Holds::Version
                | Holds::Flag
                | Holds::Words
                | Holds::Folders
                | Holds::Id
                | Holds::OneOf(_)
                | Holds::Limit
                | Holds::Levels(_)
                | Holds::Table(_)
                | Holds::FlagOr(_)
                | Holds::Tables(_)
                | Holds::Named(_)
                | Holds::Policy
                | Holds::Refused,
            )
            | None,
            _,
        ) => plain(value, home),
    }
}

/// Returns each item of `value`, which a grant's key holding `holds` holds
/// at `line` in a file in the folder at `home`: a text, or an entry with a
/// `to`; each with its line, in its normal form, and its text as written,
/// an entry's `path`, with an entry's texts of `to` as written.
pub(super) fn granted(
    value: &Value,
    line: u32,
    holds: Option<Holds>,
    home: &str,
) -> Vec<(u32, Normal, (String, Vec<String>))> {
    let one = |at: u32, item: &Value| match item {
        Value::Table(entry) => {
            let keyed = match holds {
                Some(Holds::Published(keyed)) => Some(keyed),
                Some(_) | None => None,
            };
            let text = |key: &str| match entry.entry(key).map(|entry| &entry.value) {
                Some(Value::Text(text)) => vec![text.clone()],
                Some(Value::List(items)) => items
                    .iter()
                    .filter_map(|(_, item)| match item {
                        Value::Text(text) => Some(text.clone()),
                        Value::Whole(_)
                        | Value::Boolean(_)
                        | Value::List(_)
                        | Value::Table(_)
                        | Value::Other(_) => None,
                    })
                    .collect(),
                Some(Value::Whole(_) | Value::Boolean(_) | Value::Table(_) | Value::Other(_))
                | None => Vec::new(),
            };
            let path = text("path").into_iter().next().unwrap_or_default();
            (at, table_of(entry, keyed, home), (path, text("to")))
        }
        Value::Text(text) => (at, texts(item, home), (text.clone(), Vec::new())),
        Value::Whole(_) | Value::Boolean(_) | Value::List(_) | Value::Other(_) => {
            (at, texts(item, home), (String::new(), Vec::new()))
        }
    };
    match value {
        Value::List(items) => items.iter().map(|(at, item)| one(*at, item)).collect(),
        Value::Text(_)
        | Value::Whole(_)
        | Value::Boolean(_)
        | Value::Table(_)
        | Value::Other(_) => {
            vec![one(line, value)]
        }
    }
}

/// Returns what a key of `table`'s kind, `keyed`, holds, where it holds
/// one.
pub(super) fn holds(keyed: Keyed, key: &str) -> Option<Holds> {
    keyed
        .held(None)
        .find(|row| row.name == key)
        .map(|row| row.holds)
}

/// Returns `value` in its normal form, a table read as one of `keyed`.
fn shaped(value: &Value, keyed: Option<Keyed>, home: &str) -> Normal {
    match value {
        Value::Table(table) => table_of(table, keyed, home),
        Value::List(items) => Normal::List(
            items
                .iter()
                .map(|(_, item)| shaped(item, keyed, home))
                .collect(),
        ),
        Value::Text(_) | Value::Whole(_) | Value::Boolean(_) | Value::Other(_) => {
            plain(value, home)
        }
    }
}

/// Returns `table`, of the kind `keyed`, in its normal form: each key in
/// their order, its value as its row says.
fn table_of(table: &Table, keyed: Option<Keyed>, home: &str) -> Normal {
    let each = sorted(table).map(|entry| {
        let holds = keyed.and_then(|keyed| holds(keyed, &entry.key));
        (entry.key.clone(), normal(&entry.value, holds, home))
    });
    Normal::Table(each.collect())
}

/// Returns the entries of `table` in the order of their keys.
fn sorted(table: &Table) -> impl Iterator<Item = &crate::document::Entry> {
    let mut entries: Vec<_> = table.entries.iter().collect();
    entries.sort_by(|one, other| one.key.cmp(&other.key));
    entries.into_iter()
}

/// Returns `value`, a text or a list of items, as the set that it is: each
/// item as `item` gives it, once, in their order.
fn set(value: &Value, item: impl Fn(&Value) -> Normal) -> Normal {
    let mut items: Vec<Normal> = match value {
        Value::List(items) => items.iter().map(|(_, each)| item(each)).collect(),
        Value::Text(_)
        | Value::Whole(_)
        | Value::Boolean(_)
        | Value::Table(_)
        | Value::Other(_) => {
            vec![item(value)]
        }
    };
    items.sort();
    items.dedup();
    Normal::List(items)
}

/// Returns `value`, a text of a set, a match, a grant or a path, in its
/// canonical form, or as `plain` gives it where it is no text.
fn texts(value: &Value, home: &str) -> Normal {
    match value {
        Value::Text(text) => Normal::Text(canonical(text, home)),
        Value::Whole(_)
        | Value::Boolean(_)
        | Value::List(_)
        | Value::Table(_)
        | Value::Other(_) => plain(value, home),
    }
}

/// Returns `value` with no line, its tables' keys in their order.
fn plain(value: &Value, home: &str) -> Normal {
    match value {
        Value::Text(text) => Normal::Text(text.clone()),
        Value::Whole(whole) => Normal::Whole(*whole),
        Value::Boolean(flag) => Normal::Flag(*flag),
        Value::List(items) => {
            Normal::List(items.iter().map(|(_, item)| plain(item, home)).collect())
        }
        Value::Table(table) => table_of(table, None, home),
        Value::Other(shape) => Normal::Other(shape),
    }
}
