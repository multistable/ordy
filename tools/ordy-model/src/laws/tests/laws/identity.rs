// SPDX-License-Identifier: MIT OR Apache-2.0
//! The law of two graphs compared by identity, run on the model, where it holds, and on three implementations wrong for it, where it is seen to fail: one that compares whole breaches, one that compares every breach by its identity alone, blind to a forbid's straight hop, and one blind to what a forbid's rule by imports calls new (7.4 and 7.17 of `docs/spec/rules.md`).

use crate::laws::tests::wrong::{IdentityAlone, StraightAlone, WholeBreach};
use crate::laws::{a_head_is_compared_with_its_base_by_identity, check};

use super::{SEEDS, broken_statement, met, on_both};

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

/// The law of two graphs compared fails on an implementation that compares every breach by its identity alone, blind to a forbid's straight hop that the base does not hold.
///
/// Scenario: `a_head_is_compared_with_its_base_by_identity` runs over the seeds 0 to 1999 on `IdentityAlone`.
///
/// Expected behavior:
/// - it is broken at 7.17 of the rules page, an owed forbid's breach with a straight hop that the base does not hold being owed, and exits `1`.
#[test]
fn two_graphs_compared_by_identity_alone_miss_a_straight_hop() {
    let wrong = check(SEEDS, |random| {
        a_head_is_compared_with_its_base_by_identity(&IdentityAlone, random)
    });

    assert_eq!(broken_statement(&wrong), Some("rules 7.17"), "{wrong:?}");
    assert_eq!(wrong.exit(), 1);
}

/// The law of two graphs compared fails on an implementation that reads a forbid's straight hops but is blind to what its rule by imports calls new.
///
/// Scenario: `a_head_is_compared_with_its_base_by_identity` runs over the seeds 0 to 1999 on `StraightAlone`, the model carrying the fault by which a breach that the base owes is owed whatever the same rule, following its mechanisms but `parent package`, calls new.
///
/// Expected behavior:
/// - it is broken at 7.17 of the rules page, an owed forbid's breach that the rule by imports calls new being owed, and exits `1`.
#[test]
fn two_graphs_compared_blind_to_a_route_by_imports_miss_it() {
    let wrong = check(SEEDS, |random| {
        a_head_is_compared_with_its_base_by_identity(&StraightAlone, random)
    });

    assert_eq!(broken_statement(&wrong), Some("rules 7.17"), "{wrong:?}");
    assert_eq!(wrong.exit(), 1);
}
