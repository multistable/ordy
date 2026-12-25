// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file that the change moves, paired with the base's across the moves that the trees tell (7.11 and 7.12 of `docs/spec/rules.md`; 2.10 of `docs/spec/check.md`); in `renamed.rs`, a declared rule whose paths name a folder that the change renames, read on the base through the moves (7.1 there), and in `units.rs`, a unit's own rule and a template's.

use ports::MemoryProjects;

use super::{engine, history, judged};

mod renamed;
mod units;

/// A base whose `a.py` and `b.py` load each other at import, `a.py` writing a missing import too.
const BASE: [(&str, &str); 3] = [
    ("shop/__init__.py", ""),
    ("shop/a.py", "import shop.b\nimport shop.gone\n"),
    ("shop/b.py", "import shop.a\n"),
];

/// The head: `a.py` moved to `c.py`, its bytes the same, and `b.py` importing it by its new name.
const HEAD: [(&str, &str); 3] = [
    ("shop/__init__.py", ""),
    ("shop/b.py", "import shop.c\n"),
    ("shop/c.py", "import shop.b\nimport shop.gone\n"),
];

/// A file that the change moves keeps the breaches that it owed: its cycle and its missing import are owed, not new, and the base pays nothing.
///
/// Scenario: the base `c1` holds `a.py` and `b.py`, which load each other at import, `a.py` importing `shop.gone`, which names nothing; the head, in the working tree and in `c2`, moves `a.py` to `c.py` with the same bytes, and `b.py` imports `shop.c`. The check is asked against the default branch.
///
/// Expected behavior:
/// - no breach is new and none is paid;
/// - the owed breaches are the cycle of `b.py` and `c.py` and `c.py`'s import of `shop.gone`, each named by the head's paths.
#[test]
fn a_file_that_the_change_moves_keeps_the_breaches_that_it_owed() {
    let engine = engine(&HEAD, history(&BASE, &HEAD), MemoryProjects::new());

    let judged = judged(&engine).unwrap();

    let owed: Vec<[String; 2]> = judged
        .owed
        .iter()
        .map(|found| found.fingerprint.clone())
        .collect();
    assert_eq!((judged.new.len(), judged.paid.len()), (0, 0));
    assert_eq!(
        owed,
        [
            ["shop/b.py".to_owned(), "shop/c.py".to_owned()],
            ["shop/c.py".to_owned(), "shop.gone".to_owned()],
        ]
    );
}
