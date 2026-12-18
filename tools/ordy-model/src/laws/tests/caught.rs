// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each planted implementation is caught by a law, and the model's lists are the pages' definitions read by brute force.

use crate::laws::{
    Case, Implementation, Model, Outcome, Random, a_head_is_compared_with_its_base_by_identity,
    a_rule_holds_where_its_sign_says, beside_outside, check, lists_every_breach_as_the_model_does,
    names_each_breach_in_its_canonical_form, the_unit_graph_proves_kept_alone,
    verdicts_are_three_valued, wide_rule,
};

use super::brute::{lists_the_breaches_that_the_pages_define, lists_what_the_pages_define_of};
use super::planted::{Plant, Planted};

/// A law: a property of an implementation, on one case.
type Law = fn(&dyn Implementation, &mut Random) -> Result<Case, String>;

/// The seeds that every run of a law covers.
const SEEDS: std::ops::Range<u64> = 0..2000;

/// Returns the statement that `outcome` names, where it is broken: the text
/// before ` does not hold`.
fn broken_at(outcome: &Outcome) -> Option<&str> {
    match outcome {
        Outcome::Broken { found, .. } => found.split(" does not hold").next(),
        Outcome::Held { .. }
        | Outcome::Thin { .. }
        | Outcome::Miscounted { .. }
        | Outcome::Vacuous { .. }
        | Outcome::NoSeed { .. }
        | Outcome::Crashed { .. } => None,
    }
}

/// Returns the outcome of `law` on the planted implementation of `plant`.
fn on(law: Law, plant: Plant) -> Outcome {
    check(SEEDS, |random| law(&Planted(plant), random))
}

/// Each planted implementation is caught by the law named for it, at the statement it breaks.
///
/// Scenario: the members are the ten implementations of `planted.rs`, each wrong in one place, and each is run over the seeds 0 to 1999 by the law that should catch it, with the strategies of `strategy.rs`.
///
/// Expected behavior:
/// - an acyclic pair named in the wrong order, always or on a graph of six files alone, is broken by `names_each_breach_in_its_canonical_form` at 2.1;
/// - `self` never flipped is broken by `verdicts_are_three_valued` at 5.4, or by `lists_every_breach_as_the_model_does` at 3.2, 5.3 or 5.6;
/// - a sign that ignores `self`, with the unit graph asked by it, is broken by `the_unit_graph_proves_kept_alone` at 6.1 or 6.3;
/// - a sign alone that ignores `self` is broken by `a_rule_holds_where_its_sign_says` at 4.5;
/// - a unit graph that drops an edge between two files in no unit is broken by `the_unit_graph_proves_kept_alone` at 6.1;
/// - a certain breach of an acyclic rule or of a forbid of units with the strict reading's proof, and a certain breach of a bound with the strict reading's count, are each broken by `lists_every_breach_as_the_model_does` at 3.2;
/// - a comparison blind to a head breach's certainty is broken by `a_head_is_compared_with_its_base_by_identity` at 7.2;
/// - a broken rule's judgment that drops its possible breaches is broken by `lists_every_breach_as_the_model_does` at 5.6;
/// - each of the ten runs exits `1`.
#[test]
fn each_planted_implementation_is_caught_by_a_law_at_the_statement_it_breaks() {
    let members: [(Plant, Law, &[&str]); 10] = [
        (
            Plant::SwapsAcyclicMembers,
            names_each_breach_in_its_canonical_form,
            &["rules 2.1, the acyclic pair in the order of its names"],
        ),
        (
            Plant::SwapsAcyclicMembersOnSixFiles,
            names_each_breach_in_its_canonical_form,
            &["rules 2.1, the acyclic pair in the order of its names"],
        ),
        (
            Plant::SelfUnflipped,
            verdicts_are_three_valued,
            &["rules 5.4, kept", "rules 5.4, broken"],
        ),
        (
            Plant::SignIgnoresSelf,
            the_unit_graph_proves_kept_alone,
            &["rules 6.1", "rules 6.3"],
        ),
        (
            Plant::SignOnlyIgnoresSelf,
            a_rule_holds_where_its_sign_says,
            &[
                "rules 4.5, on smaller graphs",
                "rules 4.5, on larger graphs",
            ],
        ),
        (
            Plant::HoleyUnitGraph,
            the_unit_graph_proves_kept_alone,
            &["rules 6.1"],
        ),
        (
            Plant::ViewBlindProofs,
            lists_every_breach_as_the_model_does,
            &["rules 3.2"],
        ),
        (
            Plant::BoundProofStrict,
            lists_every_breach_as_the_model_does,
            &["rules 3.2"],
        ),
        (
            Plant::CertaintyBlindOwing,
            a_head_is_compared_with_its_base_by_identity,
            &["rules 7.2"],
        ),
        (
            Plant::DropsPossibleWhenBroken,
            lists_every_breach_as_the_model_does,
            &["rules 5.6"],
        ),
    ];

    let outcomes: Vec<Outcome> = members
        .iter()
        .map(|(plant, law, _)| on(*law, *plant))
        .collect();

    for ((plant, _, statements), outcome) in members.iter().zip(&outcomes) {
        assert!(
            broken_at(outcome).is_some_and(|statement| statements.contains(&statement)),
            "{plant:?}: {outcome:?}"
        );
        assert_eq!(outcome.exit(), 1, "{plant:?}");
    }
}

