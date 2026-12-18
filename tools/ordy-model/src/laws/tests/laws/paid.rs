// SPDX-License-Identifier: MIT OR Apache-2.0
//! The law of what a head pays and causes, run on the model, where it holds, and on each implementation of `wrong/paid.rs`, where the one check that it is wrong for is seen to fail.

use crate::laws::tests::wrong::paid::{Paying, WrongPaid};
use crate::laws::{Model, check, paid_and_caused_breaches_balance};

use super::{SEEDS, broken_statement, met};

/// The law that a head pays what it no longer owes and causes what it adds, 7.6 to 7.10 of the rules page, holds on the model, and each of three of its checks fails on the implementation wrong for it alone.
///
/// Scenario: `paid_and_caused_breaches_balance` runs over the seeds 0 to 1999, its strategy a rule of `strategy::rule` on a base of `strategy::graph` and a head changed from it or drawn apart, namespace packages added to one of the two once in two and then, once in two, the rule a forbid of every package that either names; on the model, and on each implementation of `wrong/paid.rs`: one that pays a certain breach of the base only where the head has none of its identity at all, one whose cause of a new breach is every hop of its proof, and one that pairs external packages by the same name alone.
///
/// Expected behavior:
/// - on the model it holds, enough of its met cases able to fail, and exits `0`;
/// - the first implementation is broken at rules 7.6, and exits `1`;
/// - the second is broken at rules 7.8, and exits `1`;
/// - the third is broken at rules 7.1 to 7.4, a breach of a renamed package being new, and exits `1`.
#[test]
fn what_a_head_pays_and_causes_holds_on_the_model_and_each_check_fails_where_it_alone_is_wrong() {
    let model = check(SEEDS, |random| {
        paid_and_caused_breaches_balance(&Model, random)
    });
    let wrong = [
        Paying::OnTheStrictReading,
        Paying::EveryHop,
        Paying::ByNameAlone,
    ]
    .map(|paying| {
        check(SEEDS, |random| {
            paid_and_caused_breaches_balance(&WrongPaid(paying), random)
        })
    });

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(
        wrong.each_ref().map(broken_statement),
        [
            Some("rules 7.6"),
            Some("rules 7.8"),
            Some("rules 7.1 to 7.4")
        ],
        "{wrong:?}"
    );
    assert!(wrong.iter().all(|outcome| outcome.exit() == 1));
}
