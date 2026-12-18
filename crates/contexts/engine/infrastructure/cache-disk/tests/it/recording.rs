// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recording of a run on disk: held to the suite's keeping of a
//! recording, and refreshed and pruned beside its pack as the memory of
//! folders is.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use impact::{Actor, Ran, Recorded, Recording};
use ordy_cache_disk::DiskCaches;
use ports::{Cache, Caches, Kept, Place, Stored, TreePath};
use ports_suite::cache::{EXTRACTOR, assert_keeps_a_recording_for_the_next_run};

use crate::{at, files, fresh};

/// The second at which the first run begins, in 2004.
const FIRST: u64 = 1_100_000_000;

/// A day, in seconds.
const DAY: u64 = 24 * 60 * 60;

/// The key that the recording is kept under.
const KEY: &[u8] = b"run.jsonl";

/// Returns a recording in which the run as a whole opened `a.yaml`.
fn recording() -> Recording {
    let recorded = Recorded {
        name: "nightly".to_owned(),
        revision: "c1".to_owned(),
        ran: Ran::Whole,
        actors: vec![Actor::Run],
    };
    Recording::new(
        recorded,
        [("a.yaml".to_owned(), [vec![0], vec![], vec![], vec![]])],
    )
}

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

/// Returns the files under `root` whose name ends in `.recording`.
fn recordings(root: &Path) -> Vec<PathBuf> {
    files(root)
        .into_iter()
        .filter(|place| place.extension().is_some_and(|found| found == "recording"))
        .collect()
}

/// The caches on disk keep the recording of a run for the next run of its place and extractor alone.
///
/// Scenario: caches in a fresh folder are held to the suite's keeping of a recording for the next run.
///
/// Expected behavior:
/// - a place that no run kept a recording for gives none, and a recording kept is written and given back as kept;
/// - another extractor, another tree, another repository and another key are given none, and a recording kept again takes the place of the first.
#[test]
fn the_caches_on_disk_keep_a_recording_for_the_next_run() {
    assert_keeps_a_recording_for_the_next_run(&caches(&fresh("recording-next"), at(FIRST)));
}

/// The recording given refreshes its file, and the prune removes one that no run read for 7 days.
///
/// Scenario: in a folder that the first run makes, the trees `read` and `unread` each have one file's facts and a recording kept, and every file is aged to the first run's second; the recording of `read` is asked two days later; then a run 8 days after the first writes the facts of a third tree, which prunes.
///
/// Expected behavior:
/// - the recording of `read` is given two days later, and one recording's file then bears that run's time;
/// - after the prune, one recording stands, that of `read`, which is given.
#[test]
fn a_recording_is_refreshed_when_given_and_pruned_when_not() {
    let root = fresh("recording-refresh").join("cache");
    let (read, unread) = (place("/read"), place("/unread"));
    for tree in [&read, &unread] {
        written(
            &caches(&root, at(FIRST)),
            tree,
            tree.tree.as_os_str().as_encoded_bytes(),
        );
        assert_eq!(
            caches(&root, at(FIRST)).keep_recording(tree, EXTRACTOR, KEY, &recording()),
            Stored::Written,
            "the recording is written"
        );
    }
    for file in files(&root) {
        let set = fs::File::options()
            .write(true)
            .open(&file)
            .and_then(|opened| opened.set_modified(at(FIRST)));
        assert!(set.is_ok(), "the time of {} is set", file.display());
    }

    let given = caches(&root, at(FIRST + 2 * DAY)).recording(&read, EXTRACTOR, KEY);
    let refreshed = recordings(&root)
        .iter()
        .filter(|file| {
            fs::metadata(file)
                .and_then(|metadata| metadata.modified())
                .ok()
                == Some(at(FIRST + 2 * DAY))
        })
        .count();
    written(
        &caches(&root, at(FIRST + 8 * DAY)),
        &place("/third"),
        b"third",
    );

    assert_eq!(given, Some(recording()));
    assert_eq!(refreshed, 1, "one recording's file is refreshed");
    assert_eq!(
        recordings(&root).len(),
        1,
        "one recording stands after the prune"
    );
    assert_eq!(
        caches(&root, at(FIRST + 8 * DAY)).recording(&read, EXTRACTOR, KEY),
        Some(recording())
    );
}

/// Writes the facts of one file, `a.py`, of content `content`, for the tree at `tree`, which prunes once a day.
fn written(caches: &DiskCaches, tree: &Place, content: &[u8]) {
    if let (Some(cache), Ok(path)) = (caches.at(tree, EXTRACTOR), TreePath::new("a.py")) {
        cache.keep(
            &path,
            None,
            facts::ContentId::of(content),
            Kept::Made(b"facts".to_vec()),
        );
        assert_eq!(cache.write(), Stored::Written, "the facts are written");
    }
}
