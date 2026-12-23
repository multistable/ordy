// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong in one place on purpose, so that the law that the place breaks is seen to fail, and one that crashes.

use std::collections::BTreeMap;

use crate::graph::{Certainty, File, Files, Graph, unit_graph};
use crate::laws::{Implementation, Model};
use crate::rules::fault::{Fault, carrying};
use crate::rules::{
    self, Breach, Declared, Holds, Identity, Judgment, Member, OnUnits, Proof, Rule, State, read,
};
use crate::selector::{Node, Reading, Selector, Unbound};

pub(super) mod chains;
pub(super) mod configured;
pub(super) mod cuts;
pub(super) mod declared;
pub(super) mod names;
pub(super) mod paid;
pub(super) mod sets;
pub(super) mod universe;
pub(super) mod wider;

/// Wrong for `selectors_are_an_algebra`: its dependents follow each edge forwards, as reach does.
pub(super) struct ForwardDependents;

/// Wrong for `verdicts_are_three_valued`: it reads every position of a rule on one graph, the
/// possible graph for its strict reading and the certain one for its
/// lenient reading, blind to the sign that a difference gives a place.
pub(super) struct SignBlind;

/// Wrong for `a_rule_holds_where_its_sign_says`: it says that every rule holds on smaller graphs.
pub(super) struct EveryRuleOnSmaller;

/// Wrong for `the_unit_graph_proves_kept_alone`: it judges every rule on the unit graph, whatever its sign.
pub(super) struct EveryRuleOnUnits;

/// Wrong for `no_answer_depends_on_order`: a forbid's chain is the first that a search following the
/// edges in the order given finds.
pub(super) struct GivenOrder;

/// Wrong for `a_head_is_compared_with_its_base_by_identity`: a head's breach that the model owes is owed only where
/// the base's breach of its identity, on the same reading, has its proof
/// too, so that it is wrong where 7.4 of the rules page alone decides.
pub(super) struct WholeBreach;

/// Wrong for `a_head_is_compared_with_its_base_by_identity`: a head's breach is owed wherever the base has a breach of
/// its identity on the same reading and no upper side's count has risen,
/// blind to a forbid's straight hop that the base does not hold, so that it
/// is wrong where 7.17 of the rules page alone decides.
pub(super) struct IdentityAlone;

/// Wrong for `a_head_is_compared_with_its_base_by_identity`: a head's breach is compared as the
/// model compares it, a forbid's straight hop among it, but blind to what
/// its rule by imports calls new, so that it is wrong where that alone
/// decides, in 7.17 of the rules page.
pub(super) struct StraightAlone;

/// It crashes when asked to judge.
pub(super) struct Crashing;

/// Returns `selector` with each dependents made a reach.
fn forwards(selector: &Selector) -> Selector {
    match selector {
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => selector.clone(),
        Selector::Union(first, second) => Selector::union(forwards(first), forwards(second)),
        Selector::Intersection(first, second) => {
            Selector::intersection(forwards(first), forwards(second))
        }
        Selector::Difference(first, second) => {
            Selector::difference(forwards(first), forwards(second))
        }
        Selector::Reach(set, own) | Selector::Dependents(set, own) => {
            Selector::Reach(Box::new(forwards(set)), own.clone())
        }
        Selector::Imports(set, own) => Selector::Imports(Box::new(forwards(set)), *own),
        Selector::Importers(set, own) => Selector::Importers(Box::new(forwards(set)), *own),
        Selector::Units(set) => Selector::Units(Box::new(forwards(set))),
        Selector::Files(set) => Selector::Files(Box::new(forwards(set))),
    }
}

impl Implementation for ForwardDependents {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, &forwards(selector))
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

impl Implementation for SignBlind {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        let strict = read(
            rule,
            graph,
            Reading {
                positive: Certainty::Possible,
                negative: Certainty::Possible,
                followed: &rule.followed,
            },
        )?;
        let lenient = read(
            rule,
            graph,
            Reading {
                positive: Certainty::Certain,
                negative: Certainty::Certain,
                followed: &rule.followed,
            },
        )?;
        Ok(rules::judgment(strict, &lenient))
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

impl Implementation for EveryRuleOnSmaller {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, rule)
    }
    fn holds(&self, _rule: &Rule) -> Holds {
        Holds::OnSmaller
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

impl Implementation for EveryRuleOnUnits {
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
        let units = unit_graph(graph);
        let found = read(rule, &units, rules::strict())?;
        Ok(if found.is_empty() {
            OnUnits::Kept
        } else {
            OnUnits::NotShown
        })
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

impl Implementation for GivenOrder {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        let mut judgment = Model.judge(graph, rule)?;
        for breach in &mut judgment.breaches {
            if let (
                Identity::Forbid {
                    member: Member::File(member),
                    reached: Node::File(reached),
                    ..
                },
                Proof::Chain(chain),
            ) = (&breach.identity, &mut breach.proof)
            {
                *chain = first_found(graph, breach.certainty, member, reached);
            }
        }
        Ok(judgment)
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

/// Returns the route from `from` to `to` that a search of the edges of
/// `certainty` finds, layer by layer, taking the edges in the order given.
fn first_found(graph: &Graph, certainty: Certainty, from: &File, to: &File) -> Vec<File> {
    let edges: Vec<(File, File)> = graph
        .edges()
        .iter()
        .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
        .map(|edge| (edge.from.clone(), edge.to.clone()))
        .collect();
    let mut before: BTreeMap<File, File> = BTreeMap::new();
    let mut layer = vec![from.clone()];
    while !layer.is_empty() && !before.contains_key(to) && from != to {
        let mut next = Vec::new();
        for file in &layer {
            for (leaves, enters) in &edges {
                if leaves == file && enters != from && !before.contains_key(enters) {
                    before.insert(enters.clone(), file.clone());
                    next.push(enters.clone());
                }
            }
        }
        layer = next;
    }
    let mut route = vec![to.clone()];
    while let Some(previous) = route.last().and_then(|last| before.get(last)) {
        route.push(previous.clone());
    }
    route.reverse();
    route
}

impl Implementation for WholeBreach {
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
        let on_strict = read(rule, base, rules::strict())?;
        let on_lenient = read(rule, base, rules::lenient())?;
        Ok(Model
            .compare(rule, base, head)?
            .into_iter()
            .map(|(breach, state)| {
                let same_reading = match breach.certainty {
                    Certainty::Certain => &on_lenient,
                    Certainty::Possible => &on_strict,
                };
                let whole = same_reading.get(&breach.identity) == Some(&breach.proof);
                let state = if state == State::Owed && whole {
                    State::Owed
                } else {
                    State::New
                };
                (breach, state)
            })
            .collect())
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

impl Implementation for IdentityAlone {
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
        let on_strict = read(rule, base, rules::strict())?;
        let on_lenient = read(rule, base, rules::lenient())?;
        let packages = rules::paired(base, head);
        Ok(Model
            .judge(head, rule)?
            .breaches
            .into_iter()
            .map(|breach| {
                let state = rules::state(&breach, &on_strict, &on_lenient, &packages);
                (breach, state)
            })
            .collect())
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

impl Implementation for StraightAlone {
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
        carrying(Fault::OwesAnImportRoute, || Model.compare(rule, base, head))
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

impl Implementation for Crashing {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, _graph: &Graph, _rule: &Rule) -> Result<Judgment, Unbound> {
        panic!("the judge crashed")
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
