// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of sets that hold packages or units, of a set to avoid, and of the sign of a rule whose sets are wider, each run on the model, where it holds, and on the implementations wrong for it.

use crate::laws::{
    Implementation, Model, Outcome, Random, a_route_passes_nothing_of_the_set_that_it_avoids,
    a_rule_of_wider_sets_holds_where_its_sign_says, a_set_depends_on_no_order, check,
    sets_that_hold_packages_are_an_algebra, the_written_form_reads_back,
    units_and_files_go_there_and_back,
};

use super::super::wrong::sets::{Wrong, WrongSets};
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
        let outcome = run(&WrongSets(*place));
        assert_eq!(
            broken_statement(&outcome),
            Some(*statement),
            "{place:?}: {outcome:?}"
        );
        assert_eq!(outcome.exit(), 1, "{place:?}");
    }
}

/// The algebra of sets that hold external packages holds on the model, and fails where a package is left out of a reach or of what is imported.
///
/// Scenario: `sets_that_hold_packages_are_an_algebra` runs over the seeds 0 to 999, on trees whose files name packages of dotted names, on the model, on an implementation whose reach holds no package that its argument does not, and on one by whose importers no package is imported.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on the first it is broken at 3.18 of the selector page, the packages of a reach, and on the second at 3.14, the mirror pair of imports and importers, and each exits `1`.
#[test]
fn sets_that_hold_packages_are_an_algebra_on_the_model_and_not_where_packages_are_left_out() {
    assert_holds_on_the_model_alone(
        sets_that_hold_packages_are_an_algebra,
        &[
            (Wrong::ReachesNoPackage, "selector 3.18"),
            (Wrong::ImportedByNone, "selector 3.14"),
        ],
    );
}

/// A route passes nothing of the set that it avoids on the model, and the law fails where a set to avoid is read otherwise.
///
/// Scenario: `a_route_passes_nothing_of_the_set_that_it_avoids` runs over the seeds 0 to 999 on the model; on an implementation that avoids nothing; on one that leaves out an avoided node where a route's last is it; and on one whose routes start at no avoided node.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on each of the three it is broken at 3.21 and 3.22 of the selector page, and exits `1`.
#[test]
fn a_route_avoids_a_set_on_the_model_and_the_law_fails_on_each_other_reading_of_it() {
    let statement = "selector 3.21 and 3.22";
    assert_holds_on_the_model_alone(
        a_route_passes_nothing_of_the_set_that_it_avoids,
        &[
            (Wrong::AvoidsNothing, statement),
            (Wrong::LeavesOutTheLast, statement),
            (Wrong::StartsAtNoneAvoided, statement),
        ],
    );
}

/// Units and files go there and back on the model, and the law fails where either gives another sort or another set.
///
/// Scenario: `units_and_files_go_there_and_back` runs over the seeds 0 to 999 on the model, and on an implementation whose units of a set are its files, one whose units of a set of units are none, one whose files of a set keep its packages and one whose union of two sets of units is a set of files.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on the four it is broken at 7.1, at 7.2, at 7.3 and 7.4, and at 2.5 of the selector page, and each exits `1`.
#[test]
fn units_and_files_go_there_and_back_on_the_model_and_not_on_another_sort_or_set() {
    assert_holds_on_the_model_alone(
        units_and_files_go_there_and_back,
        &[
            (Wrong::UnitsAreFiles, "selector 7.1"),
            (Wrong::NoUnitsOfUnits, "selector 7.2"),
            (Wrong::FilesKeepPackages, "selector 7.3 and 7.4"),
            (Wrong::UnitsJoinAsFiles, "selector 2.5"),
        ],
    );
}

/// A set depends on no order on the model, and the law fails on one that holds the first package given alone.
///
/// Scenario: `a_set_depends_on_no_order` runs over the seeds 0 to 999 on the model, and on an implementation whose sets hold no package but the first that the graph gives.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on the other it is broken at 1.5 of the selector page, and exits `1`.
#[test]
fn a_set_depends_on_no_order_on_the_model_and_does_on_the_first_package_given() {
    assert_holds_on_the_model_alone(
        a_set_depends_on_no_order,
        &[(Wrong::FirstPackage, "selector 1.5")],
    );
}

/// A rule whose sets hold globs, units, files and sets to avoid holds where its sign says on the model, and not where its sign reads no set to avoid.
///
/// Scenario: `a_rule_of_wider_sets_holds_where_its_sign_says` runs over the seeds 0 to 999 on the model, and on an implementation whose sign of a rule is that of the rule with no set to avoid.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on the other it is broken at 4.5 of the rules page, on larger graphs, and exits `1`.
#[test]
fn a_rule_of_wider_sets_holds_where_its_sign_says_and_not_where_the_sign_reads_no_set_to_avoid() {
    assert_holds_on_the_model_alone(
        a_rule_of_wider_sets_holds_where_its_sign_says,
        &[(Wrong::SignOfNoneAvoided, "rules 4.5, on larger graphs")],
    );
}

/// The written form reads back on the model, and the law fails where a text is read or written as another selector.
///
/// Scenario: `the_written_form_reads_back` runs over the seeds 0 to 999 on the model, and on implementations that read an intersection with its operands swapped, write a first operand with no parentheses, read a relative path from the top, read a reach with no set to avoid, and write a call with no point.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on the five it is broken at 8.27, at 8.27, at 8.25, at 8.27 and at 8.28 of the selector page, and each exits `1`.
#[test]
fn the_written_form_reads_back_on_the_model_and_not_where_another_selector_is_read_or_written() {
    assert_holds_on_the_model_alone(
        the_written_form_reads_back,
        &[
            (Wrong::SwapsWhatItReads, "selector 8.27"),
            (Wrong::NoParentheses, "selector 8.27"),
            (Wrong::ReadsFromTheTop, "selector 8.25"),
            (Wrong::ReadsNoAvoided, "selector 8.27"),
            (Wrong::WritesNoPoint, "selector 8.28"),
        ],
    );
}
