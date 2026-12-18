// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head of a check: the working tree as it stands, or the revision that `--at` names, and the head's commit (2.1 and 2.2 of `docs/spec/check.md`).

use ports::{MemoryProjects, MemoryRevisions};

use super::{FOLDER, NAMED, engine, history, judged};
use crate::check::{Named, Unjudged};
use crate::engine::{Asked, Engine};
use crate::question::Unanswered;
use crate::resolve::{Side, Unresolved};

/// The files that every revision here holds.
const BASE: [(&str, &str); 3] = [
    ("shop/__init__.py", ""),
    ("shop/a.py", "import shop.b\n"),
    ("shop/b.py", "x = 1\n"),
];

/// With no `--at` the head is the working tree, work that no commit holds among it, over `HEAD`'s commit; with `--at` it is the revision's files alone.
///
/// Scenario: `c1` and `c2` hold `shop/a.py` importing `shop.b`; the working tree's `shop/b.py` imports `shop.a` too, which no commit holds. The check is asked as the folder stands, and at `c2`.
///
/// Expected behavior:
/// - as it stands, its commit is `c2`, the working tree is read, and the cycle of the two files is one new breach;
/// - at `c2`, its commit is `c2`, no working tree is read, and nothing is new.
#[test]
fn the_head_is_the_working_tree_over_head_s_commit_or_the_revision_that_at_names() {
    let mut working = BASE.to_vec();
    working[2] = ("shop/b.py", "import shop.a\n");
    let engine = engine(&working, history(&BASE, &BASE), MemoryProjects::new());

    let standing = judged(&engine).unwrap();
    let at = engine
        .judge(
            &Asked::at(FOLDER).at_revision("c2"),
            None,
            Named::AtMost(NAMED),
        )
        .unwrap();

    let fingerprints: Vec<[String; 2]> = standing
        .new
        .iter()
        .map(|found| found.fingerprint.clone())
        .collect();
    assert_eq!(
        (standing.commit.as_str(), standing.working, fingerprints),
        (
            "c2",
            true,
            vec![["shop/a.py".to_owned(), "shop/b.py".to_owned()]]
        )
    );
    assert_eq!(
        (at.commit.as_str(), at.working, at.new.len()),
        ("c2", false, 0)
    );
}

/// A repository whose `HEAD` names no commit is refused `no_such_revision` of `HEAD`, on the side of the head.
///
/// Scenario: the folder's history holds no commit, and its working tree holds files; the check is asked.
///
/// Expected behavior:
/// - it is refused as no such revision `HEAD`, of the folder asked, a revision that `--at` would have named.
#[test]
fn a_repository_whose_head_names_no_commit_is_refused() {
    let engine = engine(&BASE, MemoryRevisions::new(), MemoryProjects::new());

    let refused = judged(&engine);

    assert_eq!(
        refused,
        Err(Unjudged::from(Unresolved::of(
            Unanswered::NoSuchRevision {
                folder: FOLDER.to_owned(),
                revision: "HEAD".to_owned(),
            },
            Side::Head,
        )))
    );
}
