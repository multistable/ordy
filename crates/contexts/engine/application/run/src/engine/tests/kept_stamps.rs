// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the stamps kept beside a graph save, and what they never decide: a file touched but unchanged meets the graph kept, a stamp not settled reads the file, and what was kept damaged, or kept for another place, is not taken.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::{Duration, UNIX_EPOCH};

use ports::{Caches, MemoryCaches, Place, Stamp, Tree, TreePath};

use super::kept_graph::{
    Counted, FILES, Stamped, answers, fresh, here, parser, projects, shop, tree,
};
use crate::build;
use crate::engine::Asked;

/// How many files' bytes a run asks for beside those that its graph reads:
/// the profile and the reach each ask for those of the two files of the
/// top that may hold the configuration, `ordy.toml`, which does not stand,
/// and `pyproject.toml`, for the roots that it may give.
const CONFIGURED: usize = 4;

/// Returns the stamp that `tree` gives `path`.
fn stamp_of(tree: &Stamped, path: &str) -> Stamp {
    tree.tree.stamp(&TreePath::new(path).unwrap()).unwrap()
}

/// A file touched but unchanged meets the graph kept, is read once for its content id, and is kept with its new stamp.
///
/// Scenario: counted caches in memory are primed with the tree `shop`; then the tree is answered twice with `cart.py` given a stamp of a later change, its bytes as they were.
///
/// Expected behavior:
/// - neither run asks for the cache of the tree's facts: both take the graph kept;
/// - beside the bytes of the configuration's files (`CONFIGURED`), the first reads one file's bytes, `cart.py`'s, and the second reads none, the graph having been kept again with the new stamp;
/// - each answer is the one that a run with caches that hold nothing gives.
#[test]
fn a_file_touched_but_unchanged_meets_the_graph_kept_and_is_kept_with_its_new_stamp() {
    let caches = Counted::default();
    let run = |tree: &Stamped| {
        answers(
            tree,
            &parser(),
            &projects(),
            caches.clone(),
            &Asked::at("shop"),
        )
    };
    let _ = run(&shop());
    let primed = caches.asked();
    let mut touched = shop();
    let mut later = stamp_of(&touched, "src/shop/cart.py");
    later.modified += 1_000_000_000;
    later.changed += 1_000_000_000;
    touched
        .stamps
        .insert(TreePath::new("src/shop/cart.py").unwrap(), later);

    let first = run(&touched);
    let read_first = touched.read.swap(0, Ordering::SeqCst);
    let second = run(&touched);
    let read_second = touched.read.load(Ordering::SeqCst);

    assert_eq!(caches.asked(), primed);
    assert_eq!((read_first, read_second), (1 + CONFIGURED, CONFIGURED));
    let expected = fresh(&touched);
    assert_eq!((&first, &second), (&expected, &expected));
}

/// Every file touched and one edited is linked anew with each file's bytes read once: those read for the key are not read again.
///
/// Scenario: counted caches in memory are primed with the tree `shop`; then a tree whose `cart.py` imports `shop.cart`, with every file that linking reads, `__init__.py`, `cart.py`, `price.py` and the project's file, given a stamp of a later change, is answered: the profile, which misses the graph kept and links anew, and the question, which takes the graph that the profile kept.
///
/// Expected behavior:
/// - the run asks for the cache of the tree's facts once, for the profile;
/// - beside the bytes of the configuration's files (`CONFIGURED`), it reads four files' bytes, each of the four once;
/// - its answer is the one that a run with caches that hold nothing gives.
#[test]
fn every_file_touched_and_one_edited_is_linked_anew_with_each_file_read_once() {
    let caches = Counted::default();
    let run = |tree: &Stamped| {
        answers(
            tree,
            &parser(),
            &projects(),
            caches.clone(),
            &Asked::at("shop"),
        )
    };
    let _ = run(&shop());
    let primed = caches.asked();
    let files: Vec<(&str, &str)> = FILES
        .iter()
        .map(|(path, bytes)| {
            let bytes = if *path == "src/shop/cart.py" {
                "import shop.cart\n"
            } else {
                *bytes
            };
            (*path, bytes)
        })
        .collect();
    let mut touched = tree(
        &files,
        &[("src/shop/alias.py", "cart.py")],
        &[],
        Some(here()),
    );
    for path in [
        "pyproject.toml",
        "src/shop/__init__.py",
        "src/shop/cart.py",
        "src/shop/price.py",
    ] {
        let mut later = stamp_of(&touched, path);
        later.modified += 1_000_000_000;
        later.changed += 1_000_000_000;
        touched.stamps.insert(TreePath::new(path).unwrap(), later);
    }

    let answered = run(&touched);

    assert_eq!(caches.asked() - primed, 1);
    assert_eq!(touched.read.load(Ordering::SeqCst), 4 + CONFIGURED);
    assert_eq!(answered, fresh(&touched));
}

