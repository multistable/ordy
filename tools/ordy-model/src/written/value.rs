// SPDX-License-Identifier: MIT OR Apache-2.0
//! A value of a project's `pyproject.toml`, as its tables give it to the model, which reads no file (1.23 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

/// A value of a project's file, as its tables give it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A text.
    Text(String),
    /// A list.
    List(Vec<Value>),
    /// A table, by its keys.
    Table(BTreeMap<String, Value>),
    /// A value of another kind: a number, a boolean, a date.
    Other,
}
