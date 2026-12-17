// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong for one check of the laws that a rule never judges a file outside its universe, so that each check of `a_rule_that_says_nothing_never_judges_a_test` and of `a_rule_judges_no_file_outside_the_universe_that_it_names` is seen to fail at its own statement.

use crate::graph::{Edge, Files, Graph, unit_graph};
use crate::laws::{Implementation, Model};
use crate::rules::{self, Breach, Declared, Holds, Judgment, OnUnits, Rule, State, Universe, read};
use crate::selector::{Selector, Unbound};

/// The one check that each implementation is wrong for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Judged {
    /// Every rule is judged on every file of the graph, the tests too:
    /// rules 1.12, no test file, and 1.21, no file outside the universe.
    Tests,
    /// A rule's graph joins two files wherever a file outside its universe
    /// stands between them, as though it were no file, and names no such
    /// file: rules 1.12 and 1.21, the edges of a file outside the universe.
    Bridged,
    /// A rule's unit graph is made from every file of the graph, and read
    /// on the rule's universe: rules 6.5.
    Units,
}

/// The model, but wrong for its check alone.
pub(crate) struct WrongUniverse(pub(crate) Judged);

/// Returns `graph` with an edge from each file to each other file that it
/// reaches by two edges through one file that the universe of `rule` leaves
/// out, possible where either is.
fn bridged(graph: &Graph, rule: &Rule) -> Graph {
    let judged = rule.universe.of(graph).file_set();
    let mut edges = graph.edges().to_vec();
    for into in graph.edges() {
        for out in graph.edges() {
            if into.to == out.from && !judged.contains(&into.to) && into.from != out.to {
                let certainty = into.certainty.max(out.certainty);
                edges.push(Edge::new(&into.from, &out.to, certainty));
            }
        }
    }
    graph.with_edges(edges)
}

impl Implementation for WrongUniverse {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        match self.0 {
            Judged::Tests => Model.judge(
                graph,
                &Rule {
                    universe: Universe::WithTests,
                    ..rule.clone()
                },
            ),
            Judged::Bridged => Model.judge(&bridged(graph, rule), rule),
            Judged::Units => Model.judge(graph, rule),
        }
    }
    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }
    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        match (self.0, Model.holds(rule)) {
            (Judged::Units, Holds::OnSmaller | Holds::OnBoth) => {
                let found = read(rule, &unit_graph(graph), rules::strict())?;
                Ok(if found.is_empty() {
                    OnUnits::Kept
                } else {
                    OnUnits::NotShown
                })
            }
            (Judged::Units, Holds::OnLarger | Holds::Unknown)
            | (Judged::Tests | Judged::Bridged, _) => Model.on_units(graph, rule),
        }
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
