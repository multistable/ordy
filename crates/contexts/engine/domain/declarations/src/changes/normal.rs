// SPDX-License-Identifier: MIT OR Apache-2.0
//! A key's value in its normal form, which two rule files compare where what it means is its value: no line, a table's keys in their order, each text of a set, a match, a grant or a path in its canonical form, and a list that is a set as the set that it is (3.12 of `docs/spec/check.md`).

use graph::Selector;

use crate::document::{Table, Value};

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
/// as written where it does not read so from there; or, read from each
/// unit's folder, which no one folder is, as [`lexical`] gives it.
pub(super) fn canonical(text: &str, home: Option<&str>) -> String {
    let Some(home) = home else {
        return lexical(text);
    };
    Selector::read(text, home).map_or_else(|_| text.to_owned(), |read| read.to_string())
}

/// Returns `text`, read from a unit's folder, in a normal form of its text
/// alone: one from the top, `//` and the rest, as read from the top; any
/// other with its empty parts and its `.` dropped, each `..` taking away
/// the part before it, and those that climb out of the unit's folder,
/// which take away none, kept before the rest (8.16, 8.17 of
/// `docs/spec/selector.md`).
fn lexical(text: &str) -> String {
    if text.starts_with("//") {
        return canonical(text, Some(""));
    }
    let (mut parts, mut climbs) = (Vec::new(), 0);
    for part in text.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    climbs += 1;
                }
            }
            part => parts.push(part),
        }
    }
    format!("{}{}", "../".repeat(climbs), parts.join("/"))
}

/// Returns `value`, of a table of a file read from the folder at `home`,
/// in its normal form: a text or a list as the set of its items, each text
/// in its canonical form.
pub(super) fn normal(value: &Value, home: Option<&str>) -> Normal {
    set(value, |item| texts(item, home))
}

/// Returns each item of `value`, which a grant's key holds at `line` in a
/// file in the folder at `home`: a text, or an entry with a `to`; each with
/// its line, in its normal form, and its text as written, an entry's
/// `path`, with an entry's texts of `to` as written.
pub(super) fn granted(
    value: &Value,
    line: u32,
    home: Option<&str>,
) -> Vec<(u32, Normal, (String, Vec<String>))> {
    let one = |at: u32, item: &Value| match item {
        Value::Table(entry) => {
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
            (at, table_of(entry, home), (path, text("to")))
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

/// Returns `table` in its normal form: each key in their order, its value
/// as [`normal`] gives it.
fn table_of(table: &Table, home: Option<&str>) -> Normal {
    let each = sorted(table).map(|entry| (entry.key.clone(), normal(&entry.value, home)));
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
fn texts(value: &Value, home: Option<&str>) -> Normal {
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
fn plain(value: &Value, home: Option<&str>) -> Normal {
    match value {
        Value::Text(text) => Normal::Text(text.clone()),
        Value::Whole(whole) => Normal::Whole(*whole),
        Value::Boolean(flag) => Normal::Flag(*flag),
        Value::List(items) => {
            Normal::List(items.iter().map(|(_, item)| plain(item, home)).collect())
        }
        Value::Table(table) => table_of(table, home),
        Value::Other(shape) => Normal::Other(shape),
    }
}
