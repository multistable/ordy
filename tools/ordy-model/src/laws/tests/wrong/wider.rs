// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong for one row of the law of a wider universe, so that each check of `a_wider_universe_is_stricter_or_looser_as_the_form_says` is seen to fail at its own statement.

use crate::graph::{Files, Graph, Kind};
use crate::laws::{Implementation, Model};
use crate::rules::{
    Breach, Declared, Form, Holds, Judgment, OnUnits, Plain, Rule, Side, State, Universe,
};
use crate::selector::{Selector, Unbound};

/// The one row that each implementation is wrong for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    /// A forbid, an acyclic rule and an upper side that name their universe
    /// judge the files that the set leaves out: rules 4.11, stricter.
    Stricter,
    /// A lower side with no subject that names its universe judges the
    /// files that the set leaves out: rules 4.11, looser.
    Looser,
}

/// The model, but wrong for its row alone.
pub(crate) struct WrongWider(pub(crate) Row);

/// Returns `rule` naming as its universe the files that the set it names
/// leaves out, where it names one and its form is of `row`.
fn left_out(rule: &Rule, row: Row) -> Rule {
    let lower_alone = matches!(
        rule.form,
        Form::Bound {
            subject: None,
            side: Side::Lower,
            ..
        }
    );
    match (&rule.universe, row, lower_alone) {
        (Universe::Named(set), Row::Looser, true)
        | (Universe::Named(set), Row::Stricter, false) => {
            let every = Plain::Union(
                Box::new(Plain::Kind(Kind::Source)),
                Box::new(Plain::Kind(Kind::Test)),
            );
            Rule {
                universe: Universe::Named(Plain::Difference(
                    Box::new(every),
                    Box::new(set.clone()),
                )),
                ..rule.clone()
            }
        }
        (Universe::Named(_) | Universe::Sources | Universe::WithTests, _, _) => rule.clone(),
    }
}

impl Implementation for WrongWider {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, &left_out(rule, self.0))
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
