// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head and the base of a change: the working tree or a revision, against one merge base or several, and graphs that an earlier run kept (1.1, 2.1 and 2.8 of `docs/spec/impact.md`).

use std::path::PathBuf;

use ports::{MemoryProjects, MemoryRevisions, MemoryTree, Place, Revision};

use super::{Files, SHOP, owed, these, with};
use crate::check::tests::{FOLDER, commit, engine, engine_of, history, tree};
use crate::engine::{Asked, Engine};
use crate::impact::{Asking, Ground, Impacted, Unrecorded};

/// With no `--at` the head is the working tree over `HEAD`'s commit, and with `--at` a revision's files alone; the base is each merge base, never the revision named.
///
/// Scenario: `c1` is the default branch's, `c2` its child, `HEAD`, whose `shop/rates.py` is edited; the working tree edits `tests/test_alone.py` too. The change is asked as the folder stands; at `c2`; and against `c2`.
///
/// Expected behavior:
/// - as it stands it owes both tests, over the commit `c2`, against `origin/main` by default, at `c1`;
/// - at `c2` it owes `test_orders.py` alone, and the working tree is not read;
/// - against `c2` it owes `test_alone.py` alone.
#[test]
fn the_head_is_the_working_tree_or_a_revision_and_the_base_a_merge_base() {
    let edited = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let working = with(
        &edited,
        "tests/test_alone.py",
        "def test_one():\n    assert 2\n",
    );
    let engine = engine(&working, history(&SHOP, &edited), MemoryProjects::new());
    let here = || Asked::at(FOLDER);

    let standing = engine.impact(&here(), &Asking::of(None, None)).unwrap();
    let fixed = engine
        .impact(&here().at_revision("c2"), &Asking::of(None, None))
        .unwrap();
    let since = engine
        .impact(&here(), &Asking::of(Some("c2"), None))
        .unwrap();

    let orders = ("tests/test_orders.py", "2 shop/rates.py");
    let alone = ("tests/test_alone.py", "changed");
    assert_eq!(owed(&standing), these(&[alone, orders]));
    assert_eq!((standing.commit.as_str(), standing.working), ("c2", true));
    assert_eq!(
        (standing.base.asked.as_str(), standing.base.default),
        ("origin/main", true)
    );
    assert_eq!(standing.base.commits, ["c1"]);
    assert_eq!(owed(&fixed), these(&[orders]));
    assert_eq!((fixed.commit.as_str(), fixed.working), ("c2", false));
    assert_eq!(owed(&since), these(&[alone]));
    assert_eq!(
        (since.base.default, since.base.commits),
        (false, vec!["c2".to_owned()])
    );
}

/// Returns what the merge of two branches can reach against both: `c2`, which holds `first`, and `c3`, which holds `second`, children of `c1`, each merged into the other, `head` at `HEAD`'s `c4` and at the default branch's `c5`.
fn crossed(first: &Files<'_>, second: &Files<'_>, head: &Files<'_>) -> Impacted {
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &SHOP))
        .with_parents("c2", commit("c2", first), &["c1"])
        .with_parents("c3", commit("c3", second), &["c1"])
        .with_parents("c4", commit("c4", head), &["c2", "c3"])
        .with_parents("c5", commit("c5", head), &["c3", "c2"])
        .named("HEAD", "c4")
        .named("origin/main", "c5")
        .with_default("origin/main");
    engine(head, history, MemoryProjects::new())
        .impact(&Asked::at(FOLDER), &Asking::of(None, None))
        .unwrap()
}

