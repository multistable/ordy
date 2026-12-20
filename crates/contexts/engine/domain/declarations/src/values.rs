// SPDX-License-Identifier: MIT OR Apache-2.0
//! The value of one key read as what the key holds, and the faults found on the way (sections 3 to 5 of `docs/spec/documents.md`).

use graph::{MECHANISMS, Place, Point, Selector};

use crate::document::{Entry, Table, Value};
use crate::fault::{Fault, Reason, Templated};
use crate::keys::Keyed;

/// The form of a rule's id and of a template's name, as a regular
/// expression.
pub const PART: &str = "^[a-z0-9][a-z0-9-]*$";

/// The ids that a later version gives to the rules of a unit.
pub const RESERVED: [&str; 4] = ["reads", "publishes", "layers", "levels"];

/// The value of `mode` and of `possible` that refuses nothing.
const REPORT: &str = "report";

/// The value of `mode` and of `possible` that refuses a change.
const HOLD: &str = "hold";

/// The values of `mode` and of `possible`.
pub(crate) const MODES: &[&str] = &[REPORT, HOLD];

/// Returns whether `text` is one part of lower-case letters, digits and
/// `-`, which opens with none of the last: the form [`PART`].
pub(crate) fn is_part(text: &str) -> bool {
    let part = |each: char| each.is_ascii_lowercase() || each.is_ascii_digit() || each == '-';
    !text.is_empty() && !text.starts_with('-') && text.chars().all(part)
}

/// A table of a configuration: which it is, the template that holds it,
/// where one does, its place among the tables of its name, from 1, and what
/// it holds.
#[derive(Clone, Copy)]
pub(crate) struct At<'d> {
    /// Which table it is.
    pub(crate) keyed: Keyed,
    /// The name of the template that holds it, where one does.
    pub(crate) template: Option<&'d str>,
    /// Its place among the tables of its name, from 1; 1 for the top.
    pub(crate) place: usize,
    /// What it holds.
    pub(crate) table: &'d Table,
}

impl<'d> At<'d> {
    /// Returns the table of the kind `keyed` that `table` is, held where
    /// this one is, with its place.
    pub(crate) const fn inner(&self, keyed: Keyed, table: &'d Table) -> Self {
        Self {
            keyed,
            template: self.template,
            place: self.place,
            table,
        }
    }

    /// Returns its key `key`, where it states it.
    pub(crate) fn key(&self, key: &str) -> Option<Key<'d>> {
        let at = (self.keyed, self.template, self.place);
        self.table.entry(key).map(|entry| Key { at, entry })
    }

    /// Returns the path of its key `key`.
    pub(crate) fn path(&self, key: &str) -> String {
        self.keyed.path(self.template, self.place, key)
    }
}

/// A key that a table states, with the table that it is a key of, the
/// template that holds that table, and its place.
#[derive(Clone, Copy)]
pub(crate) struct Key<'d> {
    /// Which table it is a key of, the template that holds it, and its
    /// place.
    at: (Keyed, Option<&'d str>, usize),
    /// The key as it is stated.
    pub(crate) entry: &'d Entry,
}

impl Key<'_> {
    /// Returns the key's path under the configuration's top.
    pub(crate) fn path(&self) -> String {
        self.at.0.path(self.at.1, self.at.2, &self.entry.key)
    }
}

/// The faults found while a document is read.
#[derive(Default)]
pub(crate) struct Faults(Vec<Fault>);

impl Faults {
    /// Returns the fault that refuses the document: the first unknown key,
    /// by its line, since every key is closed before any value is read;
    /// else the fault on the first line that holds one. Of several on one
    /// line, the first found.
    pub(crate) fn first(self) -> Option<Fault> {
        let unknown = |fault: &Fault| !matches!(fault.reason, Reason::UnknownKey { .. });
        self.0
            .into_iter()
            .min_by_key(|fault| (unknown(fault), fault.line))
    }

    /// Adds `fault`.
    pub(crate) fn push(&mut self, fault: Fault) {
        self.0.push(fault);
    }

    /// Adds the fault of `reason` at the line of `key`, where it is stated.
    pub(crate) fn add(&mut self, key: Option<Key<'_>>, reason: Reason) {
        self.0.extend(key.map(|key| reason.at(key.entry.line)));
    }

