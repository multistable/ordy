// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each law, run on the model, where it holds, and on the implementation that is wrong for it, where it is seen to fail; `laws/configured.rs` holds the laws of what a configuration declares, `laws/declared.rs` the law of what matches nothing, `laws/paid.rs` that of what a head pays and causes, and `laws/sets.rs` those of sets that hold packages or units and of sets to avoid.

use crate::laws::{
    Implementation, Model, Outcome, Random, a_cut_leaves_out_its_edges_alone,
    a_head_is_compared_with_its_base_by_identity, a_later_point_never_follows_fewer_edges,
    a_rule_holds_where_its_sign_says, a_rule_judges_no_file_outside_the_universe_that_it_names,
    a_rule_that_says_nothing_never_judges_a_test,
    a_wider_universe_is_stricter_or_looser_as_the_form_says, check,
    lists_every_breach_as_the_model_does, names_each_breach_in_its_canonical_form,
    no_answer_depends_on_order, selectors_are_an_algebra, the_unit_graph_proves_kept_alone,
    verdicts_are_three_valued, what_a_file_names_it_reaches,
    what_matches_nothing_is_read_from_the_head_and_no_edge,
};

use super::points::{Check, WrongFor};
use super::wrong::cuts::{Cuts, WrongCut};
use super::wrong::names::{Hop, WrongHop};
use super::wrong::universe::{Judged, WrongUniverse};
use super::wrong::wider::{Row, WrongWider};
use super::wrong::{
    EveryRuleOnSmaller, EveryRuleOnUnits, ForwardDependents, GivenOrder, SignBlind, WholeBreach,
};

mod chains;
mod configured;
mod declared;
mod paid;
mod sets;

/// A law: a property of an implementation, on one case.
type Law = fn(&dyn Implementation, &mut Random) -> Result<crate::laws::Case, String>;

/// The seeds that every run of a law covers.
const SEEDS: std::ops::Range<u64> = 0..2000;

/// Returns the outcome of `law` on the model, and on `wrong`.
fn on_both(law: Law, wrong: &dyn Implementation) -> (Outcome, Outcome) {
    (
        check(SEEDS, |random| law(&Model, random)),
        check(SEEDS, |random| law(wrong, random)),
    )
}

/// Returns the statements that the failure of `outcome` names, where it is broken: the text before ` does not hold`.
fn broken_statement(outcome: &Outcome) -> Option<&str> {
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

/// Returns whether `outcome` held, on cases that met the law's premise,
/// enough of them able to fail.
fn met(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Held { met, .. } if *met > 0)
}

