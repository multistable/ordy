// SPDX-License-Identifier: MIT OR Apache-2.0
//! A TOML file read into a document: the table at some keys, each key and each value with its line, as the spans of the reader of TOML give it.

use std::ops::Range;

use declarations::{Entry, Table, Value};
use ports::NoDocument;
use toml::Spanned;
use toml::de::{DeTable, DeValue};

/// The offsets of a text's line ends, in order.
struct Lines(Vec<usize>);

impl Lines {
    /// Returns those of `text`.
    fn of(text: &[u8]) -> Self {
        let ends = text.iter().enumerate();
        Self(
            ends.filter(|(_, byte)| **byte == b'\n')
                .map(|(at, _)| at)
                .collect(),
        )
    }

    /// Returns the line of the byte at `at`, from 1.
    fn line(&self, at: usize) -> u32 {
        let before = self.0.partition_point(|end| *end < at);
        u32::try_from(before).unwrap_or(u32::MAX).saturating_add(1)
    }

    /// Returns `table`, which starts where `span` does, as a table whose
    /// entries stand in the order in which the file first writes each key.
    fn table(&self, table: &DeTable<'_>, span: &Range<usize>) -> Table {
        let mut entries: Vec<(usize, Entry)> = table
            .iter()
            .map(|(key, value)| {
                let at = key.span().start;
                let entry = Entry {
                    key: key.get_ref().to_string(),
                    line: self.line(at),
                    value: self.value(value),
                };
                (at, entry)
            })
            .collect();
        entries.sort_by_key(|(at, _)| *at);
        Table {
            line: self.line(span.start),
            entries: entries.into_iter().map(|(_, entry)| entry).collect(),
        }
    }

    /// Returns `value` as a value of a document.
    fn value(&self, value: &Spanned<DeValue<'_>>) -> Value {
        match value.get_ref() {
            DeValue::String(text) => Value::Text(text.to_string()),
            DeValue::Integer(number) => {
                let read = i64::from_str_radix(number.as_str(), number.radix());
                read.map_or(
                    Value::Other("an integer of more than 64 bits"),
                    Value::Whole,
                )
            }
            DeValue::Float(_) => Value::Other("a float"),
            DeValue::Boolean(boolean) => Value::Boolean(*boolean),
            DeValue::Datetime(_) => Value::Other("a date or a time"),
            DeValue::Array(items) => Value::List(
                items
                    .iter()
                    .map(|item| (self.line(item.span().start), self.value(item)))
                    .collect(),
            ),
            DeValue::Table(inner) => Value::Table(self.table(inner, &value.span())),
        }
    }
}

/// Returns the table that `file`, the bytes of a TOML file, holds at the
/// keys `at`, each table under the one before, the file's top where `at` is
/// empty, each key and each value with its line; or none where it holds
/// nothing there, or where a key before the last holds a value that is no
/// table.
///
/// # Errors
///
/// [`NoDocument`], where the file is invalid, as
/// [`read`](crate::value::read) says, at the line at which it is; and,
/// where the last key of `at` holds a value that is no table, that value's
/// shape, as an integer's or an array of tables'.
pub(crate) fn document(file: &[u8], at: &[&str]) -> Result<Option<Table>, NoDocument> {
    let lines = Lines::of(file);
    let text = std::str::from_utf8(file).map_err(|refused| {
        let from = refused.valid_up_to();
        NoDocument {
            line: lines.line(from),
            why: format!("the file is not UTF-8 from its byte at offset {from}"),
        }
    })?;
    let parsed = DeTable::parse(text).map_err(|refused| NoDocument {
        line: lines.line(refused.span().map_or(0, |span| span.start)),
        why: format!("the file is no TOML: {}", refused.message().trim_end()),
    })?;
    let (mut table, mut span) = (parsed.get_ref(), 0..0);
    for (place, key) in at.iter().enumerate() {
        let Some(value) = under(table, key) else {
            return Ok(None);
        };
        match value.get_ref().as_table() {
            Some(inner) => (table, span) = (inner, value.span()),
            None if place + 1 == at.len() => {
                let shape = lines.value(value).shape();
                return Err(NoDocument {
                    line: lines.line(value.span().start),
                    why: format!("`{}` is {shape}, not a table", at.join(".")),
                });
            }
            None => return Ok(None),
        }
    }
    Ok(Some(lines.table(table, &span)))
}

/// Returns the value at `key` of `table`, with its span, none where it
/// holds none.
fn under<'t, 'i>(table: &'t DeTable<'i>, key: &str) -> Option<&'t Spanned<DeValue<'i>>> {
    table
        .iter()
        .find(|(held, _)| held.get_ref().as_ref() == key)
        .map(|(_, value)| value)
}
