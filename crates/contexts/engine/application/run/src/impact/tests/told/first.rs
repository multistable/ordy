// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change surely reaches, in the order in which to run them (3.7 of `docs/spec/impact.md`).

use impact::{Actor, Ran};
use ports::Revision;

use super::super::recorded::{asked_of, recording};
use super::super::{SHOP, asked, owed, with};
use super::plugged::plugged;
use crate::check::tests::tree;
use crate::impact::Impacted;

/// Returns the path of each test that `impacted` says is surely reached, in its order.
fn certain(impacted: &Impacted) -> Vec<&str> {
    let tests = impacted.certain().into_iter();
    tests.map(|test| test.path.as_str()).collect()
}

/// The tests that a change surely reaches are those that it touches, then those by a certain chain, the fewest hops first and of one length by their paths; one by a possible chain, one owed for a load and one that the policy or the lack of a record owes are none of them.
///
/// Scenario: the change edits `shop/rates.py` and `tests/test_zoo.py`; `tests/test_orders.py` reaches the first by two hops, and `tests/test_rates.py` and `tests/test_api.py` by one; `tests/test_maybe.py` holds its name in a text that a call may load; and `tests/test_plugins.py` loads a file that may load any file.
///
/// Expected behavior:
/// - the order is `tests/test_zoo.py`, then `test_api.py` and `test_rates.py`, then `test_orders.py`;
/// - the answer owes `test_maybe.py`, by a possible chain, and `test_plugins.py` too, and neither is named among them.
#[test]
fn the_nearest_test_comes_first_and_an_uncertain_one_is_not_named() {
    let base = with(&plugged(), "tests/test_zoo.py", "");
    let base = with(&base, "tests/test_rates.py", "import shop.rates\n");
    let base = with(&base, "tests/test_api.py", "from shop import rates\n");
    let base = with(
        &base,
        "tests/test_maybe.py",
        "mock.patch(\"shop.rates.RATE\", 2)\n",
    );
    let head = with(&base, "shop/rates.py", "RATE = 2\n");
    let head = with(&head, "tests/test_zoo.py", "x = 1\n");

    let impacted = asked(&base, &head, None);

    assert_eq!(
        certain(&impacted),
        [
            "tests/test_zoo.py",
            "tests/test_api.py",
            "tests/test_rates.py",
            "tests/test_orders.py"
        ]
    );
    let owed = owed(&impacted);
    let call = "possible 1 unresolved shop/plugins.py:3 importlib.import_module";
    for beside in [
        ("tests/test_maybe.py", "possible 1 shop/rates.py"),
        ("tests/test_plugins.py", call),
    ] {
        assert!(
            owed.contains(&(beside.0, beside.1.to_owned())),
            "{beside:?}, {owed:?}"
        );
    }
}

/// A test that a recording shows using what the change touches is surely reached, by as many hops as its chain has, and one that the recording does not name is not.
///
/// Scenario: the change edits `shop/rates.yaml`, which a whole and fresh recording shows `tests/test_alone.py` opening, and `shop/rates.py`, which `tests/test_orders.py` reaches by two hops; `tests/test_new.py`, which the recording does not name, loads nothing.
///
/// Expected behavior:
/// - `tests/test_alone.py` comes first, then `tests/test_orders.py`, and `tests/test_new.py` is owed and not named.
#[test]
fn a_test_that_a_recording_joins_is_surely_reached() {
    let base = with(&SHOP, "shop/rates.yaml", "a: 1\n");
    let base = with(&base, "tests/test_new.py", "");
    let head = with(&base, "shop/rates.yaml", "a: 2\n");
    let head = with(&head, "shop/rates.py", "RATE = 2\n");
    let opened = recording(
        "c0",
        Ran::Whole,
        Actor::Test("tests/test_alone.py".to_owned()),
    );

    let impacted = asked_of(&base, tree(Revision::Working, &head), 1, Some(Ok(opened)));

    assert_eq!(
        certain(&impacted),
        ["tests/test_alone.py", "tests/test_orders.py"]
    );
    assert_eq!(impacted.tests.len(), 3);
}
