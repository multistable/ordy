// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file holds for one tool: the table at `[tool.<name>]`, its values as TOML gives them.

use std::collections::BTreeMap;

/// A value of a tool's table, as TOML gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A text.
    Text(String),
    /// A boolean.
    Boolean(bool),
    /// A number, a date or a time: a whole number in base ten, whatever base
    /// the file writes it in, and any other as the file writes it.
    Written(String),
    /// A list, in its order.
    List(Vec<Self>),
    /// A table, by its keys.
    Table(BTreeMap<String, Self>),
}

/// A tool's table, by its keys.
pub type Tool = BTreeMap<String, Value>;
