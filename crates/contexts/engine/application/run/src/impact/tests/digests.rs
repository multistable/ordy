// SPDX-License-Identifier: MIT OR Apache-2.0
//! The digests of the changed paths at which a working tree's answer read bytes, through links as the tree is read through them, which the answer gives where it is made for a decision's record, and only there; and that a digest is of the bytes that the answer was made of.

use std::collections::BTreeMap;

use facts::ContentId;
use ports::{MemoryProjects, MemoryRevisions, MemoryTree, Revision, Standing, TreePath};

use super::{SHOP, with, without};
use crate::build::Said;
use crate::check::tests::{FOLDER, engine, engine_of, history, tree};
use crate::engine::{Asked, Engine};
use crate::impact::{Asking, digests};
use crate::profile::LeftOut;

/// Returns the SHA-256 of `text`, as a digest holds it.
fn digest(text: &str) -> [u8; 32] {
    *ContentId::of(text.as_bytes()).bytes()
}

/// Returns what a change is asked for a decision's record.
fn decided() -> Asking<'static> {
    Asking {
        chained: true,
        ..Asking::of(None, None)
    }
}

/// Returns `tree` with a link at each path of `links` to its target.
fn linked(tree: MemoryTree, links: &[(&str, &str)]) -> MemoryTree {
    links.iter().fold(tree, |tree, (path, target)| {
        tree.with_link(TreePath::new(*path).unwrap(), *target)
            .unwrap()
    })
}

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
    let at = |asked: Asked, asking: &Asking<'_>| engine.impact(&asked, asking).unwrap();

    let working = at(Asked::at(FOLDER), &decided());
    let unwritten = at(Asked::at(FOLDER), &Asking::of(None, None));
    let of_commit = at(Asked::at(FOLDER).at_revision("c2"), &decided());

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

/// A changed path that is a link is digested as the tree is read through it, a module and a data file alike, and one at which the tree reads nothing is left out.
///
/// Scenario: over `shop`, whose `shop/other.py` and `shop/rates.yaml` the change leaves alone, the base links `shop/alias.py` and `shop/mirror.py` to `rates.py`. The working tree edits `shop/rates.py`; links `shop/alias.py` to `other.py` in its place; adds `shop/link.yaml`, a link to `rates.yaml`; adds `shop/far.yaml`, a link to `/etc/hosts`, which leads outside the tree; and adds `shop/loop.yaml`, a link to itself, which leads nowhere. The change is asked of the working tree for a decision's record.
///
/// Expected behavior:
/// - `shop/mirror.py`, a module that is a link and whose target the change edits, and `shop/rates.py` have the digest of the edited bytes;
/// - `shop/alias.py`, a link given another target, has that of `other.py`'s bytes; `shop/link.yaml`, a link to a data file, that of `rates.yaml`'s;
/// - `shop/far.yaml` and `shop/loop.yaml` stand in `changed`, and have no digest.
#[test]
fn a_changed_link_is_digested_through_where_it_leads_and_one_to_nothing_is_left_out() {
    let files = with(
        &with(&SHOP, "shop/other.py", "OTHER = 1\n"),
        "shop/rates.yaml",
        "rate: 1\n",
    );
    let edited = with(&files, "shop/rates.py", "RATE = 2\n");
    let was = [
        ("shop/alias.py", "rates.py"),
        ("shop/mirror.py", "rates.py"),
    ];
    let now = [
        ("shop/alias.py", "other.py"),
        ("shop/mirror.py", "rates.py"),
        ("shop/link.yaml", "rates.yaml"),
        ("shop/far.yaml", "/etc/hosts"),
        ("shop/loop.yaml", "loop.yaml"),
    ];
    let commit = |id: &str, files: &[(&str, &str)], links: &[(&str, &str)]| {
        linked(tree(Revision::Fixed(id.to_owned()), files), links)
    };
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &files, &was))
        .with_parents("c2", commit("c2", &edited, &now), &["c1"])
        .named("HEAD", "c2")
        .named("origin/main", "c1")
        .with_default("origin/main");
    let working = linked(tree(Revision::Working, &edited), &now);
    let engine = engine_of(working, history, MemoryProjects::new());

    let impacted = engine.impact(&Asked::at(FOLDER), &decided()).unwrap();

    for path in ["shop/far.yaml", "shop/loop.yaml"] {
        assert!(impacted.changed.contains(&path.to_owned()), "{path}");
    }
    assert_eq!(
        impacted.digests,
        Some(BTreeMap::from([
            ("shop/alias.py".to_owned(), digest("OTHER = 1\n")),
            ("shop/link.yaml".to_owned(), digest("rate: 1\n")),
            ("shop/mirror.py".to_owned(), digest("RATE = 2\n")),
            ("shop/rates.py".to_owned(), digest("RATE = 2\n")),
        ]))
    );
}

/// A digest of a file of the codebase is of the bytes that the answer was made of, not of what the file holds when the record is written; that of any other file is of what the tree gives.
///
/// Scenario: the head was read with `shop/rates.py` holding `RATE = 2`, as what the head says keeps it, beside a link `shop/alias.py` to it; by the time the digests are taken the tree holds `RATE = 3` there, and `rate: 3` in `shop/rates.yaml`, which is no file of the codebase.
///
/// Expected behavior:
/// - `shop/rates.py` and `shop/alias.py` have the digest of `RATE = 2`, the bytes that the answer read;
/// - `shop/rates.yaml` has that of `rate: 3`.
#[test]
fn a_digest_is_of_the_bytes_that_the_answer_was_made_of() {
    let rates = TreePath::new("shop/rates.py").unwrap();
    let data = TreePath::new("shop/rates.yaml").unwrap();
    let now = tree(
        Revision::Working,
        &[
            ("shop/rates.py", "RATE = 3\n"),
            ("shop/rates.yaml", "rate: 3\n"),
        ],
    );
    let standing = [
        Standing {
            path: TreePath::new("shop/alias.py").unwrap(),
            bytes_of: &rates,
        },
        Standing {
            path: rates.clone(),
            bytes_of: &rates,
        },
        Standing {
            path: data.clone(),
            bytes_of: &data,
        },
    ];
    let said = Said {
        bytes_of: vec![
            ("shop/alias.py".to_owned(), rates.clone()),
            ("shop/rates.py".to_owned(), rates.clone()),
        ],
        left_out: LeftOut::default(),
        cut: false,
        projects: Vec::new(),
        unfounded: Vec::new(),
        not_admitted: Vec::new(),
        capped: Vec::new(),
        installers: Vec::new(),
        unresolved: Vec::new(),
        contents: BTreeMap::from([(rates.clone(), digest("RATE = 2\n"))]),
    };
    let changed = ["shop/alias.py", "shop/rates.py", "shop/rates.yaml"].map(str::to_owned);

    let digested = digests(&now, (&standing, &said), &changed);

    assert_eq!(
        digested,
        BTreeMap::from([
            ("shop/alias.py".to_owned(), digest("RATE = 2\n")),
            ("shop/rates.py".to_owned(), digest("RATE = 2\n")),
            ("shop/rates.yaml".to_owned(), digest("rate: 3\n")),
        ])
    );
}
