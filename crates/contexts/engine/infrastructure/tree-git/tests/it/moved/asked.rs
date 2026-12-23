// SPDX-License-Identifier: MIT OR Apache-2.0
//! What changed in a checkout since its `HEAD`, asked of the adapter and of `git` alike.

use std::path::Path;

use ordy_tree_git::Repository;
use ports::{Changes, Revisions, Tree, TreePath};

use crate::git::git;

/// Writes `text` to the file `name` of the folder `at`.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(super) fn write(at: &Path, name: &str, text: &str) {
    std::fs::write(at.join(name), text).expect("the file is written");
}

/// Returns what changed in the working tree at `top` since the revision that its `HEAD` names.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(super) fn changed(top: &Path) -> Changes {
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
pub(super) fn changed_by_git(home: &Path, top: &Path) -> Vec<TreePath> {
    let words = ["diff", "--name-only", "--ignore-submodules=none", "HEAD"];
    let printed = git(home, top, &words);
    let paths = printed.split(|byte| *byte == b'\n');
    let paths = paths.filter(|path| !path.is_empty());
    paths
        .map(|path| TreePath::new(path).expect("git writes a path"))
        .collect()
}
