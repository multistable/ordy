// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cache on disk, held to the suite of the cache.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use ordy_cache_disk::DiskCaches;
use ports::{Caches, Place};
use ports_suite::cache::{
    EXTRACTOR, assert_keeps_again_by_stamp_what_it_trusts, assert_keeps_each_place_apart,
    assert_keeps_for_the_next_run, assert_keeps_from_threads, assert_reads_damage_as_nothing,
    assert_refuses_nothing_when_not_written,
    assert_starts_a_tree_from_a_part_only_where_no_whole_is_kept,
    assert_trusts_a_stamp_only_once_settled,
};

use crate::{at, files, fresh};

/// The second at which each run of these tests begins, in 2004: after
/// every stamp that the suite keeps, and before any file that the tests
/// write, so that no prune removes one.
const BEGUN: u64 = 1_100_000_000;

/// Returns the caches in a fresh folder named `name`.
fn caches(name: &str) -> (PathBuf, DiskCaches) {
    let root = fresh(name);
    (root.clone(), DiskCaches::new(Some(root), at(BEGUN)))
}

/// Returns the packs under `root`.
fn packs(root: &Path) -> Vec<PathBuf> {
    let packs: Vec<PathBuf> = files(root)
        .into_iter()
        .filter(|place| place.extension().is_some_and(|ending| ending == "pack"))
        .collect();
    assert!(
        !packs.is_empty(),
        "a pack was written under {}",
        root.display()
    );
    packs
}

/// The caches on disk keep what one run kept for the next run of the place, and nothing else.
///
/// Scenario: caches in a fresh folder are held to the suite's keeping for the next run.
///
/// Expected behavior:
/// - a place that no run wrote gives nothing, and what a run keeps is not read back by that run;
/// - a run that kept something writes it, and the next run reads each file kept with its stamp by that stamp and by its content id;
/// - a file kept with no stamp is read by its content id alone, and a stamp that differs, or kept for another path, gives nothing;
/// - a run that keeps what it read, as it read it, writes nothing;
/// - a run that keeps less writes, and the next run reads only what it kept.
#[test]
fn the_caches_on_disk_keep_what_one_run_kept_for_the_next() {
    assert_keeps_for_the_next_run(&caches("next").1);
}

/// The caches on disk keep each place, repository and extractor apart.
///
/// Scenario: caches in a fresh folder are held to the suite's keeping of each place apart.
///
/// Expected behavior:
/// - a tree of another repository, and the same place for another extractor, read nothing of what was kept;
/// - another tree of the same repository, that no run wrote, reads the facts by their content ids, and no stamp;
/// - a third tree reads what the newest tree of the repository kept, and not what the first kept alone;
/// - the first tree still reads what it kept.
#[test]
fn the_caches_on_disk_keep_each_place_apart() {
    assert_keeps_each_place_apart(&caches("apart").1);
}

/// The caches on disk start a tree that no run wrote from a part only where no tree of its repository was written whole.
///
/// Scenario: caches in a fresh folder are held to the suite's starting a tree from a part only where no whole is kept: a first tree of a repository written as a part, and a tree that no run wrote opened; a second written whole, a third that keeps a file of its own written as a part, and a fourth, that no run wrote, opened.
///
/// Expected behavior:
/// - the tree opened after the first reads its facts;
/// - the fourth reads the second tree's facts by their content ids, and none that the third kept;
/// - the third still reads what it kept.
#[test]
fn the_caches_on_disk_start_a_tree_from_a_part_only_where_no_whole_is_kept() {
    assert_starts_a_tree_from_a_part_only_where_no_whole_is_kept(&caches("parted").1);
}

/// The caches on disk keep what several threads keep at once.
///
/// Scenario: caches in a fresh folder are held to the suite's keeping from four threads at once.
///
/// Expected behavior:
/// - the run that kept from several threads writes;
/// - the next run reads every file that each thread kept.
#[test]
fn the_caches_on_disk_keep_what_several_threads_keep_at_once() {
    assert_keeps_from_threads(&caches("threads").1);
}

