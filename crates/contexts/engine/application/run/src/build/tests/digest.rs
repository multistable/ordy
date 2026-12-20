// SPDX-License-Identifier: MIT OR Apache-2.0
//! The digest of a profile: one for two trees that have one graph, with the same calls not worked out and the same files not read whole, and another for each thing of these that differs (2.89 of `docs/spec/graph.md`; section 11 of `docs/spec/profile.md`).

use std::collections::BTreeSet;

use ports::MemoryProjects;

use crate::check::tests::{FOLDER, engine, history};
use crate::engine::{Asked, Engine};

/// A package whose `orders.py` loads `rates.py`, which a test reaches through it, and a test whose call loads a module whose name it does not work out, last in its file.
const SHOP: [(&str, &str); 5] = [
    ("shop/__init__.py", ""),
    ("shop/orders.py", "import shop.rates\n"),
    ("shop/rates.py", "RATE = 1\n"),
    (
        "tests/test_open.py",
        "import importlib\n\nrates = importlib.import_module(name())\n",
    ),
    ("tests/test_orders.py", "import shop.orders\n"),
];

/// Returns `SHOP` with `path` holding `text`, in place of what it held or added.
fn with<'a>(path: &'a str, text: &'a str) -> Vec<(&'a str, &'a str)> {
    let mut files: Vec<(&str, &str)> = SHOP
        .iter()
        .copied()
        .filter(|(held, _)| *held != path)
        .collect();
    files.push((path, text));
    files
}

/// Returns the digest of the profile of the working tree that holds `files`, whose commit `c2` holds `SHOP`, or of that commit where `at` is given.
fn digest(files: &[(&str, &str)], at: Option<&str>) -> [u8; 32] {
    let asked = at.map_or_else(
        || Asked::at(FOLDER),
        |revision| Asked::at(FOLDER).at_revision(revision),
    );
    let profile = engine(files, history(&SHOP, &SHOP), MemoryProjects::new())
        .profile(&asked)
        .unwrap();
    *profile.digest()
}

/// Two trees that have one graph have one digest: a comment that moves no statement leaves it, and so does reading a commit in place of the working tree that holds its files.
///
/// Scenario: the shop is profiled as its working tree stands, at its commit `c2`, which holds the same files, with a comment added at the end of `shop/rates.py`, and with one added on its first line.
///
/// Expected behavior:
/// - the four digests are one.
#[test]
fn two_trees_that_have_one_graph_have_one_digest() {
    let shop = digest(&SHOP, None);

    let at_commit = digest(&SHOP, Some("c2"));
    let after = digest(&with("shop/rates.py", "RATE = 1\n# the rate\n"), None);
    let before = digest(&with("shop/rates.py", "# the rate\nRATE = 1\n"), None);

    assert_eq!([at_commit, after, before], [shop; 3]);
}

/// Each thing that the graph holds, and each call not worked out and file not read whole beside it, moves the digest.
///
/// Scenario: the shop is profiled as it is, and once with each of these: an import added to `shop/rates.py`; the import of `tests/test_orders.py` moved one line down; a file added that nothing loads; a blank line added before the call of `tests/test_open.py`, which moves the call and no statement of the graph; and `shop/rates.py` declaring the encoding `latin-1` on its first line, so that it is not admitted, where a comment on that line leaves the digest as it was.
///
/// Expected behavior:
/// - the six digests are six.
#[test]
fn each_thing_that_the_graph_holds_moves_the_digest() {
    let open = "import importlib\n\n\nrates = importlib.import_module(name())\n";
    let trees = [
        SHOP.to_vec(),
        with("shop/rates.py", "import os\nRATE = 1\n"),
        with("tests/test_orders.py", "\nimport shop.orders\n"),
        with("shop/new.py", "NEW = 1\n"),
        with("tests/test_open.py", open),
        with("shop/rates.py", "# -*- coding: latin-1 -*-\nRATE = 1\n"),
    ];

    let digests: BTreeSet<[u8; 32]> = trees.iter().map(|files| digest(files, None)).collect();

    assert_eq!(digests.len(), trees.len());
}
