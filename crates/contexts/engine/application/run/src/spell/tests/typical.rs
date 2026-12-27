// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of what a profile says of a typical change: each of its quartiles at its own key.

use impact::{Affected, Quartiles, Typical};

use super::AT;
use crate::engine::{Asked, InMemory};
use crate::profile::{Files, Profile, Unread};
use crate::spell::profile;

/// Each quartile of a typical change, of both counts, and each count's sum, is spelled at its own key.
///
/// Scenario: an engine in memory holds, for the current folder, a profile that says of a typical change, over 60 changes and of 9 tests, six quartiles that differ: 2, 5 and 8 of the tests that a change can affect, adding up to 310, and 1, 3 and 4 of those as soon as they load, adding up to 170. The profile of the current folder is asked.
///
/// Expected behavior:
/// - `impact` is exactly the value below.
#[test]
fn each_quartile_of_a_typical_change_is_spelled_at_its_own_key() {
    let quartiles = |lower, median, upper, sum| Quartiles {
        lower,
        median,
        upper,
        sum,
    };
    let affect = Ok(Affected {
        loaded: quartiles(2, 5, 8, 310),
        at_import: quartiles(1, 3, 4, 170),
    });
    let typical = Typical {
        changes: 60,
        tests: 9,
        affect,
    };
    let held = Profile::working([0; 32], Files::default(), Vec::new(), Unread::default())
        .with_impact(typical);
    let engine = InMemory::new().with_profile(".", held);

    let spelled = profile(&engine, &Asked::here(), AT).unwrap().value();

    assert_eq!(
        spelled["impact"].to_string(),
        r#"{"changes":60,"tests":9,"lower_quartile":2,"median":5,"upper_quartile":8,"sum":310,"at_import":{"lower_quartile":1,"median":3,"upper_quartile":4,"sum":170}}"#
    );
}