/// The law of the three verdicts, section 5 of the rules page, holds on the model, and fails on an implementation that reads every position of a rule alike.
///
/// Scenario: `verdicts_are_three_valued` runs over the seeds 0 to 1999, its strategy `strategy::rule` on `strategy::graph` with certain and possible edges, on the model, and on `SignBlind`, which reads every position on the possible graph for its strict reading and on the certain one for its lenient reading.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on `SignBlind` it is broken at a statement of section 5 of the rules page, and exits `1`.
#[test]
fn the_three_verdicts_hold_on_the_model_and_fail_on_a_reading_blind_to_signs() {
    let (model, wrong) = on_both(verdicts_are_three_valued, &SignBlind);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert!(
        broken_statement(&wrong).is_some_and(|statement| statement.starts_with("rules 5.")),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}

/// The law of a rule's sign, 4.5 of the rules page, holds on the model, and fails on an implementation that says every rule holds on smaller graphs.
///
/// Scenario: `a_rule_holds_where_its_sign_says` runs over the seeds 0 to 1999, its strategy `strategy::rule` on `strategy::graph` with certain edges alone, on the model, and on `EveryRuleOnSmaller`.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on `EveryRuleOnSmaller` it is broken at 4.5 of the rules page, on smaller graphs, and exits `1`.
#[test]
fn a_rule_s_sign_holds_on_the_model_and_fails_on_a_sign_that_every_rule_holds_on_smaller_graphs() {
    let (model, wrong) = on_both(a_rule_holds_where_its_sign_says, &EveryRuleOnSmaller);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(
        broken_statement(&wrong),
        Some("rules 4.5, on smaller graphs"),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}

/// The law of the algebra of selectors, sections 2 and 3 of the selector page, holds on the model, and fails on an implementation whose dependents follow each edge forwards.
///
/// Scenario: `selectors_are_an_algebra` runs over the seeds 0 to 1999, its strategy two of `strategy::selector` on `strategy::graph` with certain edges alone, on the model, and on `ForwardDependents`.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on `ForwardDependents` it is broken at 3.6 of the selector page, the mirror pair, and exits `1`.
#[test]
fn the_algebra_of_selectors_holds_on_the_model_and_fails_on_dependents_that_follow_edges_forwards()
{
    let (model, wrong) = on_both(selectors_are_an_algebra, &ForwardDependents);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(broken_statement(&wrong), Some("selector 3.6"), "{wrong:?}");
    assert_eq!(wrong.exit(), 1);
}

/// The algebra's mirror pair of imports and importers, 3.14 of the selector page, fails on an implementation whose importers are the imports.
///
/// Scenario: `selectors_are_an_algebra` runs over the seeds 0 to 1999, its strategy two of `strategy::selector` on `strategy::graph` with certain edges alone, on the implementation of `names.rs` whose importers of a set are its imports.
///
/// Expected behavior:
/// - it is broken at 3.14 of the selector page, the mirror pair of imports and importers, and exits `1`.
#[test]
fn the_algebra_of_selectors_fails_on_importers_that_are_the_imports() {
    let wrong = check(SEEDS, |random| {
        selectors_are_an_algebra(&WrongHop(Hop::Importers), random)
    });

    assert_eq!(broken_statement(&wrong), Some("selector 3.14"), "{wrong:?}");
    assert_eq!(wrong.exit(), 1);
}

/// The law of what the unit graph proves, section 6 of the rules page, holds on the model, and fails on an implementation that judges every rule on the unit graph.
///
/// Scenario: `the_unit_graph_proves_kept_alone` runs over the seeds 0 to 1999, its strategy `strategy::rule` on `strategy::graph` with units and certain and possible edges, on the model, and on `EveryRuleOnUnits`.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on `EveryRuleOnUnits` it is broken at a statement of section 6 of the rules page, and exits `1`.
#[test]
fn what_the_unit_graph_proves_holds_on_the_model_and_fails_on_a_unit_graph_asked_of_every_rule() {
    let (model, wrong) = on_both(the_unit_graph_proves_kept_alone, &EveryRuleOnUnits);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert!(
        broken_statement(&wrong).is_some_and(|statement| statement.starts_with("rules 6.")),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}

/// The law of order, 8.1 of the rules page, and 3.5 to 3.7 of the graph page, holds on the model, and fails on an implementation whose chains follow the edges in the order given.
///
/// Scenario: `no_answer_depends_on_order` runs over the seeds 0 to 1999, its strategy `strategy::rule` on `strategy::graph` with certain and possible edges, each given again by `order::shuffled_rule` and `strategy::shuffled`, once in two the graph also compared with a head changed from it and both given again, on the model, and on `GivenOrder`.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on `GivenOrder` it is broken at 8.1 of the rules page, the judgment, or at 3.6 of the graph page, the chain, and exits `1`.
#[test]
fn no_answer_depends_on_order_on_the_model_and_one_does_on_chains_that_follow_the_order_given() {
    let (model, wrong) = on_both(no_answer_depends_on_order, &GivenOrder);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert!(
        matches!(
            broken_statement(&wrong),
            Some("rules 8.1, the judgment" | "graph 3.6, the chain")
        ),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}

/// The law of two graphs compared, section 7 of the rules page, holds on the model, and fails on an implementation that owes a head's breach only where the base has the same breach, proof and all.
///
/// Scenario: `a_head_is_compared_with_its_base_by_identity` runs over the seeds 0 to 1999, its strategy `strategy::rule` with a base of `strategy::graph` and a head of `strategy::changed`, on the model, and on `WholeBreach`.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on `WholeBreach` it is broken at 7.4 of the rules page, a breach whose proof differs on the base being owed, and exits `1`.
#[test]
fn two_graphs_compare_by_identity_on_the_model_and_not_on_a_comparison_of_whole_breaches() {
    let (model, wrong) = on_both(a_head_is_compared_with_its_base_by_identity, &WholeBreach);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(broken_statement(&wrong), Some("rules 7.4"), "{wrong:?}");
    assert_eq!(wrong.exit(), 1);
}

/// The law that a cut leaves out its edges alone holds on the model, and fails on an implementation blind to the cut and on one that follows the cut's edges into external packages.
///
/// Scenario: `a_cut_leaves_out_its_edges_alone` runs over the seeds 0 to 1999 on the model, on `WrongCut(Cuts::Blind)` and on `WrongCut(Cuts::FilesAlone)`.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on each wrong implementation it is broken at 1.35 of the rules page, and exits `1`.
#[test]
fn a_cut_holds_on_the_model_and_fails_on_a_reading_blind_to_it() {
    let (model, blind) = on_both(a_cut_leaves_out_its_edges_alone, &WrongCut(Cuts::Blind));
    let files_alone = check(SEEDS, |random| {
        a_cut_leaves_out_its_edges_alone(&WrongCut(Cuts::FilesAlone), random)
    });

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(broken_statement(&blind), Some("rules 1.35"), "{blind:?}");
    assert_eq!(blind.exit(), 1);
    assert_eq!(
        broken_statement(&files_alone),
        Some("rules 1.35"),
        "{files_alone:?}"
    );
    assert_eq!(files_alone.exit(), 1);
}

/// The law that an implementation lists every breach as the model does holds on the model, and fails on an implementation that reads every position of a rule alike.
///
/// Scenario: `lists_every_breach_as_the_model_does` runs over the seeds 0 to 1999, its strategy `strategy::rule` with a base of `strategy::graph` and a head of `strategy::changed`, on the model, and on `SignBlind`.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on `SignBlind` it is broken at a statement of section 5 or at 3.2 of the rules page, and exits `1`.
#[test]
fn listing_as_the_model_does_holds_on_the_model_and_fails_on_a_reading_blind_to_signs() {
    let (model, wrong) = on_both(lists_every_breach_as_the_model_does, &SignBlind);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert!(
        broken_statement(&wrong)
            .is_some_and(|statement| statement.starts_with("rules 5.") || statement == "rules 3.2"),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}

/// The law that a later point never follows fewer edges, 2.10 of the graph page, 3.8 and 3.16 of the selector page and 4.8 of the rules page, holds on the model, and each of its six checks fails on the implementation wrong for it alone.
///
/// Scenario: `a_later_point_never_follows_fewer_edges` runs over the seeds 0 to 1999, its strategy `strategy::rule` and `strategy::later`, and a selector of `strategy::selector` given whole to reach, to dependents, to imports and to importers up to a point of `strategy::followed` and up to `mentioned`, on `strategy::graph` with edges of each certainty, hop word and mechanism; on the model, and on each implementation of `points.rs`: one that swaps `at-import` and `mentioned` in the reaches it is asked, one that does so in the dependents, one in the imports, one in the importers, one that reads each point as a set of hop words in the rules that hold on smaller graphs, and one that does so in the rules that hold on larger graphs.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - the reaches' implementation is broken at selector 3.8, reach, and exits `1`;
/// - the dependents' implementation is broken at selector 3.8, dependents, and exits `1`;
/// - the imports' implementation is broken at selector 3.16, imports, and exits `1`;
/// - the importers' implementation is broken at selector 3.16, importers, and exits `1`;
/// - the smaller graphs' implementation is broken at rules 4.8, on smaller graphs, and exits `1`;
/// - the larger graphs' implementation is broken at rules 4.8, on larger graphs, and exits `1`.
#[test]
fn a_later_point_follows_no_fewer_edges_on_the_model_and_each_check_fails_where_it_alone_is_wrong()
{
    let model = check(SEEDS, |random| {
        a_later_point_never_follows_fewer_edges(&Model, random)
    });
    let wrong = [
        Check::Reach,
        Check::Dependents,
        Check::Imports,
        Check::Importers,
        Check::Smaller,
        Check::Larger,
    ]
    .map(|wrong| {
        check(SEEDS, |random| {
            a_later_point_never_follows_fewer_edges(&WrongFor(wrong), random)
        })
    });

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    let statements = wrong.each_ref().map(broken_statement);
    assert_eq!(
        statements,
        [
            Some("selector 3.8, reach"),
            Some("selector 3.8, dependents"),
            Some("selector 3.16, imports"),
            Some("selector 3.16, importers"),
            Some("rules 4.8, on smaller graphs"),
            Some("rules 4.8, on larger graphs"),
        ],
        "{wrong:?}"
    );
    assert_eq!(wrong.each_ref().map(Outcome::exit), [1, 1, 1, 1, 1, 1]);
}

/// The law that what a file names it reaches, 3.15 of the selector page and 1.15 of the rules page, holds on the model, and each of its three checks fails on the implementation wrong for it alone.
///
/// Scenario: `what_a_file_names_it_reaches` runs over the seeds 0 to 1999, its strategy a selector of `strategy::selector` given whole to imports, importers, reach and dependents, and a forbid with `direct = true` of `strategy::subject` and `strategy::selector`, on `strategy::graph` with test files and edges of each certainty, hop word and mechanism; on the model, and on each implementation of `names.rs`: one whose imports are the importers, one whose importers are the imports, and one whose forbids with `direct = true` breach where a file of the second set names a file of the member.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - the imports' implementation is broken at selector 3.15, imports, and exits `1`;
/// - the importers' implementation is broken at selector 3.15, importers, and exits `1`;
/// - the forbid's implementation is broken at rules 1.15, and exits `1`.
#[test]
fn what_a_file_names_it_reaches_on_the_model_and_each_check_fails_where_it_alone_is_wrong() {
    let model = check(SEEDS, |random| what_a_file_names_it_reaches(&Model, random));
    let wrong = [Hop::Imports, Hop::Importers, Hop::Direct].map(|hop| {
        check(SEEDS, |random| {
            what_a_file_names_it_reaches(&WrongHop(hop), random)
        })
    });

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(
        wrong.each_ref().map(broken_statement),
        [
            Some("selector 3.15, imports"),
            Some("selector 3.15, importers"),
            Some("rules 1.15"),
        ],
        "{wrong:?}"
    );
    assert_eq!(wrong.each_ref().map(Outcome::exit), [1, 1, 1]);
}

/// The law that what a file names it reaches compares up to one point: each of its three checks fails on the implementation that is right up to `mentioned` and wrong before it.
///
/// Scenario: `what_a_file_names_it_reaches` runs over the seeds 0 to 1999, on `strategy::graph` with test files and edges of each certainty, hop word and mechanism, on each implementation of `names.rs` whose names ignore their point: one whose imports name up to `mentioned` whatever point they are given, one whose importers do, and one whose forbids with `direct = true` judge what their members name up to `mentioned` whatever their rule's point, their sets read as the model reads them. A law that compared what a set names up to a point with what it reaches up to `mentioned`, or that drew its forbid up to `mentioned` alone, would hold on each.
///
/// Expected behavior:
/// - the imports' implementation is broken at selector 3.15, imports, and exits `1`;
/// - the importers' implementation is broken at selector 3.15, importers, and exits `1`;
/// - the forbid's implementation is broken at rules 1.15, and exits `1`.
#[test]
fn what_a_file_names_it_reaches_up_to_one_point_and_each_check_fails_on_names_that_ignore_their_point()
 {
    let wrong = [
        Hop::ImportsAtEveryPoint,
        Hop::ImportersAtEveryPoint,
        Hop::DirectAtEveryPoint,
    ]
    .map(|hop| {
        check(SEEDS, |random| {
            what_a_file_names_it_reaches(&WrongHop(hop), random)
        })
    });

    assert_eq!(
        wrong.each_ref().map(broken_statement),
        [
            Some("selector 3.15, imports"),
            Some("selector 3.15, importers"),
            Some("rules 1.15"),
        ],
        "{wrong:?}"
    );
    assert_eq!(wrong.each_ref().map(Outcome::exit), [1, 1, 1]);
}

/// The law that a rule that says nothing of tests never judges one, 1.12 and 6.5 of the rules page, holds on the model, and each of its two checks fails on the implementation wrong for it alone.
///
/// Scenario: `a_rule_that_says_nothing_never_judges_a_test` runs over the seeds 0 to 1999, its strategy `strategy::rule` made to say nothing of tests, on `strategy::graph` with test files and on the same graph with the edges of its test files changed by `strategy::rewired`; on the model, and on each implementation of `wrong/universe.rs`: one that judges every rule with the tests too, one whose graph joins two files wherever a test file stands between them, and one that makes a rule's unit graph from every file of the graph.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - the implementation that judges the tests is broken at rules 1.12, no test file, and exits `1`;
/// - the one that joins files across a test file is broken at rules 1.12, the edges of a test file, and exits `1`;
/// - the one whose unit graph holds every file is broken at rules 6.5, and exits `1`.
#[test]
fn a_rule_that_says_nothing_never_judges_a_test_on_the_model_and_each_check_fails_where_it_alone_is_wrong()
 {
    let model = check(SEEDS, |random| {
        a_rule_that_says_nothing_never_judges_a_test(&Model, random)
    });
    let wrong = [Judged::Tests, Judged::Bridged, Judged::Units].map(|judged| {
        check(SEEDS, |random| {
            a_rule_that_says_nothing_never_judges_a_test(&WrongUniverse(judged), random)
        })
    });

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(
        wrong.each_ref().map(broken_statement),
        [
            Some("rules 1.12, no test file"),
            Some("rules 1.12, the edges of a test file"),
            Some("rules 6.5"),
        ],
        "{wrong:?}"
    );
    assert_eq!(wrong.each_ref().map(Outcome::exit), [1, 1, 1]);
}

/// The law that a rule judges no file outside the universe that it names, 1.21 and 6.5 of the rules page, holds on the model, and each of its three checks fails on the implementation wrong for it alone.
///
/// Scenario: `a_rule_judges_no_file_outside_the_universe_that_it_names` runs over the seeds 0 to 1999, its strategy `strategy::rule` made to name its universe by a set of `strategy::named`, on `strategy::graph` with test files and on the same graph with the edges of the files that the set leaves out changed by `strategy::rewired`; on the model, and on each implementation of `wrong/universe.rs`: one that judges every rule on every file of the graph, one whose graph joins two files wherever a file outside the rule's universe stands between them, and one that makes a rule's unit graph from every file of the graph.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - the implementation that judges every file is broken at rules 1.21, no file outside the universe, and exits `1`;
/// - the one that joins files across a file outside the universe is broken at rules 1.21, the edges of a file outside the universe, and exits `1`;
/// - the one whose unit graph holds every file is broken at rules 6.5, of a universe that the rule names, and exits `1`.
#[test]
fn a_rule_judges_no_file_outside_the_universe_that_it_names_on_the_model_and_each_check_fails_where_it_alone_is_wrong()
 {
    let model = check(SEEDS, |random| {
        a_rule_judges_no_file_outside_the_universe_that_it_names(&Model, random)
    });
    let wrong = [Judged::Tests, Judged::Bridged, Judged::Units].map(|judged| {
        check(SEEDS, |random| {
            a_rule_judges_no_file_outside_the_universe_that_it_names(&WrongUniverse(judged), random)
        })
    });

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(
        wrong.each_ref().map(broken_statement),
        [
            Some("rules 1.21, no file outside the universe"),
            Some("rules 1.21, the edges of a file outside the universe"),
            Some("rules 6.5, of a universe that the rule names"),
        ],
        "{wrong:?}"
    );
    assert_eq!(wrong.each_ref().map(Outcome::exit), [1, 1, 1]);
}

/// The law that a wider universe is stricter or looser as the rule's form says, 4.11 and 4.12 of the rules page, holds on the model, and each of its two checks fails on the implementation wrong for it alone.
///
/// Scenario: `a_wider_universe_is_stricter_or_looser_as_the_form_says` runs over the seeds 0 to 1999, its strategy `strategy::rule` judged with each of two universes of `strategy::nested`, the second holding every file of the first, on `strategy::graph` with test files and certain and possible edges; on the model, and on each implementation of `wrong/wider.rs`: one whose forbids, acyclic rules and upper sides that name their universe judge the files that the set leaves out, and one whose lower sides with no subject do.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - the first implementation is broken at rules 4.11, stricter, and exits `1`;
/// - the second is broken at rules 4.11, looser, and exits `1`.
#[test]
fn a_wider_universe_is_stricter_or_looser_as_the_form_says_on_the_model_and_each_check_fails_where_it_alone_is_wrong()
 {
    let model = check(SEEDS, |random| {
        a_wider_universe_is_stricter_or_looser_as_the_form_says(&Model, random)
    });
    let wrong = [Row::Stricter, Row::Looser].map(|row| {
        check(SEEDS, |random| {
            a_wider_universe_is_stricter_or_looser_as_the_form_says(&WrongWider(row), random)
        })
    });

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(
        wrong.each_ref().map(broken_statement),
        [Some("rules 4.11, stricter"), Some("rules 4.11, looser")],
        "{wrong:?}"
    );
    assert_eq!(wrong.each_ref().map(Outcome::exit), [1, 1]);
}

/// Each law tells the cases that could fail from those that could not: on the model, some of its met cases could fail and some could not, and enough could.
///
/// Scenario: the members are the fourteen laws of `crate::laws`, each run on the model over the seeds 0 to 299.
///
/// Expected behavior:
/// - each holds with exit `0`, at least one in ten of its met cases able to fail;
/// - for each, fewer cases could fail than met its premise, so that a law that called every case telling would be seen.
#[test]
fn every_law_tells_the_cases_that_could_fail_from_those_that_could_not() {
    let members: [Law; 14] = [
        verdicts_are_three_valued,
        a_rule_holds_where_its_sign_says,
        selectors_are_an_algebra,
        the_unit_graph_proves_kept_alone,
        no_answer_depends_on_order,
        a_head_is_compared_with_its_base_by_identity,
        lists_every_breach_as_the_model_does,
        names_each_breach_in_its_canonical_form,
        a_later_point_never_follows_fewer_edges,
        what_a_file_names_it_reaches,
        a_rule_that_says_nothing_never_judges_a_test,
        a_rule_judges_no_file_outside_the_universe_that_it_names,
        a_wider_universe_is_stricter_or_looser_as_the_form_says,
        what_matches_nothing_is_read_from_the_head_and_no_edge,
    ];

    let outcomes: Vec<Outcome> = members
        .iter()
        .map(|law| check(0..300, |random| law(&Model, random)))
        .collect();

    for outcome in &outcomes {
        assert_eq!(outcome.exit(), 0, "{outcome:?}");
        assert!(
            matches!(outcome, Outcome::Held { met, telling, .. } if telling < met),
            "{outcome:?}"
        );
    }
}