    /// Adds that `key` holds `value`, and not what it `wants`.
    pub(crate) fn shape_of(
        &mut self,
        key: &Key<'_>,
        (line, value): (u32, &Value),
        wants: &'static str,
    ) {
        self.shape(key, (line, value), wants);
    }

    /// Returns the table that `key` holds.
    pub(crate) fn table<'d>(&mut self, key: &Key<'d>) -> Option<&'d Table> {
        if let Value::Table(table) = &key.entry.value {
            return Some(table);
        }
        self.shape(key, (key.entry.line, &key.entry.value), "a table");
        None
    }

    /// Returns the texts that `key` holds, each with its line: a text, or
    /// an array of texts, one at least, none of them empty.
    pub(crate) fn paths<'d>(&mut self, key: &Key<'d>) -> Option<Vec<(u32, &'d str)>> {
        self.filled(key, &[Value::List(Vec::new()), Value::Text(String::new())]);
        let texts = if let Value::Text(text) = &key.entry.value {
            vec![(key.entry.line, text.as_str())]
        } else {
            self.texts(key, "a string, or an array of strings")?
        };
        for (line, text) in &texts {
            if text.is_empty() {
                self.push(Reason::Empty { key: key.path() }.at(*line));
            }
        }
        Some(
            texts
                .into_iter()
                .filter(|(_, text)| !text.is_empty())
                .collect(),
        )
    }

    /// Adds that `key` holds `value`, and not what it `wants`.
    fn shape(&mut self, key: &Key<'_>, (line, value): (u32, &Value), wants: &'static str) {
        let fault = Reason::Shape {
            key: key.path(),
            wants,
            holds: value.shape(),
        };
        self.push(fault.at(line));
    }

    /// Returns the text that `key` holds.
    pub(crate) fn text<'d>(&mut self, key: &Key<'d>) -> Option<&'d str> {
        if let Value::Text(text) = &key.entry.value {
            return Some(text);
        }
        self.shape(key, (key.entry.line, &key.entry.value), "a string");
        None
    }

    /// Returns the whole number that `key` holds.
    pub(crate) fn whole(&mut self, key: &Key<'_>) -> Option<i64> {
        if let Value::Whole(number) = key.entry.value {
            return Some(number);
        }
        self.shape(key, (key.entry.line, &key.entry.value), "an integer");
        None
    }

    /// Returns the limit that `key` holds: a whole number, 0 or more.
    pub(crate) fn limit(&mut self, key: &Key<'_>) -> Option<u64> {
        let stated = self.whole(key)?;
        let limit = u64::try_from(stated).ok();
        if limit.is_none() {
            let reason = Reason::Template(Templated::Limit {
                key: key.path(),
                stated,
            });
            self.push(reason.at(key.entry.line));
        }
        limit
    }

    /// Returns the boolean that `key` holds.
    pub(crate) fn boolean(&mut self, key: &Key<'_>) -> Option<bool> {
        if let Value::Boolean(boolean) = key.entry.value {
            return Some(boolean);
        }
        self.shape(key, (key.entry.line, &key.entry.value), "a boolean");
        None
    }

    /// Returns the tables that `key` holds, each written `[[<key>]]`.
    pub(crate) fn tables<'d>(&mut self, key: &Key<'d>) -> Vec<&'d Table> {
        const WANTS: &str =
            "an array of tables, each written with its name in two pairs of brackets";
        let Value::List(items) = &key.entry.value else {
            self.shape(key, (key.entry.line, &key.entry.value), WANTS);
            return Vec::new();
        };
        let mut tables = Vec::new();
        for (line, item) in items {
            match item {
                Value::Table(table) => tables.push(table),
                Value::Text(_)
                | Value::Whole(_)
                | Value::Boolean(_)
                | Value::List(_)
                | Value::Other(_) => self.shape(key, (*line, item), WANTS),
            }
        }
        tables
    }

    /// Returns the texts of the list that `key` holds, each with its line.
    /// Another value is a fault, of a key that `wants` what its words say;
    /// an item that is no text is one too, and the texts beside it are
    /// returned, so that each is judged.
    fn texts<'d>(&mut self, key: &Key<'d>, wants: &'static str) -> Option<Vec<(u32, &'d str)>> {
        let Value::List(items) = &key.entry.value else {
            self.shape(key, (key.entry.line, &key.entry.value), wants);
            return None;
        };
        let mut texts = Vec::new();
        for (line, item) in items {
            if let Value::Text(text) = item {
                texts.push((*line, text.as_str()));
            } else {
                self.shape(key, (*line, item), wants);
            }
        }
        Some(texts)
    }

    /// Returns the list of texts that `key` holds, each one of `takes`.
    pub(crate) fn among(
        &mut self,
        key: &Key<'_>,
        takes: &'static [&'static str],
    ) -> Option<Vec<&'static str>> {
        let texts = self.texts(key, "an array of strings")?;
        let among = texts
            .into_iter()
            .filter_map(|text| self.one_of(key, text, takes));
        Some(among.collect())
    }

    /// Returns `text`, a value of `key` at its line, where it is one of
    /// `takes`.
    fn one_of(
        &mut self,
        key: &Key<'_>,
        (line, text): (u32, &str),
        takes: &'static [&'static str],
    ) -> Option<&'static str> {
        let known = takes.iter().find(|known| **known == text);
        if known.is_none() {
            let unknown = Reason::Unknown {
                key: key.path(),
                value: text.to_owned(),
                takes,
            };
            self.push(unknown.at(line));
        }
        known.copied()
    }

    /// Returns the mechanisms that `key` names, one at least.
    pub(crate) fn mechanisms(&mut self, key: &Key<'_>) -> Option<Vec<&'static str>> {
        const TAKES: &[&str] = &MECHANISMS;
        self.filled(key, &[Value::List(Vec::new())]);
        self.among(key, TAKES)
    }

    /// Returns the words that `key` holds, one at least.
    pub(crate) fn words(&mut self, key: &Key<'_>) -> Option<String> {
        self.filled(key, &[Value::Text(String::new())]);
        self.text(key).map(str::to_owned)
    }

    /// Finds that `key` holds one of `nothing`, the values of its shapes
    /// that hold nothing.
    fn filled(&mut self, key: &Key<'_>, nothing: &[Value]) {
        if nothing.contains(&key.entry.value) {
            self.push(Reason::Empty { key: key.path() }.at(key.entry.line));
        }
    }

    /// Returns the point that `key` names.
    pub(crate) fn point(&mut self, key: &Key<'_>) -> Option<Point> {
        let text = self.text(key)?;
        self.one_of(key, (key.entry.line, text), Place::Point.known())
            .and_then(Point::named)
    }

    /// Returns whether `key`, `mode` or `possible`, says `hold`.
    pub(crate) fn holds(&mut self, key: &Key<'_>) -> Option<bool> {
        let text = self.text(key)?;
        self.one_of(key, (key.entry.line, text), MODES)
            .map(|said| said == HOLD)
    }

    /// Returns the id that `key` gives its rule: one part of lower-case
    /// letters, digits and `-`, which opens with none of the last.
    pub(crate) fn id<'d>(&mut self, key: &Key<'d>) -> Option<&'d str> {
        let text = self.text(key)?;
        let id = text.to_owned();
        let reason = if !is_part(text) {
            Reason::Id { id }
        } else if RESERVED.contains(&text) {
            Reason::Reserved { id }
        } else {
            return Some(text);
        };
        self.push(reason.at(key.entry.line));
        None
    }

    /// Returns the set that `key` names: the selector that its text writes,
    /// or the union of those that a list of texts writes, each path read
    /// from the codebase's top; none where it holds a fault.
    pub(crate) fn selector(&mut self, key: &Key<'_>) -> Option<Selector> {
        self.selector_from(key, "")
    }

    /// Returns the set that `key` names, as [`Faults::selector`] does, each
    /// path read from `folder`, a path from the codebase's top.
    pub(crate) fn selector_from(&mut self, key: &Key<'_>, folder: &str) -> Option<Selector> {
        let before = self.0.len();
        self.filled(key, &[Value::List(Vec::new()), Value::Text(String::new())]);
        let texts = if let Value::Text(text) = &key.entry.value {
            vec![(key.entry.line, text.as_str())]
        } else {
            self.texts(key, "a string, or an array of strings")?
        };
        let mut read = Vec::new();
        for (line, text) in texts {
            match Selector::read(text, folder) {
                Ok(selector) => read.push(selector),
                Err(refusal) => {
                    let refused = Reason::Selector {
                        key: key.path(),
                        text: text.to_owned(),
                        refusal,
                    };
                    self.push(refused.at(line));
                }
            }
        }
        let whole = self.0.len() == before;
        read.into_iter().reduce(Selector::or).filter(|_| whole)
    }
}
