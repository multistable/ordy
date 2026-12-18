// SPDX-License-Identifier: MIT OR Apache-2.0
//! The memory of a tree's folders on disk: held to the suite of a memory
//! of folders, with the damage and the closing that only a disk has; read
//! as none where what stands in its place is no file; and refreshed and
//! pruned beside its pack.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use ordy_cache_disk::DiskCaches;
use ports::{Cache, Caches, Kept, Place, Stored, TreePath};
use ports_suite::cache::{
    EXTRACTOR, assert_keeps_folders_for_the_next_run, assert_reads_damaged_folders_as_nothing,
    assert_refuses_nothing_when_folders_are_not_written,
};

use crate::{at, files, fresh};

/// The second at which the first run begins, in 2004.
const FIRST: u64 = 1_100_000_000;

/// A day, in seconds.
const DAY: u64 = 24 * 60 * 60;

/// Returns the caches in `root` for a run that began at `begun`.
fn caches(root: &Path, begun: SystemTime) -> DiskCaches {
    DiskCaches::new(Some(root.to_path_buf()), begun)
}

/// Returns the place of the repository and tree `tree`.
fn place(tree: &str) -> Place {
    Place {
        repository: PathBuf::from(tree),
        tree: PathBuf::from(tree),
    }
}

/// Returns the files under `root` whose name ends in `.folders`.
fn memories(root: &Path) -> Vec<PathBuf> {
    files(root)
        .into_iter()
        .filter(|place| place.extension().is_some_and(|found| found == "folders"))
        .collect()
}

/// The caches on disk keep the memory of a tree's folders for the next run of its place and extractor alone, and refuse nothing when it cannot be written.
///
/// Scenario: caches in a fresh folder are held to the suite's keeping of folders for the next run; caches in another fresh folder to its refusing nothing when folders are not written, every folder of the cache's then set to a mode that refuses writing, and given back its mode at the end.
///
/// Expected behavior:
/// - a place that no run kept a memory for gives none, and a memory kept is written and given back as kept;
/// - another extractor, another tree and another repository are given none, and a memory kept again takes the place of the first;
/// - once closed, a run that keeps another is told that it was not written, and why, and the next run is given the memory kept before.
#[test]
fn the_caches_on_disk_keep_the_memory_of_folders_for_the_next_run() {
    assert_keeps_folders_for_the_next_run(&caches(&fresh("folders-next"), at(FIRST)));
    let root = fresh("folders-closed");
    let mut closed: Vec<PathBuf> = Vec::new();
    assert_refuses_nothing_when_folders_are_not_written(&caches(&root, at(FIRST)), || {
        closed = files(&root)
            .iter()
            .filter_map(|file| file.parent().map(Path::to_path_buf))
            .collect();
        closed.dedup();
        for folder in &closed {
            fs::set_permissions(folder, fs::Permissions::from_mode(0o555))
                .unwrap_or_else(|error| panic!("{folder:?} is closed: {error}"));
        }
    });
    for folder in &closed {
        let _ = fs::set_permissions(folder, fs::Permissions::from_mode(0o700));
    }
}

/// A pipe where the memory of a tree's folders should be is read as none, and a run writes over it.
///
/// Scenario: caches in a fresh folder are held to the suite's reading of damaged folders as nothing, the file of the memory replaced by a pipe; the bytes themselves are the tree's to judge, by the seal that it writes in them.
///
/// Expected behavior:
/// - a run keeps a memory and writes it;
/// - with a pipe in its place, the next run is given none;
/// - a memory kept again is given to the run after it.
#[test]
fn a_pipe_in_the_place_of_the_memory_of_folders_is_read_as_none() {
    let root = fresh("folders-piped");
    assert_reads_damaged_folders_as_nothing(&caches(&root, at(FIRST)), || {
        for memory in memories(&root) {
            fs::remove_file(&memory).unwrap_or_else(|error| panic!("{memory:?}: {error}"));
            let made = Command::new("mkfifo").arg(&memory).status();
            assert!(made.is_ok_and(|status| status.success()), "a pipe is made");
        }
    });
}

/// The memory of a tree's folders given refreshes its file where it is older than a day, and the prune removes one that no run read for 7 days.
///
/// Scenario: in a folder that the first run makes, the trees `read` and `unread` each have one file's facts and the memory of their folders kept, and every file is aged to the first run's second; the memory of `read` is asked two days later; then a run 8 days after the first writes the facts of a third tree, which prunes.
///
/// Expected behavior:
/// - the memory of `read` is given two days later, and its file's time is then that run's;
/// - after the prune, the memory of `read` stands, and is given, and that of `unread` is gone: one memory.
#[test]
fn the_memory_of_folders_is_refreshed_when_given_and_pruned_when_not() {
    let root = fresh("folders-refresh").join("cache");
    let (read, unread) = (place("/read"), place("/unread"));
    for tree in [&read, &unread] {
        let caches = caches(&root, at(FIRST));
        if let (Some(cache), Ok(path)) = (caches.at(tree, EXTRACTOR), TreePath::new("a.py")) {
            let content = facts::ContentId::of(tree.tree.as_os_str().as_encoded_bytes());
            cache.keep(&path, None, content, Kept::Made(b"facts".to_vec()));
            assert_eq!(cache.write(), Stored::Written, "the facts are written");
        }
        assert_eq!(
            caches.keep_folders(tree, EXTRACTOR, b"folders"),
            Stored::Written,
            "the memory is written"
        );
    }
    for file in files(&root) {
        let set = fs::File::options()
            .write(true)
            .open(&file)
            .and_then(|opened| opened.set_modified(at(FIRST)));
        assert!(set.is_ok(), "the time of {} is set", file.display());
    }

    let given = caches(&root, at(FIRST + 2 * DAY)).folders(&read, EXTRACTOR);
    let times: Vec<Option<SystemTime>> = memories(&root)
        .iter()
        .map(|file| {
            fs::metadata(file)
                .and_then(|metadata| metadata.modified())
                .ok()
        })
        .collect();
    if let (Some(cache), Ok(path)) = (
        caches(&root, at(FIRST + 8 * DAY)).at(&place("/third"), EXTRACTOR),
        TreePath::new("a.py"),
    ) {
        cache.keep(
            &path,
            None,
            facts::ContentId::of(b"third"),
            Kept::Made(b"facts".to_vec()),
        );
        assert_eq!(cache.write(), Stored::Written, "the third tree is written");
    }

    assert_eq!(given.as_deref(), Some(&b"folders"[..]));
    assert_eq!(
        times
            .iter()
            .filter(|time| **time == Some(at(FIRST + 2 * DAY)))
            .count(),
        1,
        "one memory's file is refreshed"
    );
    assert_eq!(
        memories(&root).len(),
        1,
        "one memory stands after the prune"
    );
    assert_eq!(
        caches(&root, at(FIRST + 8 * DAY))
            .folders(&read, EXTRACTOR)
            .as_deref(),
        Some(&b"folders"[..])
    );
}
