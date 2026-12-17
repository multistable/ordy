// SPDX-License-Identifier: MIT OR Apache-2.0
//! The prune: once a day at most, what no run has written or refreshed for
//! 30 days is removed, and so is a file that a write left behind, and a
//! folder that is left empty. A folder of another codec's major or
//! extractor goes once its newest pack is that old. What cannot be
//! removed stays, and the next prune tries again.
//!
//! Only a folder that holds the cache's tag, which a run writes only into
//! the folder that it made, is pruned; and in it, only what the cache
//! writes, by its name, and no link, nor anything behind one.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::folder::{
    FACTS, FOLDERS, GRAPH, NEWEST, PACK, PART, PRUNED, RECORDING, REVISIONS, TAG, TAGGED,
};
use super::kept::graph_named;
use super::opened::{Found, Opened};

/// A day.
pub(super) const DAY: Duration = Duration::from_hours(24);

/// How long a pack is kept that no run wrote or refreshed.
const KEPT: Duration = Duration::from_hours(30 * 24);

/// Returns when the file at `place` was last changed, where it can be read.
fn changed(place: &Path) -> Option<SystemTime> {
    fs::symlink_metadata(place)
        .and_then(|metadata| metadata.modified())
        .ok()
}

/// Returns whether `place` is a folder, and not a link to one.
fn folder(place: &Path) -> bool {
    fs::symlink_metadata(place).is_ok_and(|metadata| metadata.is_dir())
}

/// Returns whether `place` is a regular file, and not a link to one.
fn file(place: &Path) -> bool {
    fs::symlink_metadata(place).is_ok_and(|metadata| metadata.is_file())
}

/// Returns whether `text` is one decimal digit or more, and nothing else.
fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Returns whether `text` is 32 hexadecimal digits in lower case, as the
/// cache names a repository's folder and a tree's pack.
fn hexadecimal(text: &str) -> bool {
    text.len() == 32
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Returns whether `name` is that of a folder of a codec's major and an
/// extractor: `v`, digits, `-e` and digits.
fn of_a_major(name: &str) -> bool {
    name.strip_prefix('v')
        .and_then(|rest| rest.split_once("-e"))
        .is_some_and(|(major, extractor)| digits(major) && digits(extractor))
}

/// Returns whether `name` is one that `ours` says the cache writes, or
/// one of those as a write left it behind, with the writer's process and
/// number.
fn as_written(name: &str, ours: impl Fn(&str) -> bool) -> bool {
    let behind = name.strip_suffix(".new").and_then(|rest| {
        let (rest, number) = rest.rsplit_once('.')?;
        let (name, process) = rest.rsplit_once('.')?;
        Some(ours(name) && digits(process) && digits(number))
    });
    ours(name) || behind == Some(true)
}

/// Returns whether `name` is that of a file that the cache writes in a
/// repository's folder: a pack, the pack of its fixed revisions, a graph
/// of a tree or of a part of its codebase, a memory of folders, a
/// recording, the name of the newest, or any of them as a write left it
/// behind.
fn written_here(name: &str) -> bool {
    let pack = |name: &str| name.strip_suffix(PACK).is_some_and(hexadecimal);
    let graph = |name: &str| {
        name.strip_suffix(GRAPH)
            .map(|tree| tree.strip_suffix(PART).unwrap_or(tree))
            .is_some_and(hexadecimal)
    };
    let folders = |name: &str| name.strip_suffix(FOLDERS).is_some_and(hexadecimal);
    let recording = |name: &str| name.strip_suffix(RECORDING).is_some_and(hexadecimal);
    let revisions = |name: &str| name.strip_suffix(PACK) == Some(REVISIONS);
    as_written(name, |name| {
        pack(name)
            || revisions(name)
            || graph(name)
            || folders(name)
            || recording(name)
            || name == NEWEST
    })
}

/// Prunes the files of `folder`, as `ours` names those that the cache
/// writes there, that are older than 30 days, and the folder itself
/// where it is left empty.
fn stale_pruned(folder: &Path, begun: SystemTime, ours: impl Fn(&str) -> bool) {
    for (name, place) in names(folder) {
        let stale = changed(&place).is_some_and(|when| when + KEPT < begun);
        if stale && ours(&name) && file(&place) {
            let _ = fs::remove_file(&place);
        }
    }
    let _ = fs::remove_dir(folder);
}

/// Returns the names in the folder `folder`, each with its path.
fn names(folder: &Path) -> Vec<(String, std::path::PathBuf)> {
    fs::read_dir(folder).map_or_else(
        |_| Vec::new(),
        |entries| {
            entries
                .flatten()
                .filter_map(|entry| Some((entry.file_name().into_string().ok()?, entry.path())))
                .collect()
        },
    )
}

/// Prunes the cache's folder `root`, for a run that began at `begun`,
/// unless it holds no tag of the cache, or was pruned less than a day
/// before.
pub(super) fn pruned(root: &Path, begun: SystemTime) {
    let Found::Opened(opened) = Opened::root(root) else {
        return;
    };
    let tagged = opened
        .bounded(TAG, 512)
        .is_some_and(|bytes| bytes == TAGGED.as_bytes());
    let last = opened.writable(PRUNED);
    let recent = last
        .as_ref()
        .and_then(|last| {
            last.metadata()
                .and_then(|metadata| metadata.modified())
                .ok()
        })
        .is_some_and(|when| when + DAY > begun);
    if !tagged || recent || opened.whole(PRUNED, b"").is_err() {
        return;
    }
    if let Some(file) = opened.writable(PRUNED) {
        let _ = file.set_modified(begun);
    }
    let facts = root.join(FACTS);
    if !folder(&facts) {
        return;
    }
    for (name, major) in names(&facts) {
        if !of_a_major(&name) || !folder(&major) {
            continue;
        }
        for (name, repository) in names(&major) {
            if hexadecimal(&name) && folder(&repository) {
                repository_pruned(&repository, begun);
            }
        }
        let _ = fs::remove_dir(&major);
    }
}

/// Prunes the folder `folder` of one repository: each pack, graph, memory
/// of folders and recording of a run, and each file left behind, that is
/// older than 30 days, and so each graph of a fixed revision in its folder of them,
/// which goes where it is left empty; the name of its newest where that
/// pack is gone, and the folder itself where it is left empty.
fn repository_pruned(folder: &Path, begun: SystemTime) {
    let revisions = folder.join(REVISIONS);
    if self::folder(&revisions) {
        stale_pruned(&revisions, begun, |name| as_written(name, graph_named));
    }
    stale_pruned(folder, begun, |name| name != NEWEST && written_here(name));
    let newest = folder.join(NEWEST);
    let opened = match Opened::root(folder) {
        Found::Opened(opened) => Some(opened),
        Found::Absent | Found::Refused => None,
    };
    let name = opened
        .and_then(|opened| opened.bounded(NEWEST, 33))
        .and_then(|name| String::from_utf8(name).ok())
        .unwrap_or_default();
    if file(&newest) && !file(&folder.join(format!("{name}{PACK}"))) {
        let _ = fs::remove_file(&newest);
    }
    let _ = fs::remove_dir(folder);
}
