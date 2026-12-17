// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of the chain that proves an answer and of what a question reaches, each run on the model, where it holds, and on the implementations wrong for it.

use crate::laws::{
    Implementation, Model, Outcome, Random, a_chain_is_as_weak_as_its_weakest_hop,
    a_question_misses_nothing_that_the_code_could_load, a_witness_depends_on_no_order,
    a_witness_is_a_route_of_its_view, a_witness_is_the_first_of_the_shortest, check,
};

use super::super::wrong::chains::{Wrong, WrongChains};
use super::{Law, broken_statement, met};

/// The seeds that each run of a law covers.
const SEEDS: std::ops::Range<u64> = 0..1000;

/// Holds that `law` holds on the model, on cases enough of which could fail,
/// and is broken at the statement named on each of `wrong`.
fn assert_holds_on_the_model_alone(law: Law, wrong: &[(Wrong, &str)]) {
    let run = |implementation: &dyn Implementation| -> Outcome {
        check(SEEDS, |random: &mut Random| law(implementation, random))
    };
    let model = run(&Model);
    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    for (place, statement) in wrong {
        let outcome = run(&WrongChains(*place));
        assert_eq!(
            broken_statement(&outcome),
            Some(*statement),
            "{place:?}: {outcome:?}"
        );
        assert_eq!(outcome.exit(), 1, "{place:?}");
    }
}

/// A witness is a route of its view on the model, and the law fails where a hop is lost, a hop shows another edge, or nothing is avoided.
///
/// Scenario: `a_witness_is_a_route_of_its_view` runs over the seeds 0 to 999 on the model; on an implementation whose witness loses its first hop and keeps its start; on one whose hop shows the last of the edges that join its two files; and on one that avoids nothing.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on the first it is broken at 3.6 of the graph page, a walk, on the second at 3.11, and on the third at 3.16, and each exits `1`.
#[test]
fn a_witness_is_a_route_of_its_view_on_the_model_and_not_where_a_hop_is_wrong() {
    assert_holds_on_the_model_alone(
        a_witness_is_a_route_of_its_view,
        &[
            (Wrong::LosesTheFirstHop, "graph 3.6, a walk"),
            (Wrong::ShowsTheLastEdge, "graph 3.11"),
            (Wrong::AvoidsNothing, "graph 3.16"),
        ],
    );
}

/// A witness is the first of the shortest on the model, and the law fails where ties go to the last or the possible view is read alone.
///
/// Scenario: `a_witness_is_the_first_of_the_shortest` runs over the seeds 0 to 999 on the model; on an implementation whose witness is the last of the shortest routes; and on one that reads the possible view alone.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on the first it is broken at 3.5 and 3.6 of the graph page, and on the second at 3.14, and each exits `1`.
#[test]
fn a_witness_is_the_first_of_the_shortest_on_the_model_and_not_otherwise() {
    assert_holds_on_the_model_alone(
        a_witness_is_the_first_of_the_shortest,
        &[
            (Wrong::LastOfTheShortest, "graph 3.5 and 3.6"),
            (Wrong::PossibleViewAlone, "graph 3.14"),
        ],
    );
}

/// A witness depends on no order on the model, and the law fails where ties go by the order in which files were given.
///
/// Scenario: `a_witness_depends_on_no_order` runs over the seeds 0 to 999 on the model, and on an implementation whose witness is the first of the shortest routes by the order in which the graph's files and packages were given.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on the second it is broken at 3.15 of the graph page, and exits `1`.
#[test]
fn a_witness_depends_on_no_order_on_the_model_and_not_where_ties_go_as_given() {
    assert_holds_on_the_model_alone(
        a_witness_depends_on_no_order,
        &[(Wrong::FirstAsGiven, "graph 3.15")],
    );
}

/// A chain is as weak as its weakest hop on the model, and the law fails where an earlier point reads the possible view alone or a hop shows a certain edge before an earlier possible one.
///
/// Scenario: `a_chain_is_as_weak_as_its_weakest_hop` runs over the seeds 0 to 999 on the model; on an implementation that, up to a point before `mentioned`, reads the possible view alone; and on one whose hop shows a certain edge before a possible one, and only then goes by hop word, on graphs where a possible edge at an earlier word often stands beside a certain one.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on each of the others it is broken at 3.13 of the graph page, and exits `1`.
#[test]
fn a_chain_is_as_weak_as_its_weakest_hop_on_the_model_and_not_where_a_point_changes_the_view() {
    assert_holds_on_the_model_alone(
        a_chain_is_as_weak_as_its_weakest_hop,
        &[
            (Wrong::PossibleBelowMentioned, "graph 3.13"),
            (Wrong::CertainFirst, "graph 3.13"),
        ],
    );
}

/// A question misses nothing that the code could load on the model, and the law fails where it lists the certain graph's alone, calls every node certain, or no witness ends at a package.
///
/// Scenario: `a_question_misses_nothing_that_the_code_could_load` runs over the seeds 0 to 999 on the model; on an implementation whose reach and dependents hold the certain graph's nodes alone; on one that calls every node certain; and on one that gives no witness that ends at an external package.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on the first it is broken at 3.1 of the questions page, on the second at 3.2, and on the third at 3.15 of the graph page, and each exits `1`.
#[test]
fn a_question_misses_nothing_on_the_model_and_not_where_it_reads_one_graph_or_stops_short() {
    assert_holds_on_the_model_alone(
        a_question_misses_nothing_that_the_code_could_load,
        &[
            (Wrong::CertainAlone, "questions 3.1"),
            (Wrong::AllCertain, "questions 3.2"),
            (Wrong::NoPackageEnd, "graph 3.15"),
        ],
    );
}
