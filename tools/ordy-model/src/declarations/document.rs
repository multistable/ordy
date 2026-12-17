// SPDX-License-Identifier: MIT OR Apache-2.0
//! A document: what a configuration's file holds, as tables of keys and values, each with its line (section 2 of `docs/spec/documents.md`).

/// A table, its entries in the order in which the file writes them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    /// The line at which the table starts.
    pub line: u32,
    /// Its entries.
    pub entries: Vec<Entry>,
}

/// A key of a table, with its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The key.
    pub key: String,
    /// The line at which the file first writes it.
    pub line: u32,
    /// Its value.
    pub value: Value,
}

/// A value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A text.
    Text(String),
    /// A whole number.
    Whole(i64),
    /// A boolean.
    Boolean(bool),
    /// A list, each of its values with its line.
    List(Vec<(u32, Self)>),
    /// A table.
    Table(Table),
    /// A value of a shape that no key holds, as a date.
    Other,
}

impl Value {
    /// Returns the text of `text`.
    #[must_use]
    pub fn text(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl Table {
    /// Returns the entry of `key`, where the table holds one.
    #[must_use]
    pub fn entry(&self, key: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.key == key)
    }

    /// Returns the text that `key` holds, where it holds one.
    #[must_use]
    pub fn text(&self, key: &str) -> Option<&str> {
        match &self.entry(key)?.value {
            Value::Text(text) => Some(text),
            Value::Whole(_)
            | Value::Boolean(_)
            | Value::List(_)
            | Value::Table(_)
            | Value::Other => None,
        }
    }

    /// Returns the texts that `key` holds: its one text, or those of its
    /// list, and none where it holds neither.
    #[must_use]
    pub fn texts(&self, key: &str) -> Vec<&str> {
        match self.entry(key).map(|entry| &entry.value) {
            Some(Value::Text(text)) => vec![text],
            Some(Value::List(items)) => items
                .iter()
                .filter_map(|(_, item)| match item {
                    Value::Text(text) => Some(text.as_str()),
                    Value::Whole(_)
                    | Value::Boolean(_)
                    | Value::List(_)
                    | Value::Table(_)
                    | Value::Other => None,
                })
                .collect(),
            Some(Value::Whole(_) | Value::Boolean(_) | Value::Table(_) | Value::Other) | None => {
                Vec::new()
            }
        }
    }

    /// Returns the tables of the list that `key` holds.
    #[must_use]
    pub fn tables(&self, key: &str) -> Vec<&Self> {
        let Some(Value::List(items)) = self.entry(key).map(|entry| &entry.value) else {
            return Vec::new();
        };
        items
            .iter()
            .filter_map(|(_, item)| match item {
                Value::Table(table) => Some(table),
                Value::Text(_)
                | Value::Whole(_)
                | Value::Boolean(_)
                | Value::List(_)
                | Value::Other => None,
            })
            .collect()
    }

    /// Returns whether `key` holds `true`.
    #[must_use]
    pub fn says(&self, key: &str) -> bool {
        self.entry(key)
            .is_some_and(|entry| entry.value == Value::Boolean(true))
    }
}
