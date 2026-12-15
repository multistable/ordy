// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine held to each law of the rules page that it answers, on the graphs and rules that the reference model's strategies draw: only the rules that it judges, forbids and acyclic rules whose selectors a text writes.

use model::laws::{
    self, Implementation, Mix, Outcome, Random, a_cut_leaves_out_its_edges_alone,
    a_grant_of_a_configuration_adds_no_breach, a_head_is_compared_with_its_base_by_identity,
    a_later_point_never_follows_fewer_edges, a_rule_holds_where_its_sign_says,
    a_rule_judges_no_file_outside_the_universe_that_it_names,
    a_rule_that_says_nothing_never_judges_a_test,
    a_wider_universe_is_stricter_or_looser_as_the_form_says, check,
    finds_what_matches_nothing_as_the_model_does, lists_every_breach_as_the_model_does,
    names_each_breach_in_its_canonical_form, no_answer_depends_on_order,
    no_answer_depends_on_the_order_of_a_configuration, paid_and_caused_breaches_balance,
    the_default_rules_stay_held_beside_a_configuration, the_unit_graph_proves_kept_alone,
    verdicts_are_three_valued, what_a_file_names_it_reaches,
    what_matches_nothing_is_read_from_the_head_and_no_edge,
};
use model::rules::{self, Breach, Form, Proof};

use crate::engine::Engine;

/// The seeds that each law runs over.
const SEEDS: std::ops::Range<u64> = 0..1000;

/// Returns whether `outcome` is a law that held, on enough cases able to
/// fail.
const fn held(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Held { .. })
}

/// The engine judges most of the rules that the strategy draws: every forbid and acyclic rule whose selectors a text writes, and no bound.
///
/// Scenario: over the seeds 0 to 999, a graph with certain and possible edges and a rule are drawn by `laws::graph` and `laws::rule`, and the engine is asked whether it judges the rule.
///
/// Expected behavior:
/// - it judges no bound;
/// - it judges three in five or more of the forbids and acyclic rules drawn, so that the laws below are held on most of the rules of those forms.
#[test]
fn the_engine_judges_the_forbids_and_acyclic_rules_whose_selectors_a_text_writes() {
    let (mut bounds, mut forms, mut taken) = (0, 0, 0);
    for seed in SEEDS {
        let mut random = Random::new(seed);
        let graph = laws::graph(&mut random, Mix::Mixed);
        let rule = laws::rule(&mut random, &graph);
        let judges = Engine.judges(&rule);
        match rule.form {
            Form::Bound { .. } => bounds += usize::from(judges),
            Form::Forbid { .. } | Form::Acyclic { .. } => {
                forms += 1;
                taken += usize::from(judges);
            }
        }
    }

    assert_eq!(bounds, 0);
    assert!(taken * 5 >= forms * 3, "{taken} of {forms}");
}

