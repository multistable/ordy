// SPDX-License-Identifier: MIT OR Apache-2.0
//! A document: what a configuration's file holds, as tables of keys and values, each with its line, whatever the language that the file is written in.

/// A table: its entries in the order in which the file writes them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    /// The line at which the table starts, from 1.
    pub line: u32,
    /// Its entries, no two of one key.
    pub entries: Vec<Entry>,
}

/// A key of a table, with its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The key, by its name.
    pub key: String,
    /// The line at which the file first writes the key, from 1.
    pub line: u32,
    /// The value.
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
    List(Vec<(u32, Value)>),
    /// A table.
    Table(Table),
    /// A value of a shape that no key of a configuration holds, by its
    /// shape's name, as a refusal says it: `a float`, `a date or a time`.
    Other(&'static str),
}

impl Table {
    /// Returns the entry of `key`, none where the table holds none.
    #[must_use]
    pub fn entry(&self, key: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.key == key)
    }
}

impl Value {
    /// Returns the name of the value's shape, as a refusal says it.
    #[must_use]
    pub fn shape(&self) -> &'static str {
        match self {
            Self::Text(_) => "a string",
            Self::Whole(_) => "an integer",
            Self::Boolean(_) => "a boolean",
            Self::List(items)
                if !items.is_empty()
                    && items.iter().all(|(_, item)| matches!(item, Self::Table(_))) =>
            {
                "an array of tables"
            }
            Self::List(_) => "an array",
            Self::Table(_) => "a table",
            Self::Other(shape) => shape,
        }
    }
}
