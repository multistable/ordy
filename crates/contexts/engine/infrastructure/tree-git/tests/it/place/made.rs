// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of a file's place prepare and ask: a repository with a
//! file of rules in it, a stated exclude file, what stands in place of
//! the repository's own `info/exclude`, and how a working tree is
//! refused.

use std::path::{Path, PathBuf};

use ordy_tree_git::Repository;
use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::git;
use crate::room::holding;

/// What opens the refusal of a stated exclude file.
pub(super) const STATED: &str = "The exclude file that the repository's own configuration states";

/// What opens the refusal of the repository's own `info/exclude`.
pub(super) const KEPT: &str = "The repository's own `info/exclude`";

/// Returns a repository named `name`, with a home beside it, that holds
/// `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`, none
/// recorded, and whose own files ignore nothing.
pub(super) fn drafted(name: &str) -> Folder {
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n")
        .file("policy/hidden", "*.bak\n");
    holding(name, &files)
}

/// States `path` as the exclude file of the repository at `top`, in the
/// repository's own configuration.
pub(super) fn state(home: &Path, top: &Path, path: &str) {
    let _ = git(home, top, &["config", "--local", "core.excludesFile", path]);
}

/// Returns the refusal of the working tree at `top`, where it is refused
/// as unreadable when it is made: what opens the refusal, and why.
pub(super) fn refusal_at(top: &Path) -> Option<(String, String)> {
    match Repository::open(top).and_then(|repository| repository.working_tree()) {
        Err(TreeError::Unreadable { what, why }) => Some((what, why)),
        Ok(_) | Err(_) => None,
    }
}

/// Puts `stands` in place of the `info/exclude` of the repository at
/// `top`, whatever stands there, and returns its path.
pub(super) fn in_place_of_the_kept(top: &Path, stands: &dyn Fn(&Path)) -> PathBuf {
    let kept = top.join(".git/info/exclude");
    let _ = std::fs::remove_file(&kept);
    stands(&kept);
    kept
}
