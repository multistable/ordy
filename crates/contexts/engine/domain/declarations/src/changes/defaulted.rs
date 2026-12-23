// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a key that one side's table states and the other's leaves out is at its default: its file means the same without it, as the file's own reader fills it in, so that no table of defaults stands here (3.12 of `docs/spec/check.md`).

use std::ptr;

use graph::{Followed, MECHANISMS};

use crate::document::{Entry, Table, Value};
use crate::local::{Local, read_local};
use crate::read::{Declarations, read};
use crate::units::Mechanisms;

/// A file of one side: its path from the top, its document, and whether
/// it is a local file.
#[derive(Clone, Copy, Debug)]
pub(super) struct File<'d> {
    /// The file, by its path from the top.
    pub(super) path: &'d str,
    /// Its document: the configuration's table, or the local file's whole.
    pub(super) document: &'d Table,
    /// Whether it is a local file.
    pub(super) local: bool,
}

/// The arrays of tables of a file's top of which the reader reads each table
/// alone, whatever its siblings are: the rules and the asides.
const ALONE: [&str; 4] = ["forbid", "acyclic", "exceptions", "accept"];

/// Returns whether `key` of `table`, a table that `file`'s document holds,
/// is at its default: the file, read as its reader reads it, means the same
/// without it. A file that does not read either way states it. Of the
/// arrays [`ALONE`], the file is read with `table` alone or what holds it,
/// so that a key costs the reading of its table and not of its file.
pub(super) fn defaulted(file: File<'_>, table: &Table, key: &str) -> bool {
    let (whole, without) = (
        kept(file.document, table, None),
        kept(file.document, table, Some(key)),
    );
    if file.local {
        let meant = |document: &Table| read_local(document, file.path).ok().map(local);
        meant(&whole).is_some_and(|whole| meant(&without) == Some(whole))
    } else {
        let meant = |document: &Table| read(document, file.path).ok().map(declared);
        meant(&whole).is_some_and(|whole| meant(&without) == Some(whole))
    }
}

/// Returns `declarations` as they mean: the labels of every mechanism,
/// where a rule or a `[[units]]` names them all, as the none that names
/// every one.
fn declared(mut declarations: Declarations) -> Declarations {
    for declaration in &mut declarations.rules {
        every(&mut declaration.rule.followed);
    }
    for units in &mut declarations.units {
        let Mechanisms {
            layers,
            levels,
            reads,
            publishes,
        } = &mut units.mechanisms;
        for labels in [layers, levels, reads, publishes] {
            if MECHANISMS.iter().all(|label| labels.contains(label)) {
                labels.clear();
            }
        }
    }
    for given in declarations
        .templates
        .iter_mut()
        .flat_map(|template| &mut template.given)
    {
        every(&mut given.followed);
    }
    declarations
}

/// Returns `local` as it means, as [`declared`] does.
fn local(mut local: Local) -> Local {
    for given in &mut local.given {
        every(&mut given.followed);
    }
    local
}

/// Makes `followed`, where it names every mechanism, the none that names
/// every one.
fn every(followed: &mut Followed) {
    let labels: Vec<&str> = followed.labels().collect();
    if MECHANISMS.iter().all(|label| labels.contains(label)) {
        *followed = Followed::naming(followed.point(), &[]);
    }
}

/// Returns `document`, a file's top, holding of each of the arrays
/// [`ALONE`] only `table` or the table that holds it, and whose table
/// `table`, the very one that it holds, lacks its key `key` where one is
/// given; whole where `table` is the top, whose keys hold those arrays.
fn kept(document: &Table, table: &Table, key: Option<&str>) -> Table {
    if ptr::eq(document, table) {
        return without(document, table, key);
    }
    let alone = |entry: &Entry| match &entry.value {
        Value::List(items) if ALONE.contains(&entry.key.as_str()) => {
            let held = items.iter().filter(|(_, item)| holds(item, table));
            let held = held.map(|(line, item)| (*line, stripped(item, table, key)));
            Value::List(held.collect())
        }
        Value::List(_)
        | Value::Table(_)
        | Value::Text(_)
        | Value::Whole(_)
        | Value::Boolean(_)
        | Value::Other(_) => stripped(&entry.value, table, key),
    };
    let here = ptr::eq(document, table);
    let entries = document
        .entries
        .iter()
        .filter(|entry| !(here && Some(entry.key.as_str()) == key))
        .map(|entry| Entry {
            key: entry.key.clone(),
            line: entry.line,
            value: alone(entry),
        });
    Table {
        line: document.line,
        entries: entries.collect(),
    }
}

/// Returns whether `value` is the table `table` or holds it.
fn holds(value: &Value, table: &Table) -> bool {
    match value {
        Value::Table(inner) => {
            ptr::eq(inner, table) || inner.entries.iter().any(|entry| holds(&entry.value, table))
        }
        Value::List(items) => items.iter().any(|(_, item)| holds(item, table)),
        Value::Text(_) | Value::Whole(_) | Value::Boolean(_) | Value::Other(_) => false,
    }
}

/// Returns `document` whose table `table`, the very one that it holds,
/// lacks its key `key` where one is given.
fn without(document: &Table, table: &Table, key: Option<&str>) -> Table {
    let here = ptr::eq(document, table);
    let entries = document
        .entries
        .iter()
        .filter(|entry| !(here && Some(entry.key.as_str()) == key))
        .map(|entry| Entry {
            key: entry.key.clone(),
            line: entry.line,
            value: stripped(&entry.value, table, key),
        });
    Table {
        line: document.line,
        entries: entries.collect(),
    }
}

/// Returns `value`, the table `table` among those that it holds lacking its
/// key `key` where one is given.
fn stripped(value: &Value, table: &Table, key: Option<&str>) -> Value {
    match value {
        Value::Table(inner) => Value::Table(without(inner, table, key)),
        Value::List(items) => Value::List(
            items
                .iter()
                .map(|(line, item)| (*line, stripped(item, table, key)))
                .collect(),
        ),
        Value::Text(_) | Value::Whole(_) | Value::Boolean(_) | Value::Other(_) => value.clone(),
    }
}

#[cfg(test)]
mod tests;
