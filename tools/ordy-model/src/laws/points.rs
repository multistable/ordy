// SPDX-License-Identifier: MIT OR Apache-2.0
//! A later point never follows fewer edges (2.10 of `docs/spec/graph.md`, 3.8 and 3.16 of `docs/spec/selector.md`, 4.8 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use crate::graph::{Certainty, Followed, Graph, Point};
use crate::rules::{Holds, Identity, Judgment, Rule};
use crate::selector::Selector;

use super::harness::Case;
use super::held::{law, met, refused};
use super::implementation::Implementation;
use super::random::Random;
use super::strategy::{self, Hand, Mix};

/// Holds, on one case, 3.8 and 3.16 of the selector page and 4.8 of the
/// rules page: on a graph of [`strategy::graph`] whose edges are of each
/// certainty, hop word and mechanism, a selector of [`strategy::selector`] given
/// whole to reach, to dependents, to imports and to importers, each up to a
/// point of [`strategy::followed`] and up to `mentioned`, a reach and a
/// dependents with the same mechanisms, names at the later point every file
/// that it names at the earlier (3.8, 3.16). A rule of [`strategy::rule`], and
/// the same rule with a later point of [`strategy::later`], find on each
/// reading: where the rule holds on smaller graphs, every breach of the
/// earlier at the later, each certain one certain there; where it holds on
/// larger graphs, no breach at the later that the earlier lacks (4.8). Every
/// case meets the law's premise, and could fail where the later point
/// follows an edge of the graph that the earlier does not.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_later_point_never_follows_fewer_edges(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::rule(random, &graph)
    });
    let later = strategy::later(random, &rule);
    let set = strategy::selector(random, &graph, 1, Hand::Nothing);
    let earlier = strategy::followed(random);
    let further = Followed {
        up_to: Point::Mentioned,
        mechanisms: earlier.mechanisms.clone(),
    };
    let case = (&graph, &set, &earlier);
    let select = |selector: &Selector| {
        implementation
            .select(&graph, selector)
            .map_err(|_| refused(selector))
    };
    for (statement, operator) in [
        (
            "3.8, reach",
            Selector::reach_following as fn(Selector, Followed) -> Selector,
        ),
        ("3.8, dependents", Selector::dependents_following),
        ("3.16, imports", |set, followed: Followed| {
            Selector::imports_up_to(set, followed.up_to)
        }),
        ("3.16, importers", |set, followed: Followed| {
            Selector::importers_up_to(set, followed.up_to)
        }),
    ] {
        let at_earlier = select(&operator(set.clone(), earlier.clone()))?;
        let at_further = select(&operator(set.clone(), further.clone()))?;
        law(
            at_further.is_superset(&at_earlier),
            &format!("selector {statement}"),
            &case,
        )?;
    }
    let judged = |rule: &Rule| {
        implementation
            .judge(&graph, rule)
            .map_err(|_| refused(rule))
    };
    let (before, after) = (judged(&rule)?, judged(&later)?);
    let case = (&graph, &rule, &later, &before, &after);
    let holds = implementation.holds(&rule);
    if matches!(holds, Holds::OnSmaller | Holds::OnBoth) {
        law(
            grows(&before, &after),
            "rules 4.8, on smaller graphs",
            &case,
        )?;
    }
    if matches!(holds, Holds::OnLarger | Holds::OnBoth) {
        law(grows(&after, &before), "rules 4.8, on larger graphs", &case)?;
    }
    Ok(met(follows_more(&graph, &rule.followed, &later.followed)
        || follows_more(&graph, &earlier, &further)))
}

/// Returns whether every breach of `fewer` is a breach of `more`, each
/// certain one of `fewer` certain in `more`.
pub(super) fn grows(fewer: &Judgment, more: &Judgment) -> bool {
    identities(fewer, None).is_subset(&identities(more, None))
        && identities(fewer, Some(Certainty::Certain))
            .is_subset(&identities(more, Some(Certainty::Certain)))
}

/// Returns the identities of the breaches of `judgment`, of `certainty`
/// alone where it is given.
fn identities(judgment: &Judgment, certainty: Option<Certainty>) -> BTreeSet<Identity> {
    judgment
        .breaches
        .iter()
        .filter(|breach| certainty.is_none_or(|certainty| breach.certainty == certainty))
        .map(|breach| breach.identity.clone())
        .collect()
}

/// Returns whether `graph`, following the edges that `later` follows,
/// holds an edge that it does not hold following those of `earlier`.
fn follows_more(graph: &Graph, earlier: &Followed, later: &Followed) -> bool {
    graph.followed(Certainty::Possible, later) != graph.followed(Certainty::Possible, earlier)
}