/// `self` never flipped is caught by the listing law too, against the model's lists.
///
/// Scenario: `lists_every_breach_as_the_model_does` runs over the seeds 0 to 1999 on the implementation that never flips `self` and `siblings(self)`.
///
/// Expected behavior:
/// - it is broken at 3.2, 5.3 or 5.6 of the rules page, and exits `1`.
#[test]
fn self_never_flipped_is_caught_against_the_model_s_lists() {
    let outcome = on(lists_every_breach_as_the_model_does, Plant::SelfUnflipped);

    assert!(
        matches!(
            broken_at(&outcome),
            Some("rules 3.2" | "rules 5.3" | "rules 5.6")
        ),
        "{outcome:?}"
    );
    assert_eq!(outcome.exit(), 1);
}

/// The model lists every breach, its certainty, its proof and each state as the pages' definitions give them by brute force.
///
/// Scenario: `lists_the_breaches_that_the_pages_define` runs over the seeds 0 to 999 on the model, each case a rule of `strategy::rule` on a graph of two to six files, every size that `strategy::graph` draws, or, once in four, on the ring of three units of two files that `brute/ring.rs` draws, whose units each reach the one before only by a route that passes the third, its rule once in two an acyclic rule of units; with certain and possible edges, and a head changed from it. Of the seeds, 99 of the 260 rings need such a route, and none of the other graphs.
///
/// Expected behavior:
/// - it holds, at least one in ten of the cases that met its premise able to fail, and exits `0`.
#[test]
fn the_model_lists_the_breaches_that_the_pages_define() {
    let outcome = check(0..1000, |random| {
        lists_the_breaches_that_the_pages_define(&Model, random)
    });

    assert!(
        matches!(outcome, Outcome::Held { met, telling, .. } if telling * 10 >= met && met > 0),
        "{outcome:?}"
    );
    assert_eq!(outcome.exit(), 0);
}

/// The model lists every breach of a rule of wider sets as the pages' definitions give them by brute force.
///
/// Scenario: `lists_what_the_pages_define_of` runs over the seeds 0 to 999 on the model, as the test above runs it, each case a rule of `strategy::wide_rule`, whose sets hold globs, the top, units, files and sets to avoid.
///
/// Expected behavior:
/// - it holds, at least one in ten of the cases that met its premise able to fail, and exits `0`.
#[test]
fn the_model_lists_the_breaches_of_a_rule_of_wider_sets_that_the_pages_define() {
    let outcome = check(0..1000, |random| {
        lists_what_the_pages_define_of(wide_rule, &Model, random)
    });

    assert!(
        matches!(outcome, Outcome::Held { met, telling, .. } if telling * 10 >= met && met > 0),
        "{outcome:?}"
    );
    assert_eq!(outcome.exit(), 0);
}

/// The model lists every breach of a rule whose subject holds an external package or missing names, at either sign, as the pages' definitions give them by brute force, and what of it matches nothing.
///
/// Scenario: `lists_what_the_pages_define_of` runs over the seeds 0 to 999 on the model, as the tests above run it, each case a rule of `strategy::beside_outside`.
///
/// Expected behavior:
/// - it holds, at least one in ten of the cases that met its premise able to fail, and exits `0`.
#[test]
fn the_model_lists_the_breaches_of_a_rule_beside_an_outside_set_that_the_pages_define() {
    let outcome = check(0..1000, |random| {
        lists_what_the_pages_define_of(beside_outside, &Model, random)
    });

    assert!(
        matches!(outcome, Outcome::Held { met, telling, .. } if telling * 10 >= met && met > 0),
        "{outcome:?}"
    );
    assert_eq!(outcome.exit(), 0);
}

/// The brute-force reading of the pages sees a judgment that drops a breach, and one whose certain proofs are the strict reading's.
///
/// Scenario: `lists_the_breaches_that_the_pages_define` runs over the seeds 0 to 1999 on the planted implementation that drops a broken rule's possible breaches, and on the one whose certain breaches of an acyclic rule or a forbid of units carry the strict reading's proof.
///
/// Expected behavior:
/// - each run is broken at the judgment's statements, 3.2, 5.2, 5.3 and 5.6, and exits `1`.
#[test]
fn the_brute_force_reading_sees_a_dropped_breach_and_a_proof_of_the_wrong_reading() {
    let outcomes = [Plant::DropsPossibleWhenBroken, Plant::ViewBlindProofs].map(|plant| {
        check(SEEDS, |random| {
            lists_the_breaches_that_the_pages_define(&Planted(plant), random)
        })
    });

    for outcome in &outcomes {
        assert!(
            matches!(outcome, Outcome::Broken { found, .. } if found.starts_with("rules 3.2, 5.2, 5.3 and 5.6")),
            "{outcome:?}"
        );
        assert_eq!(outcome.exit(), 1);
    }
}
