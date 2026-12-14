// SPDX-License-Identifier: MIT OR Apache-2.0
//! The law of what matches nothing, run on the model, where it holds, and on each implementation of `wrong/declared.rs`, where the one check that it is wrong for is seen to fail; the law that lists as the model does, on what matches nothing found otherwise; and the shares of what the law's strategies draw.

use crate::graph::Graph;
use crate::laws::tests::wrong::declared::{Raised, WrongDeclared};
use crate::laws::{
    Implementation, Mix, Model, Outcome, Random, check,
    finds_what_matches_nothing_as_the_model_does, graph, lacking,
    lists_every_breach_as_the_model_does, no_answer_depends_on_order, rule,
    what_matches_nothing_is_read_from_the_head_and_no_edge,
};
use crate::rules::Unmatched;

use super::{SEEDS, broken_statement, met};

/// The law that what of a declaration matches nothing is read from the head and from no edge, 1.25 and 7.5 of the rules page, holds on the model, and each of its three checks fails on the implementation wrong for it alone.
///
/// Scenario: `what_matches_nothing_is_read_from_the_head_and_no_edge` runs over the seeds 0 to 1999, its strategy a rule of `strategy::beside_outside`, whose subject may hold an external package or missing names at either sign, drawn on a graph of `strategy::graph`, a head and a base that `strategy::lacking` each make from it, and the head with other edges; on the model, and on each implementation of `wrong/declared.rs`: one whose rules match nothing, too, where their subject names no file by the edges of the graph in hand; one that raises what matches nothing on the base with the head's; and one that reads a kind as naming no file, so that a rule whose subject names files by a kind alone matches nothing.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - the first implementation is broken at rules 1.25, no edge, and exits `1`;
/// - the second is broken at rules 7.5, and exits `1`;
/// - the third is broken at rules 1.25, no member, and exits `1`.
#[test]
fn what_matches_nothing_is_read_from_the_head_and_no_edge_on_the_model_and_each_check_fails_where_it_alone_is_wrong()
 {
    let model = check(SEEDS, |random| {
        what_matches_nothing_is_read_from_the_head_and_no_edge(&Model, random)
    });
    let wrong = [Raised::ByTheEdges, Raised::OfTheBase, Raised::KindsUnread].map(|raised| {
        check(SEEDS, |random| {
            what_matches_nothing_is_read_from_the_head_and_no_edge(&WrongDeclared(raised), random)
        })
    });

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(
        wrong.each_ref().map(broken_statement),
        [
            Some("rules 1.25, no edge"),
            Some("rules 7.5"),
            Some("rules 1.25, no member"),
        ],
        "{wrong:?}"
    );
    assert_eq!(wrong.each_ref().map(Outcome::exit), [1, 1, 1]);
}

/// The law that an implementation lists as the model does holds what it finds to match nothing against the model's, on its graphs and on a graph that lacks files, and the law of order holds it whatever order a rule is given in; each fails on the implementation wrong for it alone.
///
/// Scenario: `lists_every_breach_as_the_model_does` runs over the seeds 0 to 1999 on two implementations of `wrong/declared.rs`, whose judgments and comparisons are the model's: one that reads a kind as naming no file, and one that tells no unit which the graph has and which holds no file there. `no_answer_depends_on_order` runs over the same seeds on a third, which reads what matches nothing from the first path alone of each list of paths of a rule's subject.
///
/// Expected behavior:
/// - the first is broken at rules 1.23 and 1.24, and exits `1`;
/// - the second is broken at rules 1.23 and 1.24, on a graph that lacks files, and exits `1`: no graph of the law's other strategies holds a unit of no file;
/// - the third is broken at rules 8.1, what matches nothing, and exits `1`.
#[test]
fn listing_and_order_fail_on_what_matches_nothing_found_otherwise() {
    let listed = [Raised::KindsUnread, Raised::EmptyUnitsUntold].map(|raised| {
        check(SEEDS, |random| {
            lists_every_breach_as_the_model_does(&WrongDeclared(raised), random)
        })
    });
    let ordered = check(SEEDS, |random| {
        no_answer_depends_on_order(&WrongDeclared(Raised::FirstPathAlone), random)
    });

    let wrong = [&listed[0], &listed[1], &ordered];
    assert_eq!(
        wrong.map(broken_statement),
        [
            Some("rules 1.23 and 1.24"),
            Some("rules 1.23 and 1.24, on a graph that lacks files"),
            Some("rules 8.1, what matches nothing"),
        ],
        "{wrong:?}"
    );
    assert_eq!(wrong.map(Outcome::exit), [1, 1, 1]);
}

