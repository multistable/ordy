// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line of a profile that says how many tests a typical change can affect, or why that is not known; and the line under it that says what it would be without what a cut takes.

use formats::{Affect, Assumed, AtImport, Outcome, Output, Typical, Unknown};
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

/// Returns the quartiles `loaded` of a typical change, adding up to `sum`, with `soon` of those as soon as they load, adding up to `sooner`.
fn summed(loaded: [u64; 3], sum: u64, soon: [u64; 3], sooner: u64) -> Affect {
    let [lower_quartile, median, upper_quartile] = loaded;
    let [low, at, high] = soon;
    Affect::Quartiles {
        lower_quartile,
        median,
        upper_quartile,
        sum: Some(sum),
        at_import: AtImport {
            lower_quartile: low,
            median: at,
            upper_quartile: high,
            sum: Some(sooner),
        },
    }
}

/// Returns the lines that a cut of `imports` imports from `from` to `to` adds to the rendering of a profile of 2,000 test files whose typical change of 60 changes and 1,999 tests is `real`, and would be `assumed` without them.
fn added(real: &Affect, [from, to]: [&str; 2], imports: u64, assumed: Affect) -> Vec<String> {
    let typical = |affect| Typical {
        changes: 60,
        tests: 1_999,
        affect,
    };
    let rendered = |assumed: Option<Assumed>| {
        let mut held = profile((20, 2_000), 0, &[], unread(&[], &[]));
        held.impact = Some(typical(real.clone()));
        held.assumed = assumed;
        let result = held.value();
        let outcome = Outcome::Result {
            args: Map::new(),
            result,
        };
        render(&Output::new("ordy profile", outcome, Vec::new()))
    };
    let plain = rendered(None);
    let cut = rendered(Some(Assumed {
        from: from.to_owned(),
        to: to.to_owned(),
        imports,
        impact: typical(assumed),
    }));
    let kept: Vec<&str> = plain.lines().collect();
    cut.lines()
        .filter(|line| !kept.contains(line))
        .map(str::to_owned)
        .collect()
}

/// Under the typical change, a cut says at least how many tests a typical change would affect without what it takes, and by how much less on average, in whole percent; or that it takes away no imports; and nothing where the typical change is not known.
///
/// Scenario: a profile's typical change of 60 changes and 1,999 tests is rendered beside a cut from `test` to `src`: of 39 imports, medians 1,500 and 1,200 falling to 1,400 and 1,100, sums 90,000 and 72,000 falling to 81,900 and 64,800; of 1 import, sums of 1,000 falling to 985 and to 999; of 2 imports, sums of 1,000 falling to 986 and of 0 staying 0; of 4 imports, sums of 1,000 falling to 1 and to 0; of 0 imports, from `a` and an escape character and `b`; of 0 imports from `tests` to `tests`, where an import between two test files stays; and of 3 imports where the change is `few`.
///
/// Expected behavior:
/// - the first adds the line `without these 39 imports, at least 1,400 of 1,999, 1,100 of them as soon as they load (on average up to 9% and 10% fewer)`;
/// - the second reads `this import` and `2%` and `1%`: 1.5 rounds up, and a fall of 0.1 reads 1, never 0;
/// - the third reads `1%`, 1.4 rounded down, and `0%`, where the real sum is 0;
/// - the fourth reads `99%`, a fall short of the whole never 100, and `100%`, the whole;
/// - the fifth adds `this cut takes away no imports from a\u001bb to src, so nothing changes`, the escape written out;
/// - the sixth adds `this cut takes away no imports from tests to tests, so nothing changes`, which holds though a file of the first set imports a file of the second;
/// - the seventh adds no line.
#[test]
fn a_cut_says_the_typical_change_without_what_it_takes_or_that_it_takes_nothing() {
    let real = summed([2, 1_500, 1_800], 90_000, [1, 1_200, 1_300], 72_000);
    let thousand = summed([0, 1, 2], 1_000, [0, 1, 2], 1_000);
    let few = Affect::Unknown(Unknown::Few);

    let sets = ["test", "src"];
    let thirty_nine = added(
        &real,
        sets,
        39,
        summed([1, 1_400, 1_700], 81_900, [1, 1_100, 1_200], 64_800),
    );
    let one = added(&thousand, sets, 1, summed([0, 1, 2], 985, [0, 1, 2], 999));
    let real_none = summed([0, 1, 2], 1_000, [0, 0, 0], 0);
    let two = added(&real_none, sets, 2, summed([0, 1, 2], 986, [0, 0, 0], 0));
    let all = added(&thousand, sets, 4, summed([0, 0, 0], 1, [0, 0, 0], 0));
    let nothing = added(&thousand, ["a\u{1b}b", "src"], 0, thousand.clone());
    let overlapping = added(&thousand, ["tests", "tests"], 0, thousand.clone());
    let unknown = added(&few, sets, 3, few.clone());

    assert_eq!(
        thirty_nine,
        [
            "  without these 39 imports, at least 1,400 of 1,999, 1,100 of them as soon as they load (on average up to 9% and 10% fewer)"
        ]
    );
    assert_eq!(
        one,
        [
            "  without this import, at least 1 of 1,999, 1 of them as soon as they load (on average up to 2% and 1% fewer)"
        ]
    );
    assert_eq!(
        two,
        [
            "  without these 2 imports, at least 1 of 1,999, 0 of them as soon as they load (on average up to 1% and 0% fewer)"
        ]
    );
    assert_eq!(
        all,
        [
            "  without these 4 imports, at least 0 of 1,999, 0 of them as soon as they load (on average up to 99% and 100% fewer)"
        ]
    );
    assert_eq!(
        nothing,
        ["  this cut takes away no imports from a\\u001bb to src, so nothing changes"]
    );
    assert_eq!(
        overlapping,
        ["  this cut takes away no imports from tests to tests, so nothing changes"]
    );
    assert!(unknown.is_empty(), "{unknown:?}");
}
