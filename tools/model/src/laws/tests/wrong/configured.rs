// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong for one law of what a configuration declares, so that each law is seen to fail at its own statement.

use std::collections::BTreeSet;

use crate::declarations::{self, Declarations, Fault, Table, Value, defaults};
use crate::graph::{Files, Graph};
use crate::laws::{Implementation, Model};
use crate::rules::{Breach, Declared, Form, Holds, Judgment, OnUnits, Rule, State};
use crate::selector::{Selector, Unbound};

/// The one law that each implementation is wrong for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Misread {
    /// The set that a forbid avoids is forbidden too: rules 12.9.
    AvoidedForbidden,
    /// A configuration that declares a rule declines both default rules:
    /// rules 12.8.
    DefaultsReplaced,
    /// A list of selectors names the set of its first alone: rules 12.10.
    FirstOfAList,
}

/// The model, but wrong for its law alone.
pub(crate) struct WrongConfigured(pub(crate) Misread);

/// Returns `document` with each list of texts of its rules cut to its
/// first, but the list of mechanisms, whose order says nothing.
fn cut(document: &Table) -> Table {
    let mut document = document.clone();
    for entry in &mut document.entries {
        let Value::List(rules) = &mut entry.value else {
            continue;
        };
        for (_, rule) in rules {
            let Value::Table(rule) = rule else {
                continue;
            };
            for entry in &mut rule.entries {
                if entry.key != "mechanisms"
                    && let Value::List(items) = &mut entry.value
                {
                    items.truncate(1);
                }
            }
        }
    }
    document
}

impl Implementation for WrongConfigured {
    fn declarations(&self, document: &Table) -> Result<Declarations, BTreeSet<Fault>> {
        let mut read = match self.0 {
            Misread::FirstOfAList => declarations::read(&cut(document))?,
            Misread::AvoidedForbidden | Misread::DefaultsReplaced => declarations::read(document)?,
        };
        if self.0 == Misread::DefaultsReplaced && !read.rules.is_empty() {
            read.declined = defaults()
                .into_iter()
                .map(|default| default.rule.id)
                .collect();
        }
        if self.0 == Misread::AvoidedForbidden {
            for declared in &mut read.rules {
                if let Form::Forbid { to, avoiding, .. } = &mut declared.rule.form
                    && let Some(avoided) = avoiding.take()
                {
                    *to = Selector::union(to.clone(), avoided);
                }
            }
        }
        Ok(read)
    }

    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }

    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, rule)
    }

    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }

    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, rule)
    }

    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Model.compare(rule, base, head)
    }

    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        Model.declared(rule, base, head)
    }
}
