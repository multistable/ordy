// SPDX-License-Identifier: MIT OR Apache-2.0
//! A law draws only the rules that its implementation judges, and for the model the rule that the strategy draws first.

use crate::graph::Graph;
use crate::laws::{Implementation, Mix, Model, Random, graph, judged, rule};
use crate::rules::{Breach, Declared, Form, Holds, Judgment, OnUnits, Rule, State};
use crate::selector::Unbound;

/// It judges forbids alone, as the model does, and no other rule.
struct ForbidsAlone;

impl Implementation for ForbidsAlone {
    fn select(
        &self,
        graph: &Graph,
        selector: &crate::selector::Selector,
    ) -> Result<crate::graph::Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judges(&self, rule: &Rule) -> bool {
        matches!(rule.form, Form::Forbid { .. })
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

/// The model is given the rule that the strategy draws first, and an implementation that judges forbids alone is given forbids alone.
///
/// Scenario: over the seeds 0 to 299, a graph is drawn by `graph` and a rule by `judged` with `rule`, once for the model and once for `ForbidsAlone`, which judges forbids alone; and from each seed again, the graph and a rule of `rule` alone, then one more draw of the random.
///
/// Expected behavior:
/// - for the model, the rule is the one that `rule` draws, and the random's next draw is the same as after `rule` alone;
/// - for `ForbidsAlone`, every rule is a forbid;
/// - of the rules that `rule` draws, a third or more are no forbid, so that `ForbidsAlone`'s are drawn again that often.
#[test]
fn a_law_draws_only_the_rules_that_its_implementation_judges() {
    let (mut same, mut forbids, mut others) = (true, true, 0);
    for seed in 0..300 {
        let mut alone = Random::new(seed);
        let drawn = graph(&mut alone, Mix::Mixed);
        let first = rule(&mut alone, &drawn);
        let after = alone.below(1_000_000);

        let mut random = Random::new(seed);
        let drawn = graph(&mut random, Mix::Mixed);
        let given = judged(&mut random, &Model, |random| rule(random, &drawn));
        same &= given == first && random.below(1_000_000) == after;

        let mut random = Random::new(seed);
        let drawn = graph(&mut random, Mix::Mixed);
        let given = judged(&mut random, &ForbidsAlone, |random| rule(random, &drawn));
        forbids &= matches!(given.form, Form::Forbid { .. });
        others += usize::from(!matches!(first.form, Form::Forbid { .. }));
    }

    assert!(same);
    assert!(forbids);
    assert!(others >= 100, "{others}");
}
