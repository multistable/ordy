// SPDX-License-Identifier: MIT OR Apache-2.0
//! The adapter through its public surface, on folders that each test makes
//! under cargo's folder for a test's files: `suite.rs` holds it to the
//! suite of the cache, with the damage and the closing that only a disk
//! has; `graph.rs` a tree's graph, kept, damaged, closed, refreshed and
//! pruned beside its pack; `folders.rs` the memory of a tree's folders,
//! kept, closed, refreshed and pruned the same way; `recording.rs` the
//! recording of a run, kept, refreshed and pruned the same way; `revisions.rs` what
//! is kept of a repository's fixed revisions; `folder.rs` where the cache's folder stands; `prune.rs` what
//! the prune removes, what a run that reads refreshes, and what a tree that
//! no run wrote starts from once the newest is gone; and `trust.rs`
//! the folders that are not used, what stands where a file of the cache
//! should, and what the prune leaves that is not the cache's.

mod folder;
mod folders;
mod graph;
mod prune;
mod recording;
mod revisions;
mod suite;
mod trust;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Returns the folder named `name` under cargo's folder for a test's
/// files, made empty, that only the user may write.
fn fresh(name: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("cache-disk")
        .join(name);
    let _ = std::fs::remove_dir_all(&folder);
    let made = std::fs::create_dir_all(&folder)
        .and_then(|()| std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)));
    assert!(made.is_ok(), "{} is made: {made:?}", folder.display());
    folder
}

/// Returns the time `seconds` after the Unix epoch.
fn at(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

/// Returns every file under `folder`, at any depth.
fn files(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.push(path);
        }
    }
    found.sort();
    found
}
