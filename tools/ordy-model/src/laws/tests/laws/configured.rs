// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of what a configuration declares, each run on the model, where it holds, and on the implementation of `wrong/configured.rs` that is wrong for it, where it is seen to fail; and what the strategies of a configuration draw.

use std::collections::BTreeSet;

use crate::declarations::{Wrong, read};
use crate::laws::tests::wrong::configured::{Misread, WrongConfigured};
use crate::laws::{
    Mix, Model, Outcome, Random, a_grant_of_a_configuration_adds_no_breach, check, document, graph,
    misdeclared, no_answer_depends_on_the_order_of_a_configuration,
    the_default_rules_stay_held_beside_a_configuration,
};

use super::{SEEDS, broken_statement, met};

/// A grant of a configuration adds no breach, its default rules stay held, and the order in which it is written changes no answer, on the model; and each law fails on the implementation wrong for it alone.
///
/// Scenario: the three laws of `configured.rs` run over the seeds 0 to 1999, on configurations of `strategy::document` and graphs of `strategy::graph`; on the model, and each on one implementation of `wrong/configured.rs`: one that forbids what a forbid avoids, one that reads a configuration with a rule as declining both defaults, and one that reads the first alone of a list of selectors.
///
/// Expected behavior:
/// - on the model each holds, enough of its met cases able to fail, and exits `0`;
/// - the implementations are broken at rules 12.9, 12.8 and 12.10, in that order, and each exits `1`.
#[test]
fn the_three_laws_of_a_configuration_hold_on_the_model_and_each_fails_where_it_alone_is_wrong() {
    let laws = [
        a_grant_of_a_configuration_adds_no_breach,
        the_default_rules_stay_held_beside_a_configuration,
        no_answer_depends_on_the_order_of_a_configuration,
    ];
    let wrongly = [
        Misread::AvoidedForbidden,
        Misread::DefaultsReplaced,
        Misread::FirstOfAList,
    ];

    let model = laws.map(|law| check(SEEDS, |random| law(&Model, random)));
    let mut wrong = Vec::new();
    for (law, misread) in laws.into_iter().zip(wrongly) {
        wrong.push(check(SEEDS, |random| {
            law(&WrongConfigured(misread), random)
        }));
    }

    assert!(model.iter().all(met), "{model:?}");
    assert!(model.iter().all(|outcome| outcome.exit() == 0));
    let broken: Vec<Option<&str>> = wrong.iter().map(broken_statement).collect();
    assert_eq!(
        broken,
        [Some("rules 12.9"), Some("rules 12.8"), Some("rules 12.10")],
        "{wrong:?}"
    );
    assert!(wrong.iter().map(Outcome::exit).all(|exit| exit == 1));
}

/// The strategy of a configuration draws ones that read, with rules of both forms; and the strategy that breaks one draws every fault that a configuration can have.
///
/// Scenario: over the seeds 0 to 1999, a configuration of `strategy::document` is drawn on a graph of `strategy::graph`, and then broken by `strategy::misdeclared`; the model reads each.
///
/// Expected behavior:
/// - every configuration drawn reads, and between half and nine in ten of them declare a rule;
/// - more than half of those broken are refused, and every fault of section 5 of the page is found among them.
#[test]
fn the_strategies_draw_configurations_that_read_and_every_fault_of_one_that_does_not() {
    let (mut declaring, mut refused) = (0, 0);
    let mut faults: BTreeSet<Wrong> = BTreeSet::new();
    for seed in SEEDS {
        let mut random = Random::new(seed);
        let graph = graph(&mut random, Mix::Mixed);
        let drawn = document(&mut random, &Model, &graph);
        let broken = misdeclared(&mut random, &drawn);
        declaring += usize::from(!read(&drawn).unwrap().rules.is_empty());
        if let Err(found) = read(&broken) {
            refused += 1;
            faults.extend(found.into_iter().map(|fault| fault.wrong));
        }
    }

    assert!((1000..=1800).contains(&declaring), "{declaring}");
    assert!(refused > 1000, "{refused}");
    let every = [
        Wrong::UnknownKey,
        Wrong::Shape,
        Wrong::Lacks,
        Wrong::Id,
        Wrong::Reserved,
        Wrong::SameId,
        Wrong::Selector,
        Wrong::Empty,
        Wrong::Universe,
        Wrong::TwoUniverses,
        Wrong::Unknown,
        Wrong::PossibleUnderReport,
        Wrong::Version,
        Wrong::Ends,
    ];
    assert_eq!(faults, BTreeSet::from(every));
}
