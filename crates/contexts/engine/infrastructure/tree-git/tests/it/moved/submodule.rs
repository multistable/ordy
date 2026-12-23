// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether something moved in a submodule of a working tree since a revision, held to what `git diff` says of it (2.1 of `docs/spec/impact.md`).

use std::path::{Path, PathBuf};

use ordy_tree_git::Repository;
use ports::{Changes, Revisions, Tree, TreePath};
use ports_suite::tree::{Folder, Prepared};

use crate::git::{checkout, git, nested, repository};
use crate::room::room;

/// Returns a clean checkout named `name`, which records a file and, at `sub`, a repository of one commit, which holds `inside.py`.
fn holding_a_submodule(name: &str) -> Folder {
    let prepared = Prepared::new().file("a.txt", "a\n").nested("sub");
    checkout(room(), name, &prepared)
}

/// Writes `text` to the file `name` of the folder `at`.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn write(at: &Path, name: &str, text: &str) {
    std::fs::write(at.join(name), text).expect("the file is written");
}

/// Leaves the folder `at` empty, as a clone that fetches no submodule leaves one.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn left_empty(at: &Path) {
    std::fs::remove_dir_all(at).expect("what the folder holds is removed");
    std::fs::create_dir(at).expect("the empty folder is made");
}

/// Records in the repository at `place` all that stands in it, as one commit.
fn record(home: &Path, place: &Path) {
    let _ = git(home, place, &["add", "--all"]);
    let _ = git(home, place, &["commit", "--quiet", "--message", "a step"]);
}

/// Returns what changed in the working tree at `top` since the revision that its `HEAD` names.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn changed(top: &Path) -> Changes {
    let opened = Repository::open(top).expect("the folder is a repository");
    let base = opened.tree("HEAD").expect("the revision is listed");
    let tree = opened.working_tree().expect("it has a working tree");
    tree.changed_since(&base).expect("the two are compared")
}

/// Returns the paths that `git` says differ between the working tree at `top` and its `HEAD`, a submodule with work of its own among them.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn changed_by_git(home: &Path, top: &Path) -> Vec<TreePath> {
    let words = ["diff", "--name-only", "--ignore-submodules=none", "HEAD"];
    let printed = git(home, top, &words);
    let paths = printed.split(|byte| *byte == b'\n');
    let paths = paths.filter(|path| !path.is_empty());
    paths
        .map(|path| TreePath::new(path).expect("git writes a path"))
        .collect()
}

/// Returns the change of `sub` and of nothing else.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn only_sub() -> Changes {
    Changes {
        changed: vec![TreePath::new("sub").expect("the path is a path")],
        ..Changes::default()
    }
}

/// A submodule in which nothing moved is unmoved, wherever its own folder stands, and so is one that is not checked out.
///
/// Scenario: a clean checkout whose submodule holds `inside.py`, asked as it is; once `inside.py` is written again with its own bytes; once a file is added that the submodule's `.git/info/exclude` ignores; once the submodule's own folder stands at the repository's `.git/modules/sub`, which a file `.git` names, as `git submodule add` lays it out; and once `sub` is left an empty folder.
///
/// Expected behavior:
/// - each time nothing is changed, and `git diff` names nothing.
#[test]
fn a_submodule_in_which_nothing_moved_is_unmoved() {
    let folder = holding_a_submodule("submodule-unmoved");
    let (home, top) = (folder.home(), folder.path());
    let sub = top.join("sub");
    let unmoved = |step: &str| {
        assert_eq!(changed(top), Changes::default(), "{step}");
        assert_eq!(changed_by_git(home, top), [], "{step}");
    };

    unmoved("as it is");
    write(&sub, "inside.py", "inside = 'the nested tree'\n");
    unmoved("written again");
    write(&sub, ".git/info/exclude", "*.log\n");
    write(&sub, "debug.log", "noise\n");
    unmoved("a file ignored");
    std::fs::create_dir(top.join(".git/modules")).expect("the folder is made");
    std::fs::rename(sub.join(".git"), top.join(".git/modules/sub")).expect("it is moved");
    write(&sub, ".git", "gitdir: ../.git/modules/sub\n");
    unmoved("its own folder apart");
    left_empty(&sub);
    unmoved("left empty");
}

