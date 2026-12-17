// SPDX-License-Identifier: MIT OR Apache-2.0
//! The harness, held like a guard: a planted difference is red, a run that judged nothing is no pass, a law that miscounts is no pass, and a crash is a failed tool.

use std::cell::Cell;

use crate::laws::{Case, Model, Outcome, Random, check, verdicts_are_three_valued};

use super::plants::signs_miscounted;
use super::wrong::Crashing;

/// Returns a property that counts its calls in `calls` and gives, for each,
/// what `case` gives for the number of calls before it: the cases run in
/// the order of their seeds, so that number is the case's place.
fn counted<'c>(
    calls: &'c Cell<u64>,
    case: impl Fn(u64) -> Result<Case, String> + 'c,
) -> impl Fn(&mut Random) -> Result<Case, String> + 'c {
    move |_| {
        let at = calls.get();
        calls.set(at + 1);
        case(at)
    }
}

/// A property whose cases hold, enough of those that met its premise able to fail, passes, exits `0`, and counts its cases, those that met its premise and those that could have failed.
///
/// Scenario: a property that is vacuous on its first, fourth, seventh and tenth case, could have failed on its second, fifth and eighth, and met its premise with nothing that could fail on the others, is run over the seeds 0 to 9.
///
/// Expected behavior:
/// - the outcome is held, of 10 cases, 6 of which met the premise and 3 could have failed;
/// - it exits `0`, and passes.
#[test]
fn a_property_whose_cases_hold_passes_with_exit_zero() {
    let calls = Cell::new(0);

    let outcome = check(
        0..10,
        counted(&calls, |at| {
            Ok(match at % 3 {
                0 => Case::VACUOUS,
                1 => Case::TELLING,
                _ => Case::MET,
            })
        }),
    );

    assert_eq!(
        outcome,
        Outcome::Held {
            cases: 10,
            met: 6,
            telling: 3
        }
    );
    assert_eq!((outcome.exit(), outcome.passes()), (0, true));
}

/// A run in which fewer than one in ten of the cases that met the premise could have failed is thin, and no pass: it exits `2`; one in ten exactly passes.
///
/// Scenario: a property whose first case could have failed, and whose every other case met its premise with nothing that could fail, is run over the seeds 0 to 9, then 0 to 10.
///
/// Expected behavior:
/// - over 10 cases, 1 able to fail in 10 that met the premise, the outcome is held, exits `0` and passes;
/// - over 11 cases, 1 in 11, the outcome is thin, of 11 cases, 11 met and 1 telling, exits `2` and does not pass.
#[test]
fn a_run_with_too_few_cases_that_could_fail_is_thin_and_exits_two() {
    let (ten, eleven) = (Cell::new(0), Cell::new(0));
    let first_telling = |at: u64| Ok(if at == 0 { Case::TELLING } else { Case::MET });

    let at_the_share = check(0..10, counted(&ten, first_telling));
    let below_it = check(0..11, counted(&eleven, first_telling));

    assert_eq!(
        (&at_the_share, at_the_share.exit(), at_the_share.passes()),
        (
            &Outcome::Held {
                cases: 10,
                met: 10,
                telling: 1
            },
            0,
            true
        )
    );
    assert_eq!(
        (&below_it, below_it.exit(), below_it.passes()),
        (
            &Outcome::Thin {
                cases: 11,
                met: 11,
                telling: 1
            },
            2,
            false
        )
    );
}

/// A planted difference is red: the first seed whose case breaks the law is named, with what it found, and the run exits `1`.
///
/// Scenario: a property planted to break on its eighth and tenth case, the seeds 7 and 9, and to hold on every other, is run over the seeds 0 to 19.
///
/// Expected behavior:
/// - the outcome is broken at the seed 7, with what the case found;
/// - no case runs after it: the property was called 8 times;
/// - it exits `1`, and does not pass.
#[test]
fn a_planted_difference_is_broken_at_its_first_seed_with_exit_one() {
    let calls = Cell::new(0);

    let outcome = check(
        0..20,
        counted(&calls, |at| {
            if at == 7 || at == 9 {
                Err(format!("planted at {at}"))
            } else {
                Ok(Case::TELLING)
            }
        }),
    );

    assert_eq!(
        outcome,
        Outcome::Broken {
            seed: 7,
            found: "planted at 7".to_owned()
        }
    );
    assert_eq!(calls.get(), 8);
    assert_eq!((outcome.exit(), outcome.passes()), (1, false));
}

