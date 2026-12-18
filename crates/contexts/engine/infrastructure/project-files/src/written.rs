// SPDX-License-Identifier: MIT OR Apache-2.0
//! A configuration's document written as the text of a TOML file by the `toml` crate's own encoder, so that what a document declares reads back, through the reader of this crate, as the same tables; the keys of each table in the encoder's order, by name.

use declarations::{Table, Value};
use ports::Lists;

/// Returns `document` written as the text of a TOML file: each key with
/// its value, each table of an array of tables under its header, and
/// each text quoted and escaped as TOML asks, and each list inline.
///
/// # Errors
///
/// Why it cannot be written: a value of a shape that no key of a
/// configuration holds, or one that TOML cannot write.
pub fn written(document: &Table) -> Result<String, String> {
    written_at(document, &[], Lists::Inline)
}

/// Returns `document` written as [`written`] writes it, under the keys
/// `at`, each table under the one before, and its lists as `lists` says.
///
/// # Errors
///
/// Those of [`written`].
pub(crate) fn written_at(document: &Table, at: &[&str], lists: Lists) -> Result<String, String> {
    let nested = at.iter().rev().try_fold(table(document)?, |inner, key| {
        let mut outer = toml::Table::new();
        outer.insert((*key).to_owned(), toml::Value::Table(inner));
        Ok::<_, String>(outer)
    })?;
    let text = match lists {
        Lists::Inline => toml::to_string(&nested),
        Lists::EntryALine => toml::to_string_pretty(&nested),
    };
    text.map_err(|refused| refused.to_string())
}

/// Returns `document` as a table of the encoder.
fn table(document: &Table) -> Result<toml::Table, String> {
    document
        .entries
        .iter()
        .map(|entry| Ok((entry.key.clone(), value(&entry.value)?)))
        .collect()
}

/// Returns `given` as a value of the encoder.
fn value(given: &Value) -> Result<toml::Value, String> {
    Ok(match given {
        Value::Text(text) => toml::Value::String(text.clone()),
        Value::Whole(number) => toml::Value::Integer(*number),
        Value::Boolean(flag) => toml::Value::Boolean(*flag),
        Value::List(items) => toml::Value::Array(
            items
                .iter()
                .map(|(_, item)| value(item))
                .collect::<Result<_, _>>()?,
        ),
        Value::Table(held) => toml::Value::Table(table(held)?),
        Value::Other(shape) => {
            return Err(format!("{shape} is no value that a configuration holds"));
        }
    })
}