/// A submodule in which something moved is changed, and nothing else is.
///
/// Scenario: a clean checkout whose submodule holds `inside.py`, asked once a file is added there; once that file is gone and `inside.py` with it; once `inside.py` stands again, edited; once the edit is recorded as the submodule's second commit; once the repository's index holds that commit; and once `sub` is then left an empty folder.
///
/// Expected behavior:
/// - each time the submodule's path is changed, and nothing else is changed, added, removed or moved, as `git diff` names that path alone.
#[test]
fn a_submodule_in_which_something_moved_is_changed() {
    let folder = holding_a_submodule("submodule-moved");
    let (home, top) = (folder.home(), folder.path());
    let sub = top.join("sub");
    let moved = |step: &str| {
        assert_eq!(changed(top), only_sub(), "{step}");
        assert_eq!(changed_by_git(home, top), only_sub().changed, "{step}");
    };
    let gone = |name: &str| std::fs::remove_file(sub.join(name)).expect("the file is removed");

    write(&sub, "more.py", "");
    moved("a file added");
    gone("more.py");
    gone("inside.py");
    moved("a file removed");
    write(&sub, "inside.py", "inside = 2\n");
    moved("a file edited");
    record(home, &sub);
    moved("another commit");
    let _ = git(home, top, &["add", "sub"]);
    moved("another commit, in the index");
    left_empty(&sub);
    moved("another commit in the index, left empty");
}

/// Something moved in a repository that a submodule holds, and records, moved in the submodule.
///
/// Scenario: a checkout whose submodule records a repository `within`, asked as it is, and once a file of `within` is edited.
///
/// Expected behavior:
/// - at first nothing is changed, and then the submodule's path alone, as `git diff` says.
#[test]
fn what_moved_in_a_repository_within_a_submodule_moved_in_the_submodule() {
    let folder = holding_a_submodule("submodule-within");
    let (home, top) = (folder.home(), folder.path());
    let sub = top.join("sub");
    let within = sub.join("within");
    std::fs::create_dir(&within).expect("the folder is made");
    nested(home, &within);
    record(home, &sub);
    record(home, top);

    let before = (changed(top), changed_by_git(home, top));
    write(&within, "inside.py", "inside = 2\n");
    let after = (changed(top), changed_by_git(home, top));

    assert_eq!(before, (Changes::default(), Vec::new()));
    assert_eq!(after, (only_sub(), only_sub().changed));
}

/// A submodule of which nothing can be told is changed: it is never taken for unmoved.
///
/// Scenario: a clean checkout, asked once its submodule's `HEAD` names a commit that it does not hold, and once `sub` is a repository with no commit.
///
/// Expected behavior:
/// - each time the submodule's path is changed, and nothing else is.
#[test]
fn a_submodule_of_which_nothing_can_be_told_is_changed() {
    let folder = holding_a_submodule("submodule-untold");
    let (home, top) = (folder.home(), folder.path());
    let sub = top.join("sub");

    write(&sub, ".git/HEAD", &format!("{}\n", "1".repeat(40)));
    assert_eq!(changed(top), only_sub(), "a commit that it does not hold");
    left_empty(&sub);
    repository(home, &sub);
    assert_eq!(changed(top), only_sub(), "no commit");
}

/// Repositories that stand each in the one before are read eight deep, and what stands deeper is taken for changed, so that no depth of a tree passes the stack.
///
/// Scenario: nine repositories stand beneath a checkout, each at `sub` of the one before and recorded there, so that nothing moved. The checkout is asked, which holds nine, and then the first of the nine, which holds eight.
///
/// Expected behavior:
/// - of the checkout, `sub` is changed, though nothing moved in it; and of the first of the nine nothing is.
#[test]
fn a_repository_more_than_eight_deep_is_taken_for_changed() {
    let folder = Folder::fresh(room(), "submodule-deep");
    let home = folder.home();
    let inner = |above: &PathBuf| Some(above.join("sub"));
    let places = std::iter::successors(Some(folder.path().to_path_buf()), inner);
    let places: Vec<PathBuf> = places.take(10).collect();
    for place in &places {
        std::fs::create_dir_all(place).expect("the folder is made");
        repository(home, place);
        write(place, "a.txt", "a\n");
    }
    for place in places.iter().rev() {
        record(home, place);
    }

    assert_eq!(changed(&places[0]), only_sub(), "nine deep");
    assert_eq!(changed(&places[1]), Changes::default(), "eight deep");
}
