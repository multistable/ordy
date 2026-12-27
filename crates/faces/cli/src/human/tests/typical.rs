// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line of a profile that says how many tests a typical change can affect, or why that is not known.

use formats::{Affect, AtImport, Outcome, Output, Typical, Unknown};
use serde_json::Map;

use super::made::{profile, unread};
use crate::render;

/// Returns the line under the files of a profile of 2,000 test files that says `affect` of `changes` changes and `tests` tests.
fn said(changes: u64, tests: u64, affect: Affect) -> String {
    let mut held = profile((20, 2_000), 0, &[], unread(&[], &[]));
    held.impact = Some(Typical {
        changes,
        tests,
        affect,
    });
    let result = held.value();
    let rendered = render(&Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result,
        },
        Vec::new(),
    ));
    rendered.lines().nth(2).unwrap_or_default().to_owned()
}

/// A typical change is said with its median, at least, and the median of those that load one of its files as soon as they load, the changes and the tests grouped by thousands, and each reason why it is not known in its own words, one change in the singular.
///
/// Scenario: profiles of 2,000 test files are rendered, each saying of a typical change in turn: quartiles of 2, 1,500 and 1,800 of 1,999 tests over 60 changes, and of 1, 1,200 and 1,300 of them as soon as they load, six figures that differ; and a median of 1 of 1, all of them; `cut` after 4 changes and after 1; `few`, of 3 and of 1; `no_tests`; and `later`, a word that this version does not know.
///
/// Expected behavior:
/// - the third line is, in turn, each line below, word for word.
#[test]
fn a_typical_change_is_said_with_its_median_or_why_it_is_not_known() {
    let quartiles = |[lower_quartile, median, upper_quartile]: [u64; 3],
                     [low, at, high]: [u64; 3]| {
        Affect::Quartiles {
            lower_quartile,
            median,
            upper_quartile,
            sum: None,
            at_import: AtImport {
                lower_quartile: low,
                median: at,
                upper_quartile: high,
                sum: None,
            },
        }
    };
    let unknown = |why| Affect::Unknown(why);

    assert_eq!(
        said(60, 1_999, quartiles([2, 1_500, 1_800], [1, 1_200, 1_300])),
        "  a typical change can affect at least 1,500 of 1,999 test modules, 1,200 of them as soon as they load (last 60 merged changes)"
    );
    assert_eq!(
        said(12, 1, quartiles([0, 1, 1], [0, 1, 1])),
        "  a typical change can affect at least 1 of 1 test module, 1 of them as soon as they load (last 12 merged changes)"
    );
    assert_eq!(
        said(4, 9, unknown(Unknown::Cut)),
        "  a typical change: not known, the history here is cut after 4 merged changes to source files, and 10 are needed"
    );
    assert_eq!(
        said(1, 9, unknown(Unknown::Cut)),
        "  a typical change: not known, the history here is cut after 1 merged change to source files, and 10 are needed"
    );
    assert_eq!(
        said(3, 9, unknown(Unknown::Few)),
        "  a typical change: not known, 3 merged changes to source files were found, and 10 are needed"
    );
    assert_eq!(
        said(1, 9, unknown(Unknown::Few)),
        "  a typical change: not known, 1 merged change to source files was found, and 10 are needed"
    );
    assert_eq!(
        said(12, 0, unknown(Unknown::NoTests)),
        "  a typical change: not known, there is no test module"
    );
    assert_eq!(
        said(12, 9, unknown(Unknown::Other("later".to_owned()))),
        "  a typical change: not known"
    );
}