/// A range of seeds that is empty or reversed runs no case, and is no pass: it exits `2`.
///
/// Scenario: a property that would hold on every case is run over the seeds 5 to 5, which is empty, and 9 to 3, which is reversed.
///
/// Expected behavior:
/// - the empty range gives no seed, from 5 to 5, and the reversed one no seed, from 9 to 3;
/// - the property is never called;
/// - each exits `2`, and neither passes.
#[test]
fn an_empty_or_reversed_range_of_seeds_is_no_pass_and_exits_two() {
    let calls = Cell::new(0);
    let (start, end) = (9, 3);

    let empty = check(5..5, counted(&calls, |_| Ok(Case::TELLING)));
    let reversed = check(start..end, counted(&calls, |_| Ok(Case::TELLING)));

    assert_eq!(
        (&empty, &reversed),
        (
            &Outcome::NoSeed { start: 5, end: 5 },
            &Outcome::NoSeed { start: 9, end: 3 }
        )
    );
    assert_eq!(calls.get(), 0);
    assert_eq!([empty.exit(), reversed.exit()], [2, 2]);
    assert_eq!([empty.passes(), reversed.passes()], [false, false]);
}

/// A property whose every case meets no premise of its law judged nothing, and is no pass: it exits `2`.
///
/// Scenario: a property that is vacuous on every case is run over the seeds 0 to 49.
///
/// Expected behavior:
/// - the outcome is vacuous, of 50 cases;
/// - it exits `2`, and does not pass.
#[test]
fn a_property_that_meets_no_premise_is_no_pass_and_exits_two() {
    let outcome = check(0..50, |_| Ok(Case::VACUOUS));

    assert_eq!(outcome, Outcome::Vacuous { cases: 50 });
    assert_eq!((outcome.exit(), outcome.passes()), (2, false));
}

/// A crash, of the property or of the implementation it asks, is a failed tool at its seed, never a pass: it exits `2`.
///
/// Scenario: a property that crashes on its fourth case, the seed 3, saying `the property crashed`, is run over the seeds 0 to 9; then `verdicts_are_three_valued` is run over the seeds 0 to 9 on an implementation whose judge crashes, saying `the judge crashed`.
///
/// Expected behavior:
/// - the property's crash is named at the seed 3, with what it said;
/// - the implementation's crash is named at the seed 0, the first case, with what it said;
/// - each exits `2`, and neither passes.
#[test]
fn a_crash_of_the_property_or_of_the_implementation_is_a_failed_tool_with_exit_two() {
    let calls = Cell::new(0);

    let of_the_property = check(
        0..10,
        counted(&calls, |at| {
            assert!(at != 3, "the property crashed");
            Ok(Case::TELLING)
        }),
    );
    let of_the_implementation = check(0..10, |random| verdicts_are_three_valued(&Crashing, random));

    assert_eq!(
        of_the_property,
        Outcome::Crashed {
            seed: 3,
            said: "the property crashed".to_owned()
        }
    );
    assert_eq!(
        of_the_implementation,
        Outcome::Crashed {
            seed: 0,
            said: "the judge crashed".to_owned()
        }
    );
    assert_eq!(
        [of_the_property.exit(), of_the_implementation.exit()],
        [2, 2]
    );
    assert_eq!(
        [of_the_property.passes(), of_the_implementation.passes()],
        [false, false]
    );
}

/// A case that says it could fail where it met no premise is a miscount, at its seed, and no pass: it exits `2`.
///
/// Scenario: a property whose first two cases could have failed, and whose third says that it could fail with no premise met, is run over the seeds 0 to 9.
///
/// Expected behavior:
/// - the outcome is miscounted at the seed 2, and no case runs after it: the property was called 3 times;
/// - it exits `2`, and does not pass.
#[test]
fn a_case_that_could_fail_with_no_premise_met_is_a_miscount_and_exits_two() {
    let calls = Cell::new(0);

    let outcome = check(
        0..10,
        counted(&calls, |at| {
            Ok(if at == 2 {
                Case {
                    met: false,
                    could_fail: true,
                }
            } else {
                Case::TELLING
            })
        }),
    );

    assert_eq!(
        (&outcome, calls.get()),
        (&Outcome::Miscounted { seed: 2 }, 3)
    );
    assert_eq!((outcome.exit(), outcome.passes()), (2, false));
}

/// A law that says a case could fail where it met no premise is miscounted, and no pass: it exits `2`.
///
/// Scenario: the planted law that is the sign's law but says of each case that met no premise that it could fail is run on the model over the seeds 0 to 299.
///
/// Expected behavior:
/// - the run is miscounted at the first such case, exits `2`, and does not pass.
#[test]
fn a_law_that_counts_a_case_with_no_premise_as_able_to_fail_is_miscounted() {
    let outcome = check(0..300, |random| signs_miscounted(&Model, random));

    assert!(matches!(outcome, Outcome::Miscounted { .. }), "{outcome:?}");
    assert_eq!((outcome.exit(), outcome.passes()), (2, false));
}