/// With several merge bases a test is owed where any base owes it, and shows the first of its reasons: `changed` before a chain, and a shorter chain before a longer.
///
/// Scenario: a criss-cross whose merge bases are `c2`, which edits `shop/rates.py`, and `c3`, which edits `tests/test_orders.py`; the head holds both edits. Then one whose `c2` edits `shop/orders.py` and whose `c3` edits `shop/rates.py`, the head holding both.
///
/// Expected behavior:
/// - of the first, the test is changed against `c2`, and reaches `rates.py` against `c3`: it is owed as changed, and `rates.py`, which `c2` holds and `c3` lacks, pulls no test;
/// - of the second, the test is one hop from `orders.py` against `c3` and two from `rates.py` against `c2`: it shows the one hop.
#[test]
fn with_several_merge_bases_a_test_shows_the_first_of_its_reasons() {
    let rates = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let test = with(
        &SHOP,
        "tests/test_orders.py",
        "import shop.orders\n\nx = 1\n",
    );
    let both = with(
        &rates,
        "tests/test_orders.py",
        "import shop.orders\n\nx = 1\n",
    );
    let orders = with(&SHOP, "shop/orders.py", "import shop.rates\n\nx = 1\n");
    let files = with(&rates, "shop/orders.py", "import shop.rates\n\nx = 1\n");

    let changed = crossed(&rates, &test, &both);
    let nearer = crossed(&orders, &rates, &files);

    assert_eq!(changed.base.commits, ["c2", "c3"]);
    assert_eq!(
        owed(&changed),
        these(&[("tests/test_orders.py", "changed")])
    );
    assert_eq!(changed.causes.len(), 1);
    assert_eq!(
        owed(&nearer),
        these(&[("tests/test_orders.py", "1 shop/orders.py")])
    );
}

/// With several merge bases a file that the head does not read whole is a ground where the change touches it against any of them, not against all.
///
/// Scenario: a criss-cross whose merge bases are `c2`, which holds `shop/rates.py` as the head does, in a text that the grammar refuses, and `c3`, which holds it as `c1` did; the head holds `c2`'s file.
///
/// Expected behavior:
/// - the answer holds the ground of a file not read whole, naming `rates.py`, which the change touches against `c3` alone, and that of no recording.
#[test]
fn with_several_merge_bases_a_file_not_read_whole_is_a_ground_where_any_base_differs() {
    let broken = with(&SHOP, "shop/rates.py", "def (\n");

    let impacted = crossed(&broken, &SHOP, &broken);

    let unparsed = Ground::Unparsed {
        files: vec!["shop/rates.py".to_owned()],
    };
    assert_eq!(
        impacted.grounds,
        [unparsed, Ground::Unrecorded(Unrecorded::NotGiven)]
    );
}

/// Returns `held` standing at a place, where a run keeps its graph.
fn standing(held: MemoryTree) -> MemoryTree {
    held.standing_at(Place {
        repository: PathBuf::from("/shop/.git"),
        tree: PathBuf::from("/shop"),
    })
}

/// A file is compared by the content id that its graph was built or kept with, and its bytes are read only where the two ids differ, so that a run that takes both graphs from an earlier one reads no file to find what the change touches.
///
/// Scenario: the working tree edits `shop/rates.py`. The commits `c0`, which holds the edit, and its child `c1`, which does not, are said to hold their files under the one id `t1`, and `HEAD`'s `c2` follows. The change is asked against `c1` of an engine that kept nothing, twice; and, of another, against `c0` and then against `c1`.
///
/// Expected behavior:
/// - of the first engine, both answers owe `test_orders.py`, the second as the first, its graphs kept;
/// - of the second, against `c0` nothing is owed, and against `c1` neither: the graph and the ids kept for `t1` are taken, which are the head's, and `c1`'s own bytes are not read.
#[test]
fn a_file_whose_kept_content_id_is_the_head_s_is_read_no_more() {
    let edited = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let at = |id: &str, files: &Files<'_>| {
        let held = tree(Revision::Fixed(id.to_owned()), files);
        standing(held).holding_files_as("t1")
    };
    let history = MemoryRevisions::new()
        .with("c0", at("c0", &edited))
        .with_parents("c1", at("c1", &SHOP), &["c0"])
        .with_parents("c2", commit("c2", &SHOP), &["c1"])
        .named("HEAD", "c2");
    let fresh = || {
        let working = standing(tree(Revision::Working, &edited));
        engine_of(working, history.clone(), MemoryProjects::new())
    };
    let ask = |engine: &dyn Engine, base: &str| {
        let answer = engine.impact(&Asked::at(FOLDER), &Asking::of(Some(base), None));
        answer.unwrap().tests
    };

    let (first, second) = (fresh(), fresh());
    let (cold, warm) = (ask(&first, "c1"), ask(&first, "c1"));
    let (kept, taken) = (ask(&second, "c0"), ask(&second, "c1"));

    assert_eq!(cold.len(), 1);
    assert_eq!(warm, cold);
    assert_eq!((kept.len(), taken.len()), (0, 0));
}
