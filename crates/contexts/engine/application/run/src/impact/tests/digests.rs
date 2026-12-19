// SPDX-License-Identifier: MIT OR Apache-2.0
//! The digests of the changed files that a working tree holds, which the answer gives where it is made for a decision's record, and only there.

use std::collections::BTreeMap;

use facts::ContentId;
use ports::MemoryProjects;

use super::{SHOP, with, without};
use crate::check::tests::{FOLDER, engine, history};
use crate::engine::{Asked, Engine};
use crate::impact::Asking;

/// A working tree's change, asked for a decision's record, gives the digest of each changed file that the head holds, and no other answer gives any.
///
/// Scenario: over `shop`, the working tree edits `shop/rates.py`, adds `shop/rates.yaml`, which is no Python, and removes `tests/test_alone.py`; the change is asked of the working tree for a decision's record, of the working tree not for one, and of the head's commit, `c2`, which holds the same files, for one.
///
/// Expected behavior:
/// - the first gives the SHA-256 of the bytes of `shop/rates.py` and of `shop/rates.yaml`, and nothing of `tests/test_alone.py`, which stands in `changed`;
/// - the second and the third give no digests.
#[test]
fn a_working_change_asked_for_a_decision_gives_each_changed_file_its_digest() {
    let edited = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let added = with(&edited, "shop/rates.yaml", "rate: 2\n");
    let head = without(&added, "tests/test_alone.py");
    let engine = engine(&head, history(&SHOP, &head), MemoryProjects::new());
    let decided = Asking {
        chained: true,
        ..Asking::of(None, None)
    };
    let at = |asked: Asked, asking: &Asking<'_>| engine.impact(&asked, asking).unwrap();
    let digest = |text: &str| *ContentId::of(text.as_bytes()).bytes();

    let working = at(Asked::at(FOLDER), &decided);
    let unwritten = at(Asked::at(FOLDER), &Asking::of(None, None));
    let of_commit = at(Asked::at(FOLDER).at_revision("c2"), &decided);

    assert!(working.changed.contains(&"tests/test_alone.py".to_owned()));
    assert_eq!(
        working.digests,
        Some(BTreeMap::from([
            ("shop/rates.py".to_owned(), digest("RATE = 2\n")),
            ("shop/rates.yaml".to_owned(), digest("rate: 2\n")),
        ]))
    );
    assert_eq!((unwritten.digests, of_commit.digests), (None, None));
}
