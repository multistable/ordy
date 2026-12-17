// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong in one place of the chain that proves an answer, or of what a question reaches, so that each law of `laws/chains.rs` is seen to fail at the statement that the place breaks.

use std::cmp::Ordering;

use crate::graph::{Certainty, Edge, Files, Followed, Graph, Loads, Point};
use crate::laws::{Implementation, Model};
use crate::rules::{Breach, Declared, Holds, Judgment, OnUnits, Rule, State};
use crate::selector::{Node, Nodes, Selector, Unbound};
use crate::witness::{Asked, Reached, Way, Witness, witness_by};

/// The one place in which each implementation is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wrong {
    /// A witness's hops leave out the first, its start kept: graph 3.6.
    LosesTheFirstHop,
    /// A hop shows the last of the edges that join its two files: graph
    /// 3.11.
    ShowsTheLastEdge,
    /// A hop shows a certain edge before a possible one, then by its hop
    /// word: graph 3.13.
    CertainFirst,
    /// A witness avoids nothing: graph 3.16.
    AvoidsNothing,
    /// Of the shortest routes, the witness is the last: graph 3.5.
    LastOfTheShortest,
    /// The witness is the chain on the possible view alone: graph 3.14.
    PossibleViewAlone,
    /// Of the shortest routes, the witness is the first by the order in
    /// which the graph's files and packages were given: graph 3.15.
    FirstAsGiven,
    /// Up to a point before `mentioned`, the witness is the chain on the
    /// possible view alone: graph 3.13.
    PossibleBelowMentioned,
    /// A question's reach or dependents holds the certain graph's alone:
    /// questions 3.1.
    CertainAlone,
    /// Every node that a question reaches is certain: questions 3.2.
    AllCertain,
    /// No witness ends at an external package: graph 3.15.
    NoPackageEnd,
}

/// The model, but wrong in one place.
pub(crate) struct WrongChains(pub(crate) Wrong);

/// Returns the witness that the model gives of the question, the graph read
/// at each of `views` in turn, ties broken by `order`.
fn by(
    graph: &Graph,
    (from, to, followed, avoided): (&Nodes, &Nodes, &Followed, &Nodes),
    views: &[Certainty],
    order: &dyn Fn(&Node, &Node) -> Ordering,
) -> Option<Witness> {
    let asked = Asked {
        from,
        to,
        followed,
        avoided,
    };
    witness_by(graph, &asked, views, order)
}

/// Returns `witness` with each hop between two files showing the first,
/// by `first`, of the edges of the chain's view that join them.
fn showing(
    graph: &Graph,
    followed: &Followed,
    mut witness: Witness,
    first: &dyn Fn(&Edge, &Edge) -> Ordering,
) -> Witness {
    let certainty = witness.certainty();
    for hop in &mut witness.hops {
        if let Node::File(to) = &hop.to
            && let Some(last) = graph
                .edges()
                .iter()
                .filter(|edge| edge.from == hop.from && edge.to == *to)
                .filter(|edge| {
                    certainty == Certainty::Possible || edge.certainty == Certainty::Certain
                })
                .filter(|edge| followed.follows(edge))
                .min_by(|one, other| first(one, other))
        {
            hop.certainty = last.certainty;
            hop.loads = last.loads;
            hop.mechanism.clone_from(&last.mechanism);
        }
    }
    witness
}

/// Returns the order of an edge by its certainty first, then its hop word
/// and its mechanism: 3.11's order with its first two keys swapped.
fn key(edge: &Edge) -> (Certainty, Loads, &str) {
    (edge.certainty, edge.loads, edge.mechanism.as_str())
}

/// Returns where `node` stands in the order in which `graph` was given its
/// files, and then the packages that its files name.
fn given_at(graph: &Graph, node: &Node) -> usize {
    match node {
        Node::File(file) => graph.files().iter().position(|at| at == file),
        Node::External(package) => graph
            .externals()
            .iter()
            .position(|edge| edge.package == *package)
            .map(|at| at + graph.files().len()),
        Node::Missing(name) => graph
            .missing()
            .iter()
            .position(|import| import.name == *name)
            .map(|at| at + graph.files().len() + graph.externals().len()),
    }
    .unwrap_or(usize::MAX)
}

impl Implementation for WrongChains {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }

    fn witness(
        &self,
        graph: &Graph,
        from: &Nodes,
        to: &Nodes,
        followed: &Followed,
        avoided: &Nodes,
    ) -> Option<Witness> {
        let asked = (from, to, followed, avoided);
        let both = [Certainty::Certain, Certainty::Possible];
        let model = || Model.witness(graph, from, to, followed, avoided);
        match self.0 {
            Wrong::LosesTheFirstHop => model().map(|mut chain| {
                if chain.hops.len() > 1 {
                    chain.hops.remove(0);
                }
                chain
            }),
            Wrong::ShowsTheLastEdge => model().map(|chain| {
                showing(graph, followed, chain, &|one, other| {
                    key(other).cmp(&key(one))
                })
            }),
            Wrong::CertainFirst => model().map(|chain| {
                showing(graph, followed, chain, &|one, other| {
                    key(one).cmp(&key(other))
                })
            }),
            Wrong::AvoidsNothing => Model.witness(graph, from, to, followed, &Nodes::new()),
            Wrong::LastOfTheShortest => by(graph, asked, &both, &|one, other| other.cmp(one)),
            Wrong::PossibleViewAlone => by(graph, asked, &[Certainty::Possible], &Ord::cmp),
            Wrong::FirstAsGiven => by(graph, asked, &both, &|one, other| {
                given_at(graph, one).cmp(&given_at(graph, other))
            }),
            Wrong::PossibleBelowMentioned if followed.up_to != Point::Mentioned => {
                by(graph, asked, &[Certainty::Possible], &Ord::cmp)
            }
            Wrong::NoPackageEnd => {
                model().filter(|chain| !matches!(chain.end(), Node::External(_)))
            }
            Wrong::PossibleBelowMentioned | Wrong::CertainAlone | Wrong::AllCertain => model(),
        }
    }

    fn reached(
        &self,
        graph: &Graph,
        asked: &Nodes,
        followed: &Followed,
        avoided: &Nodes,
        way: Way,
    ) -> Reached {
        let mut reached = Model.reached(graph, asked, followed, avoided, way);
        match self.0 {
            Wrong::CertainAlone => reached.retain(|_, certainty| *certainty == Certainty::Certain),
            Wrong::AllCertain => reached
                .values_mut()
                .for_each(|certainty| *certainty = Certainty::Certain),
            Wrong::LosesTheFirstHop
            | Wrong::ShowsTheLastEdge
            | Wrong::CertainFirst
            | Wrong::AvoidsNothing
            | Wrong::LastOfTheShortest
            | Wrong::PossibleViewAlone
            | Wrong::FirstAsGiven
            | Wrong::PossibleBelowMentioned
            | Wrong::NoPackageEnd => {}
        }
        reached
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