/// The engine lists every breach of a rule as the model does, with its certainty, its proof and its state against a base.
///
/// Scenario: `lists_every_breach_as_the_model_does` runs on the engine over the seeds 0 to 999: a rule that the engine judges, drawn on a base with certain and possible edges, and a head changed from it.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn the_engine_lists_every_breach_as_the_model_does() {
    let outcome = check(SEEDS, |random| {
        lists_every_breach_as_the_model_does(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// The law that lists every breach meets forbids that a member breaks by a file of its own second set, whose proof is that file alone, so that the engine lists those breaches as the model does (1.5 of `docs/spec/rules.md`).
///
/// Scenario: over the seeds 0 to 999, the base, the head and the rule that `lists_every_breach_as_the_model_does` draws for the engine are drawn again, and the model judges the rule on each graph.
///
/// Expected behavior:
/// - on one seed in twenty or more, the model lists a breach whose chain is the file that it reaches alone.
#[test]
fn the_listing_law_meets_members_that_breach_by_a_file_of_their_own_second_set() {
    let mut met = 0_usize;
    for seed in SEEDS {
        let mut random = Random::new(seed);
        let base = laws::graph(&mut random, Mix::Mixed);
        let head = laws::changed(&mut random, &base);
        let rule = laws::judged(&mut random, &Engine, |random| laws::rule(random, &base));

        let judged = [&base, &head].map(|graph| rules::judge(&rule, graph));

        let alone =
            |breach: &Breach| matches!(&breach.proof, Proof::Chain(route) if route.len() == 1);
        let mut breaches = judged
            .iter()
            .flatten()
            .flat_map(|judgment| &judgment.breaches);
        met += usize::from(breaches.any(alone));
    }

    assert!(met * 20 >= 1000, "{met}");
}

/// The engine judges a rule with a cut as the model does: its routes and what its members name follow no edge of the cut.
///
/// Scenario: `a_cut_leaves_out_its_edges_alone` runs on the engine over the seeds 0 to 999: a rule that the engine judges, on a graph with certain and possible edges, and a cut of a third of its edges, between files and into external packages.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn the_engine_judges_a_rule_with_a_cut_as_the_model_does() {
    let outcome = check(SEEDS, |random| {
        a_cut_leaves_out_its_edges_alone(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// The engine's three verdicts hold: what its strict reading keeps is kept on every graph between, and what its lenient reading breaks is broken there.
///
/// Scenario: `verdicts_are_three_valued` runs on the engine over the seeds 0 to 999, on graphs with certain and possible edges.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn the_engine_s_verdicts_are_three_valued() {
    let outcome = check(SEEDS, |random| verdicts_are_three_valued(&Engine, random));

    assert!(held(&outcome), "{outcome:?}");
}

/// The engine names each breach in its form's canonical identity.
///
/// Scenario: `names_each_breach_in_its_canonical_form` runs on the engine over the seeds 0 to 999.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn the_engine_names_each_breach_in_its_canonical_form() {
    let outcome = check(SEEDS, |random| {
        names_each_breach_in_its_canonical_form(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// No answer of the engine, its comparison among them, depends on the order of the graph's content or of a rule's paths.
///
/// Scenario: `no_answer_depends_on_order` runs on the engine over the seeds 0 to 999, each graph and rule given again in another order, once in two each graph also compared with a head changed from it and both given again.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn no_answer_of_the_engine_depends_on_order() {
    let outcome = check(SEEDS, |random| no_answer_depends_on_order(&Engine, random));

    assert!(held(&outcome), "{outcome:?}");
}

/// A rule that the engine signs as holding on smaller or on larger graphs holds there.
///
/// Scenario: `a_rule_holds_where_its_sign_says` runs on the engine over the seeds 0 to 999, on graphs with certain edges alone and a smaller and a larger one of the same files.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn a_rule_holds_where_the_engine_s_sign_says() {
    let outcome = check(SEEDS, |random| {
        a_rule_holds_where_its_sign_says(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// What the engine's unit graph shows kept is kept on the graph, and a rule that does not hold on smaller graphs is judged on the graph alone.
///
/// Scenario: `the_unit_graph_proves_kept_alone` runs on the engine over the seeds 0 to 999, on graphs with units and certain and possible edges.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn the_engine_s_unit_graph_proves_kept_alone() {
    let outcome = check(SEEDS, |random| {
        the_unit_graph_proves_kept_alone(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// The engine compares a head's breaches with a base's by their identity alone.
///
/// Scenario: `a_head_is_compared_with_its_base_by_identity` runs on the engine over the seeds 0 to 999, a head changed from each base.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn the_engine_compares_a_head_with_its_base_by_identity() {
    let outcome = check(SEEDS, |random| {
        a_head_is_compared_with_its_base_by_identity(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// The engine pays what a head no longer owes and gives each new breach the model's cause, the certain breaches balancing, on heads changed from their base and drawn apart from it.
///
/// Scenario: `paid_and_caused_breaches_balance` runs on the engine over the seeds 0 to 999: a rule that the engine judges, on a base with certain and possible edges and a head changed from it or drawn apart, namespace packages added to one of the two once in two and then, once in two, the rule a forbid of every package that either names, each pair frozen and aligned and the engine's comparison read back.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn the_engine_pays_what_a_head_no_longer_owes_and_causes_what_it_adds() {
    let outcome = check(SEEDS, |random| {
        paid_and_caused_breaches_balance(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// A later point never makes the engine follow fewer edges in a rule.
///
/// Scenario: `a_later_point_never_follows_fewer_edges` runs on the engine over the seeds 0 to 999, on graphs with edges of each hop word and mechanism.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn a_later_point_never_makes_the_engine_follow_fewer_edges() {
    let outcome = check(SEEDS, |random| {
        a_later_point_never_follows_fewer_edges(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// What a file names, it reaches: the engine's forbid with `direct = true` finds no breach that the same forbid on loads does not.
///
/// Scenario: `what_a_file_names_it_reaches` runs on the engine over the seeds 0 to 999.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn what_a_file_names_the_engine_finds_it_reaches() {
    let outcome = check(SEEDS, |random| {
        what_a_file_names_it_reaches(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// A rule that says nothing of tests never judges a test file in the engine.
///
/// Scenario: `a_rule_that_says_nothing_never_judges_a_test` runs on the engine over the seeds 0 to 999, on graphs with test files and the same graphs with their test files' edges changed.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn a_rule_that_says_nothing_never_judges_a_test_in_the_engine() {
    let outcome = check(SEEDS, |random| {
        a_rule_that_says_nothing_never_judges_a_test(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// A rule that names its universe judges no file outside it in the engine.
///
/// Scenario: `a_rule_judges_no_file_outside_the_universe_that_it_names` runs on the engine over the seeds 0 to 999, on graphs with test files and the same graphs with the edges of the files left out changed.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn a_rule_judges_no_file_outside_its_named_universe_in_the_engine() {
    let outcome = check(SEEDS, |random| {
        a_rule_judges_no_file_outside_the_universe_that_it_names(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// A wider universe makes the engine's rule stricter or looser as its form says.
///
/// Scenario: `a_wider_universe_is_stricter_or_looser_as_the_form_says` runs on the engine over the seeds 0 to 999, each rule judged within two nested universes.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn a_wider_universe_makes_the_engine_s_rule_stricter_or_looser_as_its_form_says() {
    let outcome = check(SEEDS, |random| {
        a_wider_universe_is_stricter_or_looser_as_the_form_says(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// What of a declaration matches nothing the engine reads from the head and from no edge.
///
/// Scenario: `what_matches_nothing_is_read_from_the_head_and_no_edge` runs on the engine over the seeds 0 to 3999, on rules whose subject may hold an external package or missing names at either sign, a head and a base lacking some files of a drawn graph.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn what_matches_nothing_the_engine_reads_from_the_head_and_no_edge() {
    let outcome = check(0..4000, |random| {
        what_matches_nothing_is_read_from_the_head_and_no_edge(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// What of a declaration matches nothing the engine finds as the model does, on rules whose subject may hold an external package or missing names at either sign.
///
/// Scenario: `finds_what_matches_nothing_as_the_model_does` runs on the engine over the seeds 0 to 3999, each case a rule of `strategy::beside_outside` on a graph and on a head that lacks some of its files.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn what_matches_nothing_the_engine_finds_as_the_model_does() {
    let outcome = check(0..4000, |random| {
        finds_what_matches_nothing_as_the_model_does(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// The seeds that each law of a configuration runs over on the engine: each case judges a drawn root file twice or more over a drawn graph.
const CONFIGURED: std::ops::Range<u64> = 0..250;

/// No answer of the engine to the rules that a root file declares depends on the order in which the file is written.
///
/// Scenario: `no_answer_depends_on_the_order_of_a_configuration` runs on the engine over the seeds 0 to 249, on root files of `laws::document` and graphs of `laws::graph`, each file judged again with its keys, its rules and the values of its lists in another order.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn no_answer_of_the_engine_depends_on_the_order_of_a_root_file() {
    let outcome = check(CONFIGURED, |random| {
        no_answer_depends_on_the_order_of_a_configuration(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// A grant of a root file adds no breach that the engine finds.
///
/// Scenario: `a_grant_of_a_configuration_adds_no_breach` runs on the engine over the seeds 0 to 249, each root file of `laws::document` judged on a graph of `laws::graph` and again with one grant more: the other default declined, or a set to avoid given to a forbid.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn a_grant_of_a_root_file_adds_no_breach_in_the_engine() {
    let outcome = check(CONFIGURED, |random| {
        a_grant_of_a_configuration_adds_no_breach(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}

/// The engine holds the default rules beside a root file as it does with none.
///
/// Scenario: `the_default_rules_stay_held_beside_a_configuration` runs on the engine over the seeds 0 to 249, each root file of `laws::document` judged on a graph of `laws::graph` beside the same graph with no file.
///
/// Expected behavior:
/// - the law holds, on enough met cases able to fail.
#[test]
fn the_engine_holds_the_default_rules_beside_a_root_file() {
    let outcome = check(CONFIGURED, |random| {
        the_default_rules_stay_held_beside_a_configuration(&Engine, random)
    });

    assert!(held(&outcome), "{outcome:?}");
}