/// The law that an implementation finds what matches nothing as the model does, on rules whose subject may hold an external package or missing names at either sign, holds on the model and fails on an implementation that reads a kind as naming no file.
///
/// Scenario: `finds_what_matches_nothing_as_the_model_does` runs over the seeds 0 to 1999 on the model, and on the implementation of `wrong/declared.rs` that reads a kind as naming no file.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - on the other it is broken at rules 1.23 and 1.24, and exits `1`.
#[test]
fn what_matches_nothing_is_found_as_the_model_finds_it_beside_an_outside_set() {
    let model = check(SEEDS, |random| {
        finds_what_matches_nothing_as_the_model_does(&Model, random)
    });
    let wrong = check(SEEDS, |random| {
        finds_what_matches_nothing_as_the_model_does(&WrongDeclared(Raised::KindsUnread), random)
    });

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(
        broken_statement(&wrong),
        Some("rules 1.23 and 1.24"),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}

/// The strategy of a tree that lacks files leaves out a file once in four, and the rules drawn then match nothing, or hold a pattern that does, often enough for the law to meet its cases.
///
/// Scenario: over the seeds 0 to 1999, and again 2000 to 3999, a graph of `strategy::graph` and a rule of `strategy::rule` are drawn as the law draws them, then a head and a base of `strategy::lacking`, and the model is asked what of the rule's declaration matches nothing on each.
///
/// Expected behavior:
/// - in each range, the head keeps between 70 and 80 in a hundred of the graph's files;
/// - between 60 and 75 in a hundred of the rules have something that matches nothing on the head, and between 25 and 35 in a hundred match nothing themselves;
/// - for between 50 and 65 in a hundred, what matches nothing on the base differs from what does on the head.
#[test]
fn the_strategy_of_a_tree_that_lacks_files_draws_what_matches_nothing_in_its_shares() {
    let drawn = [0..2000_u64, 2000..4000].map(|seeds| {
        let (mut files, mut kept) = (0, 0);
        let [mut found, mut itself, mut differing] = [0_usize; 3];
        for seed in seeds {
            let mut random = Random::new(seed);
            let whole = graph(&mut random, Mix::Mixed);
            let rule = rule(&mut random, &whole);
            let (head, base) = (lacking(&mut random, &whole), lacking(&mut random, &whole));
            let on = |graph: &Graph| Model.declared(&rule, None, graph).unwrap();
            files += whole.files().len();
            kept += head.files().len();
            found += usize::from(!on(&head).is_empty());
            itself += usize::from(on(&head).contains(&Unmatched::Rule));
            differing += usize::from(on(&head) != on(&base));
        }
        (files, kept, [found, itself, differing])
    });

    for (files, kept, [found, itself, differing]) in drawn {
        let shares = (files, kept, found, itself, differing);
        assert!(
            (files * 70 / 100..=files * 80 / 100).contains(&kept),
            "{shares:?}"
        );
        assert!((1200..=1500).contains(&found), "{shares:?}");
        assert!((500..=700).contains(&itself), "{shares:?}");
        assert!((1000..=1300).contains(&differing), "{shares:?}");
    }
}
