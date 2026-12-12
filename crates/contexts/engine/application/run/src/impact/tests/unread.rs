// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that the head does not read whole: a ground where the change touches one, and a file that may load any file where it does not (2.7, 2.8 and 3.2 of `docs/spec/impact.md`).

use super::{SHOP, asked, owed, these, with};
use crate::impact::{Ground, Unrecorded};

/// A file that the change touches and that the head does not read whole is a ground of its own, and refuses nothing: the tests that reach it are owed as of any file.
///
/// Scenario: one change edits `shop/rates.py` into a text that the grammar refuses; another edits it into a plain one.
///
/// Expected behavior:
/// - the first holds the ground of a file not read whole, naming `rates.py`, and that of no recording, and owes `test_orders.py`;
/// - the second holds the ground of no recording alone.
#[test]
fn a_touched_file_not_read_whole_is_a_ground_and_refuses_nothing() {
    let broken = with(&SHOP, "shop/rates.py", "def (\n");
    let plain = with(&SHOP, "shop/rates.py", "RATE = 2\n");

    let (broken, plain) = (asked(&SHOP, &broken, None), asked(&SHOP, &plain, None));

    let unparsed = Ground::Unparsed {
        files: vec!["shop/rates.py".to_owned()],
    };
    assert_eq!(
        broken.grounds,
        [unparsed, Ground::Unrecorded(Unrecorded::NotGiven)]
    );
    assert_eq!(
        owed(&broken),
        these(&[("tests/test_orders.py", "2 shop/rates.py")])
    );
    assert_eq!(plain.grounds, [Ground::Unrecorded(Unrecorded::NotGiven)]);
}

/// A file that the head does not read whole and that the change leaves alone may load any file, so each test that reaches it is owed, whatever the change, as possible; a test that reaches a start too shows the chain to the start.
///
/// Scenario: `shop/orders.py` and `shop/legacy.py`, which the grammar refuses, are loaded by `tests/test_both.py`, and `legacy.py` alone by `tests/test_legacy.py`. One change edits `shop/rates.py`, which `orders.py` loads; another adds `shop/new.py`, which nothing loads.
///
/// Expected behavior:
/// - the first owes `test_legacy.py`, possibly, one hop from `legacy.py`, which may load any file, and `test_both.py` by its chain to `rates.py`;
/// - the second owes both by `legacy.py`, though no test reaches what it adds;
/// - neither holds the ground of a file not read whole, each that of no recording, and the first, owing three tests of four, the ceiling.
#[test]
fn an_untouched_file_not_read_whole_owes_the_tests_that_reach_it_whatever_the_change() {
    let base = with(&SHOP, "shop/legacy.py", "def (\n");
    let base = with(
        &base,
        "tests/test_both.py",
        "import shop.legacy\nimport shop.orders\n",
    );
    let base = with(&base, "tests/test_legacy.py", "import shop.legacy\n");
    let edited = with(&base, "shop/rates.py", "RATE = 2\n");
    let added = with(&base, "shop/new.py", "x = 1\n");

    let (edited, added) = (asked(&base, &edited, None), asked(&base, &added, None));

    let legacy = ("tests/test_legacy.py", "possible 1 any shop/legacy.py");
    assert_eq!(
        owed(&edited),
        these(&[
            ("tests/test_both.py", "2 shop/rates.py"),
            legacy,
            ("tests/test_orders.py", "2 shop/rates.py"),
        ])
    );
    assert_eq!(
        owed(&added),
        these(&[
            ("tests/test_both.py", "possible 1 any shop/legacy.py"),
            legacy
        ])
    );
    let unrecorded = Ground::Unrecorded(Unrecorded::NotGiven);
    let ceiling = Ground::Ceiling { share: (1, 2) };
    assert_eq!(edited.grounds, [ceiling, unrecorded.clone()]);
    assert_eq!(added.grounds, [unrecorded]);
}