/// The caches on disk read a pack as nothing kept, whatever damaged it, and write over it.
///
/// Scenario: in a fresh folder each time, caches are held to the suite's reading of damage as nothing, with each pack damaged in one way: a byte of its middle changed; cut to half its length; and replaced by a text that is no pack.
///
/// Expected behavior:
/// - a run keeps two files and writes them;
/// - once damaged in each way, the next run reads neither file, by its stamp or by its content id;
/// - that run keeps one file again and writes it, and the run after it reads that file.
#[test]
fn the_caches_on_disk_read_a_damaged_pack_as_nothing_kept() {
    let damages: [(&str, Damage); 3] = [
        ("changed", |mut bytes| {
            let middle = bytes.len() / 2;
            bytes
                .get_mut(middle)
                .into_iter()
                .for_each(|byte| *byte ^= 1);
            bytes
        }),
        ("cut", |mut bytes| {
            bytes.truncate(bytes.len() / 2);
            bytes
        }),
        ("foreign", |_| b"no pack at all\n".to_vec()),
    ];
    for (name, damaged) in damages {
        let (root, caches) = caches(&format!("damaged-{name}"));
        assert_reads_damage_as_nothing(&caches, || {
            for pack in packs(&root) {
                let bytes = fs::read(&pack).unwrap_or_else(|error| panic!("{pack:?}: {error}"));
                fs::write(&pack, damaged(bytes))
                    .unwrap_or_else(|error| panic!("{pack:?}: {error}"));
            }
        });
    }
}

/// Damages a pack's bytes in one way.
type Damage = fn(Vec<u8>) -> Vec<u8>;

/// Holds the folders under a root at a mode that refuses writing, and
/// gives them their owner's back when dropped, so that they can be removed
/// whatever the test came to.
struct Closed(Vec<PathBuf>);

impl Drop for Closed {
    fn drop(&mut self) {
        for folder in &self.0 {
            let _ = fs::set_permissions(folder, fs::Permissions::from_mode(0o755));
        }
    }
}

/// Returns every folder under `root`, `root` among them.
fn folders(root: &Path) -> Vec<PathBuf> {
    let mut found = vec![root.to_path_buf()];
    let below = fs::read_dir(root).into_iter().flatten().flatten();
    for entry in below.filter(|entry| entry.path().is_dir()) {
        found.extend(folders(&entry.path()));
    }
    found
}

/// The caches on disk refuse nothing when their folder may not be written, and the next run reads what was kept before.
///
/// Scenario: caches in a fresh folder are held to the suite's refusing nothing when closed, every folder of the cache's set to a mode that refuses writing.
///
/// Expected behavior:
/// - a run keeps a file and writes it;
/// - once closed, a run that keeps another file is told that it was not written, and why;
/// - the next run reads the file that the earlier run kept, and not the other.
#[test]
fn the_caches_on_disk_refuse_nothing_when_their_folder_may_not_be_written() {
    let (root, caches) = caches("closed");
    let mut closed = Closed(Vec::new());
    assert_refuses_nothing_when_not_written(&caches, || {
        closed.0 = folders(&root);
        for folder in &closed.0 {
            fs::set_permissions(folder, fs::Permissions::from_mode(0o555))
                .unwrap_or_else(|error| panic!("{folder:?} is closed: {error}"));
        }
    });
}

/// Caches that know no folder give no cache.
///
/// Scenario: caches with no folder are asked the cache of a place.
///
/// Expected behavior:
/// - they give none, so that nothing is held or written for a cache.
#[test]
fn caches_that_know_no_folder_give_no_cache() {
    let caches = DiskCaches::new(None, at(BEGUN));
    let place = Place {
        repository: PathBuf::from("/repository"),
        tree: PathBuf::from("/repository"),
    };

    assert!(caches.at(&place, EXTRACTOR).is_none(), "they give none");
}

/// The caches on disk keep a file's facts again by its stamp where they trust it, and by no other.
///
/// Scenario: caches in a fresh folder, given for runs that began at the times the suite states, are held to the suite's keeping again by a stamp what they trust.
///
/// Expected behavior:
/// - the first run writes the three files, and the later run what it kept;
/// - the run after it gives the facts kept again by a trusted stamp, and none of a file whose stamp the later run did not trust, nor of one kept again by a stamp that was not kept for it.
#[test]
fn the_caches_on_disk_keep_again_by_a_stamp_what_they_trust() {
    let root = fresh("stamped");
    assert_keeps_again_by_stamp_what_it_trusts(|begun| DiskCaches::new(Some(root.clone()), begun));
}

/// The caches on disk trust a stamp only once it is settled.
///
/// Scenario: caches in a fresh folder, each given for a run that began at the time the suite states, are held to the suite's trusting a stamp only once settled.
///
/// Expected behavior:
/// - a later run trusts the stamp of a file changed SETTLED before the run that kept it began, and not one whose bytes or record were changed within SETTLED of it, which it gives by content id alone;
/// - a run that began as the settled file was changed trusts its stamp, and one that began a nanosecond before trusts no stamp of the future;
/// - a run that keeps the stamps that it did not trust, as it read them, writes them, and the run after it trusts every stamp.
#[test]
fn the_caches_on_disk_trust_a_stamp_only_once_settled() {
    let root = fresh("settled");
    assert_trusts_a_stamp_only_once_settled(|begun| DiskCaches::new(Some(root.clone()), begun));
}