/// A stamp not settled when the graph was kept reads the file: unchanged bytes meet the graph, and bytes changed under the same stamp do not.
///
/// Scenario: counted caches in memory, for runs that began 1 s after the epoch, within `SETTLED` of every stamp of the tree, are primed with the tree `shop`; the tree is answered again; then a tree whose `cart.py` imports `shop.cart`, given the stamp that the first `cart.py` had, is answered.
///
/// Expected behavior:
/// - the run of the same tree asks for no cache of the tree's facts, and, beside the bytes of the configuration's files (`CONFIGURED`), reads the bytes of the four files that linking reads twice, for the profile and for the question, eight in all;
/// - the run of the changed tree under the same stamp asks for the cache of the tree's facts: its graph is linked anew;
/// - each answer is the one that a run with caches that hold nothing gives for its tree.
#[test]
fn a_stamp_not_settled_reads_the_file_and_bytes_changed_under_it_are_linked_anew() {
    let caches = Counted {
        caches: MemoryCaches::new().begun_at(UNIX_EPOCH + Duration::from_secs(1)),
        ..Counted::default()
    };
    let run = |tree: &Stamped| {
        answers(
            tree,
            &parser(),
            &projects(),
            caches.clone(),
            &Asked::at("shop"),
        )
    };
    let same = shop();
    let _ = run(&same);
    let primed = caches.asked();
    same.read.store(0, Ordering::SeqCst);
    let files: Vec<(&str, &str)> = FILES
        .iter()
        .map(|(path, bytes)| {
            let bytes = if *path == "src/shop/cart.py" {
                "import shop.cart\n"
            } else {
                *bytes
            };
            (*path, bytes)
        })
        .collect();
    let mut changed = tree(
        &files,
        &[("src/shop/alias.py", "cart.py")],
        &[],
        Some(here()),
    );
    changed.stamps.insert(
        TreePath::new("src/shop/cart.py").unwrap(),
        stamp_of(&same, "src/shop/cart.py"),
    );

    let again = run(&same);
    let read_again = same.read.load(Ordering::SeqCst);
    let after_again = caches.asked();
    let anew = run(&changed);

    assert_eq!((after_again - primed, read_again), (0, 8 + CONFIGURED));
    assert_eq!(caches.asked() - after_again, 1);
    assert_eq!(again, fresh(&same));
    assert_eq!(anew, fresh(&changed));
}

/// What was kept damaged, or kept for another place, is not taken, and the answer is a run with no cache's.
///
/// Scenario: counted caches in memory are primed with the tree `shop`; the graph kept for its place, under its key, is replaced by bytes that are no record, and the tree is answered twice; then the same tree, standing at another place, is answered.
///
/// Expected behavior:
/// - the run after the damage asks for the cache of the tree's facts, and the run after it asks for none, the graph having been kept again;
/// - the tree at another place asks for the cache of the tree's facts;
/// - each answer is the one that a run with caches that hold nothing gives.
#[test]
fn what_was_kept_damaged_or_for_another_place_is_not_taken() {
    let caches = Counted::default();
    let run = |tree: &Stamped| {
        answers(
            tree,
            &parser(),
            &projects(),
            caches.clone(),
            &Asked::at("shop"),
        )
    };
    let elsewhere = tree(
        &FILES,
        &[("src/shop/alias.py", "cart.py")],
        &[],
        Some(Place {
            repository: PathBuf::from("/other/.git"),
            tree: PathBuf::from("/other"),
        }),
    );
    let _ = run(&shop());
    let key = build::context(super::importing(&[]).header.extractor, 0, &[]);
    caches.caches.keep_graph(&here(), &key, b"no record");
    let primed = caches.asked();

    let damaged = run(&shop());
    let after_damaged = caches.asked();
    let kept_again = run(&shop());
    let after_kept = caches.asked();
    let other = run(&elsewhere);

    assert_eq!((after_damaged - primed, after_kept - after_damaged), (1, 0));
    assert_eq!(caches.asked() - after_kept, 1);
    let expected = fresh(&shop());
    assert_eq!((&damaged, &kept_again), (&expected, &expected));
    assert_eq!(other, fresh(&elsewhere));
}
