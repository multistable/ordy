// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a file became one that may be run, or ceased to be one, between a revision and the working tree or another revision, held to what `git diff` says of it (2.1 of `docs/spec/impact.md`).

use ordy_tree_git::Repository;
use ports::{Changes, Revisions, Tree, TreePath};
use ports_suite::tree::{Folder, Prepared};

use super::asked::{changed, changed_by_git, write};
use crate::git::{checkout, commit, git, states};
use crate::room::room;

/// Returns a clean checkout named `name` of `run.sh` and `plain.txt`, neither of which may be run.
fn plain(name: &str) -> Folder {
    let prepared = Prepared::new()
        .file("plain.txt", "one\n")
        .file("run.sh", "exit 0\n");
    checkout(room(), name, &prepared)
}

/// Returns the change of `run.sh` and of nothing else.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn only_run() -> Changes {
    Changes {
        changed: vec![TreePath::new("run.sh").expect("the path is a path")],
        ..Changes::default()
    }
}

/// A file whose bytes are the same and whose mark that it may be run is not is changed, of the working tree and between two revisions, whichever way it went.
///
/// Scenario: a clean checkout of `run.sh` and `plain.txt`, asked as it is; once the owner of `run.sh` may run it; once its group and all others may and its owner may not, a mark that git does not list; and once that of the owner is recorded, asked of the working tree, and of the two revisions both ways.
///
/// Expected behavior:
/// - as it is, and where the owner may not run it, nothing is changed;
/// - where the owner may, `run.sh` alone is changed, as `git diff` says;
/// - once recorded nothing is changed in the working tree, and between the two revisions `run.sh` alone is, either way.
#[cfg(unix)]
#[test]
fn a_file_that_became_one_that_may_be_run_is_changed() {
    use std::os::unix::fs::PermissionsExt as _;

    let folder = plain("mode-on-the-disk");
    let (home, top) = (folder.home(), folder.path());
    let mode = |mode: u32| {
        let to = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(top.join("run.sh"), to).expect("the mode is set");
    };
    let asked = || (changed(top), changed_by_git(home, top));
    let none = (Changes::default(), Vec::new());

    assert_eq!(asked(), none, "as it is");
    mode(0o744);
    assert_eq!(asked(), (only_run(), only_run().changed), "the owner may");
    mode(0o655);
    assert_eq!(asked(), none, "the others may");
    mode(0o755);
    let _ = commit(home, top, "it may be run");
    assert_eq!(asked(), none, "recorded");

    let opened = Repository::open(top).expect("the folder is a repository");
    let at = |name: &str| opened.tree(name).expect("the revision is listed");
    let (before, after) = (at("HEAD~1"), at("HEAD"));
    assert_eq!(after.changed_since(&before), Ok(only_run()));
    assert_eq!(before.changed_since(&after), Ok(only_run()));
}

/// Where the repository says that the disk's marks are not to be read, the index's is the working tree's, as git has it, so that a disk that keeps none changes nothing.
///
/// Scenario: a checkout whose own configuration sets `core.fileMode` to false and whose `run.sh` is recorded as one that may be run, though the disk does not say so, asked as it is; once the index records `run.sh` as one that may not; and once `plain.txt` is edited beside.
///
/// Expected behavior:
/// - at first nothing is changed; then `run.sh` alone is; then `plain.txt` too, each as `git diff` says.
#[test]
fn where_the_disk_keeps_no_mark_the_index_says_which_file_may_be_run() {
    let folder = plain("mode-in-the-index");
    let (home, top) = (folder.home(), folder.path());
    states(top, "[core]\n\tfileMode = false\n");
    let marked = |as_it: &str| {
        let _ = git(home, top, &["update-index", as_it, "run.sh"]);
    };
    marked("--chmod=+x");
    let _ = commit(home, top, "it may be run");
    let asked = || (changed(top).changed, changed_by_git(home, top));

    let before = asked();
    marked("--chmod=-x");
    let after = asked();
    write(top, "plain.txt", "two\n");
    let beside = asked();

    assert_eq!(before, (Vec::new(), Vec::new()));
    let mut paths = only_run().changed;
    assert_eq!(after, (paths.clone(), paths.clone()));
    paths.insert(0, TreePath::new("plain.txt").expect("the path is a path"));
    assert_eq!(beside, (paths.clone(), paths));
}
