// SPDX-License-Identifier: MIT OR Apache-2.0
//! The walk back along a history's first parents: each commit's files added or changed, a merge against its first parent, a move and a deletion; and a history that cannot be read further here, a shallow clone's and one made with no trees.

use std::ops::ControlFlow;

use ordy_tree_git::Repository;
use ports::{Revisions, Walked};
use ports_suite::tree::{Folder, Prepared};

use super::refused::cloned;
use crate::git::{checkout, commit, git};
use crate::room::room;

/// Returns what a walk back from `HEAD` of the repository at `path` gives, commit by commit, each answered `each`, and how it ends.
#[expect(
    clippy::expect_used,
    reason = "what a test asks fails as an assertion does, by a panic: only tests call it"
)]
fn walked(path: &std::path::Path, each: ControlFlow<()>) -> (Vec<Vec<String>>, Walked) {
    let repository = Repository::open(path).expect("the folder is a repository");
    let mut given = Vec::new();
    let ended = repository.first_parents("HEAD", &mut |paths| {
        given.push(paths);
        each
    });
    (given, ended)
}

/// Returns a repository named `name` whose history is, from its root: `a.py` and `test_a.py`; `a.py` edited; `a.py` moved to `b.py`; `test_a.py` deleted; and, on the main line, `b.py` edited and then a branch that added `c.py` merged.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn made(name: &str) -> Folder {
    let files = Prepared::new()
        .file("a.py", "a = 1\n")
        .file("test_a.py", "import a\n");
    let folder = checkout(room(), name, &files);
    let (home, path) = (folder.home(), folder.path());
    std::fs::write(path.join("a.py"), "a = 2\n").unwrap();
    let _ = commit(home, path, "a.py edited");
    std::fs::rename(path.join("a.py"), path.join("b.py")).unwrap();
    let _ = commit(home, path, "a.py moved");
    std::fs::remove_file(path.join("test_a.py")).unwrap();
    let _ = commit(home, path, "test_a.py deleted");
    let _ = git(home, path, &["switch", "--quiet", "--create", "side"]);
    std::fs::write(path.join("c.py"), "c = 1\n").unwrap();
    let _ = commit(home, path, "c.py added");
    let _ = git(home, path, &["switch", "--quiet", "-"]);
    std::fs::write(path.join("b.py"), "b = 3\n").unwrap();
    let _ = commit(home, path, "b.py edited");
    let _ = git(
        home,
        path,
        &["merge", "--quiet", "--no-ff", "--no-edit", "side"],
    );
    folder
}

/// The walk gives each commit along the first parents with the files that it added or changed, a merge against its first parent, a move at its new path and a deletion alone as no file, and ends whole at the root.
///
/// Scenario: the history of `made` is walked back from `HEAD` to its end, and again broken at the first commit.
///
/// Expected behavior:
/// - the merge gives `c.py`; the edit `b.py`; the deletion nothing; the move `b.py`; the edit `a.py`; and the root `a.py` and `test_a.py`, the commit on the branch never;
/// - the walk ends whole;
/// - broken at the first commit, it gives the merge's `c.py` alone and ends stopped.
#[test]
fn the_walk_gives_each_commit_along_the_first_parents_with_its_files_added_or_changed() {
    let folder = made("walked");

    let whole = walked(folder.path(), ControlFlow::Continue(()));
    let broken = walked(folder.path(), ControlFlow::Break(()));

    let given: &[&[&str]] = &[
        &["c.py"],
        &["b.py"],
        &[],
        &["b.py"],
        &["a.py"],
        &["a.py", "test_a.py"],
    ];
    assert_eq!(
        whole,
        (
            given
                .iter()
                .map(|paths| paths.iter().map(|path| (*path).to_owned()).collect())
                .collect(),
            Walked::Whole
        )
    );
    assert_eq!(broken, (vec![vec!["c.py".to_owned()]], Walked::Stopped));
}

/// A walk ends cut where the history cannot be read further here: at a shallow clone's cut, and at the first tree that a clone made with no trees lacks.
///
/// Scenario: the history of `made`, which lets a clone filter its objects, is cloned at a depth of two, and cloned with no trees; each clone is walked back from `HEAD`.
///
/// Expected behavior:
/// - the shallow clone gives the merge's `c.py` and ends cut, since the edit before it has no parent held;
/// - the clone with no trees gives nothing and ends cut.
#[test]
fn a_walk_ends_cut_at_a_shallow_clone_s_cut_and_at_a_tree_that_a_clone_lacks() {
    let folder = made("walked-cut");
    let _ = git(
        folder.home(),
        folder.path(),
        &["config", "uploadpack.allowFilter", "true"],
    );

    let shallow = cloned(&folder, "shallow", &["--depth", "2"]);
    let treeless = cloned(&folder, "treeless", &["--filter=tree:0"]);
    let (shallow, treeless) = (
        walked(&shallow, ControlFlow::Continue(())),
        walked(&treeless, ControlFlow::Continue(())),
    );

    assert_eq!(shallow, (vec![vec!["c.py".to_owned()]], Walked::Cut));
    assert_eq!(treeless, (Vec::new(), Walked::Cut));
}
