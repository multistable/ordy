// SPDX-License-Identifier: MIT OR Apache-2.0
//! A project's file read as TOML, into values of the crate's own, and one tool's table into the values of `ports`.

use std::collections::BTreeMap;

use toml::de::{DeInteger, DeTable, DeValue};

/// A value of a project's file, as its tables give it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    /// A text.
    Text(String),
    /// A list.
    List(Vec<Value>),
    /// A table, by its keys.
    Table(BTreeMap<String, Value>),
    /// A value of another kind: a number, a boolean, a date.
    Other,
}

/// Returns `table` as a table of values.
fn table(table: &DeTable<'_>) -> BTreeMap<String, Value> {
    table
        .iter()
        .map(|(key, value)| (key.get_ref().to_string(), valued(value.get_ref())))
        .collect()
}

/// Returns `value` as a value of the crate's own.
fn valued(value: &DeValue<'_>) -> Value {
    match value {
        DeValue::String(text) => Value::Text(text.to_string()),
        DeValue::Array(items) => {
            Value::List(items.iter().map(|item| valued(item.get_ref())).collect())
        }
        DeValue::Table(inner) => Value::Table(table(inner)),
        DeValue::Integer(_) | DeValue::Float(_) | DeValue::Boolean(_) | DeValue::Datetime(_) => {
            Value::Other
        }
    }
}

/// Returns `number` in base ten, whatever base the file writes it in, as a whole number of a rule's table is read; or, past 128 bits, as the file writes it.
fn whole(number: &DeInteger<'_>) -> String {
    i128::from_str_radix(number.as_str(), number.radix())
        .map_or_else(|_| number.to_string(), |read| read.to_string())
}

/// Returns `value` as a value of a tool's table.
fn tool_value(value: &DeValue<'_>) -> ports::Value {
    match value {
        DeValue::String(text) => ports::Value::Text(text.to_string()),
        DeValue::Boolean(boolean) => ports::Value::Boolean(*boolean),
        DeValue::Integer(number) => ports::Value::Written(whole(number)),
        DeValue::Float(number) => ports::Value::Written(number.to_string()),
        DeValue::Datetime(when) => ports::Value::Written(when.to_string()),
        DeValue::Array(items) => ports::Value::List(
            items
                .iter()
                .map(|item| tool_value(item.get_ref()))
                .collect(),
        ),
        DeValue::Table(inner) => ports::Value::Table(
            inner
                .iter()
                .map(|(key, value)| (key.get_ref().to_string(), tool_value(value.get_ref())))
                .collect(),
        ),
    }
}

/// Returns the table that `file`, the bytes of a TOML file, holds at the
/// keys `at`, each table under the one before, the file's top where `at` is
/// empty, its values as a tool's table holds them; or none where it holds
/// nothing there, or a value that is no table. A tool's table is the one at
/// `tool` and its name.
///
/// # Errors
///
/// Why the file is invalid, as [`read`] says.
pub(crate) fn table_at(file: &[u8], at: &[&str]) -> Result<Option<ports::Tool>, String> {
    let text = utf8(file)?;
    let parsed = DeTable::parse(text)
        .map_err(|refused| format!("the file is no TOML: {}", refused.message().trim_end()))?;
    let Some(table) = within(parsed.get_ref(), at) else {
        return Ok(None);
    };
    let values = table
        .iter()
        .map(|(key, value)| (key.get_ref().to_string(), tool_value(value.get_ref())));
    Ok(Some(values.collect()))
}

/// Returns every key beneath the table that `file`, the bytes of a TOML
/// file, holds at the keys `at`, as [`ports::Projects::paths`] writes one,
/// in the order in which the file writes them; or none where it holds no
/// table there.
///
/// # Errors
///
/// Why the file is invalid, as [`read`] says.
pub(crate) fn paths_at(file: &[u8], at: &[&str]) -> Result<Option<Vec<String>>, String> {
    let text = utf8(file)?;
    let parsed = DeTable::parse(text)
        .map_err(|refused| format!("the file is no TOML: {}", refused.message().trim_end()))?;
    let Some(table) = within(parsed.get_ref(), at) else {
        return Ok(None);
    };
    let mut written: Vec<(usize, String)> = Vec::new();
    beneath(table, "", &mut written);
    written.sort();
    Ok(Some(written.into_iter().map(|(_, path)| path).collect()))
}

/// Holds in `written` each key beneath `table`, with where the file writes
/// it, under `above`: a table's keys by its own path and a dot, and those of
/// each table of a list by the list's path and the table's place, counted
/// from 1, as `owes[2].tests`.
fn beneath(table: &DeTable<'_>, above: &str, written: &mut Vec<(usize, String)>) {
    for (key, value) in table {
        let path = format!("{above}{}", ports::key_written(key.get_ref()));
        written.push((key.span().start, path.clone()));
        match value.get_ref() {
            DeValue::Table(inner) => beneath(inner, &format!("{path}."), written),
            DeValue::Array(items) => {
                for (place, item) in items.iter().enumerate() {
                    if let Some(inner) = item.get_ref().as_table() {
                        beneath(inner, &format!("{path}[{}].", place + 1), written);
                    }
                }
            }
            DeValue::String(_)
            | DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_) => {}
        }
    }
}

/// Returns the table that `table` holds at the keys `at`, each table under
/// the one before; none where a value there is no table.
fn within<'t, 'i>(table: &'t DeTable<'i>, at: &[&str]) -> Option<&'t DeTable<'i>> {
    at.iter().try_fold(table, |table, key| {
        under(table, key).and_then(DeValue::as_table)
    })
}

/// Returns the value at `key` of `table`, none where it holds none.
fn under<'t, 'i>(table: &'t DeTable<'i>, key: &str) -> Option<&'t DeValue<'i>> {
    table
        .iter()
        .find(|(held, _)| held.get_ref().as_ref() == key)
        .map(|(_, value)| value.get_ref())
}

/// Returns `file` as text.
///
/// # Errors
///
/// Where its bytes are not UTF-8, from which byte.
fn utf8(file: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(file).map_err(|refused| {
        format!(
            "the file is not UTF-8 from its byte at offset {}",
            refused.valid_up_to()
        )
    })
}

/// Returns the table of `file`, the bytes of a `pyproject.toml`.
///
/// # Errors
///
/// Why the file is invalid, as a text: its bytes are not UTF-8, or
/// they are no TOML, in the words of the reader of TOML.
pub(crate) fn read(file: &[u8]) -> Result<BTreeMap<String, Value>, String> {
    let text = utf8(file)?;
    let parsed = DeTable::parse(text)
        .map_err(|refused| format!("the file is no TOML: {}", refused.message().trim_end()))?;
    Ok(table(parsed.get_ref()))
}
