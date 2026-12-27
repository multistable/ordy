// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that each change can affect, and those that load one of its files as soon as they load, each told by one closure, and the quartiles and the sums that a typical change says of them, held equal to a plain recount on the reference model's graphs drawn from seeds.

use graph::Point as Up;
use graph::{Cut, Graph, Head};
use model::graph::{Certainty, Followed, Point, dependents};
use model::impact::test_module;
use model::laws::{Case, Outcome, change, check};
use ordy_impact::{Affected, Changes, NEEDED, Quartiles, Unknown};

use crate::drawn::{certainty as held, frozen};

/// The tests that one closure counts for each change, by the edges asked for, are those that a plain recount of each change finds by the same edges, and a typical change says the quartiles of the recount's.
///
/// Scenario: over the seeds 0 to 1999, the head of a change drawn by `laws::change`, and up to twelve changes drawn from its files, each of one file or more; and, for each change, the model's test modules among the dependents of its files on the certain graph followed up to `loaded`, on the possible graph followed up to `loaded`, and on the certain graph followed up to `at-import`.
///
/// Expected behavior:
/// - each change, in the order read, counts the tests that the recount finds by each of the three;
/// - a typical change says the quartiles of the first of the three and of the third, each the recount's at the rank of its quarter of them, rounded up, and the sum of each recount, where the head holds a test module and ten changes or more are read; and `no_tests` or `few` otherwise;
/// - the outcome holds, so that one change in ten or more is affected by a test.
#[test]
fn one_closure_counts_the_tests_that_a_plain_recount_of_each_change_finds() {
    let outcome = check(0..2000, |random| {
        let drawn = change(random).head;
        let files: Vec<String> = drawn.files().to_vec();
        let changes: Vec<Vec<String>> = (0..random.below(13))
            .map(|_| {
                let picked = files.iter().filter(|_| random.one_in(3));
                let mut paths: Vec<String> = picked.cloned().collect();
                paths.extend(random.pick(&files).cloned());
                paths
            })
            .filter(|paths| !paths.is_empty())
            .collect();
        let kept = frozen(&drawn);
        let head: Graph<'_, Head> = Graph::of(&kept);
        let mut read = Changes::new(&head);
        for paths in &changes {
            let _ = read.read(paths);
        }

        let asked = [
            (Certainty::Certain, Point::Loaded, Up::Loaded),
            (Certainty::Possible, Point::Loaded, Up::Loaded),
            (Certainty::Certain, Point::AtImport, Up::AtImport),
        ];
        let mut counts = Vec::new();
        for (certainty, point, up) in asked {
            let edges = drawn.followed(certainty, &Followed::up_to(point));
            let recounted: Vec<u64> = changes
                .iter()
                .map(|paths| {
                    let reached = dependents(&paths.iter().cloned().collect(), &edges);
                    let tests = reached.iter().filter(|file| test_module(file)).count();
                    u64::try_from(tests).unwrap_or(u64::MAX)
                })
                .collect();
            let counted = read.affected((held(certainty), up), &Cut::of([]));
            if counted != recounted {
                return Err(format!(
                    "{certainty:?}, {point:?}: {counted:?}, {recounted:?} of {changes:?} on {drawn:?}"
                ));
            }
            counts.push(recounted);
        }
        let quartiles = |counts: &[u64]| {
            let mut sorted = counts.to_vec();
            sorted.sort_unstable();
            let at = |quarter: usize| sorted[(quarter * sorted.len()).div_ceil(4) - 1];
            Quartiles {
                lower: at(1),
                median: at(2),
                upper: at(3),
                sum: counts.iter().sum(),
            }
        };
        let affect = match (
            files.iter().any(|file| test_module(file)),
            changes.len() < NEEDED,
        ) {
            (false, _) => Err(Unknown::NoTests),
            (true, true) => Err(Unknown::Few),
            (true, false) => Ok(Affected {
                loaded: quartiles(&counts[0]),
                at_import: quartiles(&counts[2]),
            }),
        };
        let typical = read.typical();
        if typical.affect != affect {
            return Err(format!(
                "{typical:?}, {affect:?} of {changes:?} on {drawn:?}"
            ));
        }
        Ok(Case {
            met: !changes.is_empty(),
            could_fail: counts.iter().flatten().any(|count| *count > 0),
        })
    });

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}
