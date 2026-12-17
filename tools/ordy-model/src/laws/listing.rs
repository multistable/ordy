// SPDX-License-Identifier: MIT OR Apache-2.0
//! An implementation lists every breach as the model does: each breach of the strict reading, its certainty and its proof (3.2, 5.2, 5.3 and 5.6 of `docs/spec/rules.md`), a head's breaches against a base's (section 7), and what of the rule's declaration matches nothing (1.23, 1.24).

use crate::rules::{Breach, Judgment};

use super::harness::Case;
use super::held::{has_a_possible_edge, law, met, refused};
use super::implementation::{Implementation, Model};
use super::random::Random;
use super::strategy::{self, Mix};

/// Holds, on one case, against the model's lists and never the
/// implementation's own: a rule of [`strategy::rule`], a base of
/// [`strategy::graph`] with certain and possible edges, and a head that
/// [`strategy::changed`] makes from it. The implementation's judgment of
/// the base, and then of the head, lists the identities that the model's lists (5.6), each with
/// the model's certainty (5.3) and the model's proof, a certain breach's on
/// the lenient reading, for every form and grain, a bound's count included
/// (3.2), and the model's verdict (5.2); its comparison of the head with
/// the base is the model's, breach by breach and state by state (section
/// 7); and what it finds of the rule's declaration to match nothing, on
/// the base and then on the head, each judged alone, and then on the head
/// with files left out by [`strategy::lacking`], where a unit may hold no
/// file, is what the model finds (1.23, 1.24). A case meets the law's premise where the model lists a breach, and
/// could fail where a graph holds a possible edge, so that the two readings
/// may differ.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn lists_every_breach_as_the_model_does(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let base = strategy::graph(random, Mix::Mixed);
    let head = strategy::changed(random, &base);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::rule(random, &base)
    });
    let mut listed = false;
    for graph in [&base, &head] {
        let judged = implementation
            .judge(graph, &rule)
            .map_err(|_| refused(&rule))?;
        let model = Model.judge(graph, &rule).map_err(|_| refused(&rule))?;
        let case = (&rule, graph, &judged, &model);
        let difference = differs(&judged, &model);
        law(difference.is_none(), difference.unwrap_or_default(), &case)?;
        law(judged.verdict == model.verdict, "rules 5.2", &case)?;
        let matched = implementation.declared(&rule, None, graph).ok();
        law(
            matched == Model.declared(&rule, None, graph).ok(),
            "rules 1.23 and 1.24",
            &(&rule, graph, &matched),
        )?;
        listed |= !model.breaches.is_empty();
    }
    let compared = implementation
        .compare(&rule, &base, &head)
        .map_err(|_| refused(&rule))?;
    let by_model = Model
        .compare(&rule, &base, &head)
        .map_err(|_| refused(&rule))?;
    law(
        compared == by_model,
        "rules section 7, the comparison",
        &(&rule, &base, &head, &compared, &by_model),
    )?;
    let lacking = strategy::lacking(random, &head);
    let matched = implementation.declared(&rule, None, &lacking).ok();
    law(
        matched == Model.declared(&rule, None, &lacking).ok(),
        "rules 1.23 and 1.24, on a graph that lacks files",
        &(&rule, &lacking, &matched),
    )?;
    Ok(if listed {
        met(has_a_possible_edge(&base) || has_a_possible_edge(&head))
    } else {
        Case::VACUOUS
    })
}

/// Returns the statement that the breaches of `judged` break against those
/// of `model`: 5.6 where an identity is missing or more, 5.3 where a
/// certainty differs, 3.2 where a proof does; `None` where they are one.
fn differs(judged: &Judgment, model: &Judgment) -> Option<&'static str> {
    let identities = |judgment: &Judgment| {
        judgment
            .breaches
            .iter()
            .map(|breach| breach.identity.clone())
            .collect::<Vec<_>>()
    };
    if identities(judged) != identities(model) {
        return Some("rules 5.6");
    }
    let pairs = || judged.breaches.iter().zip(&model.breaches);
    if pairs().any(|(one, other): (&Breach, &Breach)| one.certainty != other.certainty) {
        return Some("rules 5.3");
    }
    pairs()
        .any(|(one, other)| one.proof != other.proof)
        .then_some("rules 3.2")
}
