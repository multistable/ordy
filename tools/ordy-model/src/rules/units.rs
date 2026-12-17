// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the unit graph shows of a rule (section 6 of `docs/spec/rules.md`).

use crate::graph::{Graph, unit_graph};
use crate::selector::Unbound;

use super::read::read;
use super::rule::Rule;
use super::sign::{Holds, holds};
use super::verdict::strict;

/// What the unit graph shows of a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnUnits {
    /// The rule holds on smaller graphs, and the strict reading of the unit
    /// graph finds no breach: it is kept on the graph (6.1).
    Kept,
    /// The strict reading of the unit graph finds a breach, which proves
    /// nothing of the graph (6.2).
    NotShown,
    /// The rule does not hold on smaller graphs, and is judged on the graph
    /// alone (6.3).
    FilesAlone,
}

/// Returns what the unit graph of `graph` shows of `rule`: the unit graph of
/// the graph of its universe (6.5), and nothing where the rule holds
/// missing names, which the unit graph holds none of (6.7).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand.
pub fn on_units(rule: &Rule, graph: &Graph) -> Result<OnUnits, Unbound> {
    if rule.holds_missing() {
        return Ok(OnUnits::FilesAlone);
    }
    match holds(rule) {
        Holds::OnSmaller | Holds::OnBoth => {
            let found = read(rule, &unit_graph(&rule.universe.of(graph)), strict())?;
            Ok(if found.is_empty() {
                OnUnits::Kept
            } else {
                OnUnits::NotShown
            })
        }
        Holds::OnLarger | Holds::Unknown => Ok(OnUnits::FilesAlone),
    }
}
