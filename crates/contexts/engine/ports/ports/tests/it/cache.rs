// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a cache, held to the suite of the cache, and
//! what it keeps of a repository's fixed revisions.

use facts::ContentId;
use ordy_ports::{
    Cache, Caches, Extent, GraphKey, Kept, MemoryCaches, Place, Stamp, Stored, TreePath,
};
use ports_suite::cache::{
    EXTRACTOR, assert_keeps_a_graph_for_the_next_run, assert_keeps_a_recording_for_the_next_run,
    assert_keeps_again_by_stamp_what_it_trusts, assert_keeps_each_place_apart,
    assert_keeps_folders_for_the_next_run, assert_keeps_for_the_next_run,
    assert_keeps_from_threads, assert_starts_a_tree_from_a_part_only_where_no_whole_is_kept,
    assert_trusts_a_stamp_only_once_settled,
};

/// The caches in memory keep what one run kept for the next run of the place, and nothing else.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping for the next run.
///
/// Expected behavior:
/// - a place that no run wrote gives nothing, and what a run keeps is not read back by that run;
/// - a run that kept something writes it, and the next run reads each file kept with its stamp by that stamp and by its content id;
/// - a file kept with no stamp is read by its content id alone, and a stamp that differs, or kept for another path, gives nothing;
/// - a run that keeps what it read, as it read it, writes nothing;
/// - a run that keeps less writes, and the next run reads only what it kept.
#[test]
fn the_caches_in_memory_keep_what_one_run_kept_for_the_next() {
    assert_keeps_for_the_next_run(&MemoryCaches::new());
}

/// The caches in memory keep each place, repository and extractor apart.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping of each place apart.
///
/// Expected behavior:
/// - a tree of another repository, and the same place for another extractor, read nothing of what was kept;
/// - another tree of the same repository, that no run wrote, reads the facts by their content ids, and no stamp;
/// - a third tree reads what the newest tree of the repository kept, and not what the first kept alone;
/// - the first tree still reads what it kept.
#[test]
fn the_caches_in_memory_keep_each_place_apart() {
    assert_keeps_each_place_apart(&MemoryCaches::new());
}

/// The caches in memory start a tree that no run wrote from a part only where no tree of its repository was written whole.
///
/// Scenario: caches in memory that hold nothing are held to the suite's starting a tree from a part only where no whole is kept: a first tree of a repository written as a part, and a tree that no run wrote opened; a second written whole, a third that keeps a file of its own written as a part, and a fourth, that no run wrote, opened.
///
/// Expected behavior:
/// - the tree opened after the first reads its facts;
/// - the fourth reads the second tree's facts by their content ids, and none that the third kept;
/// - the third still reads what it kept.
#[test]
fn the_caches_in_memory_start_a_tree_from_a_part_only_where_no_whole_is_kept() {
    assert_starts_a_tree_from_a_part_only_where_no_whole_is_kept(&MemoryCaches::new());
}

/// The caches in memory keep what several threads keep at once.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping from four threads at once.
///
/// Expected behavior:
/// - the run that kept from several threads writes;
/// - the next run reads every file that each thread kept.
#[test]
fn the_caches_in_memory_keep_what_several_threads_keep_at_once() {
    assert_keeps_from_threads(&MemoryCaches::new());
}

/// The caches in memory trust a stamp only once it is settled.
///
/// Scenario: caches in memory that hold nothing, given for runs that began at the times the suite states, are held to the suite's trusting a stamp only once settled.
///
/// Expected behavior:
/// - a later run trusts the stamp of a file changed SETTLED before the run that kept it began, and not one whose bytes or record were changed within SETTLED of it, which it gives by content id alone;
/// - a run that began as the settled file was changed trusts its stamp, and one that began a nanosecond before trusts no stamp of the future;
/// - a run that keeps the stamps that it did not trust, as it read them, writes them, and the run after it trusts every stamp.
#[test]
fn the_caches_in_memory_trust_a_stamp_only_once_settled() {
    let caches = MemoryCaches::new();
    assert_trusts_a_stamp_only_once_settled(|begun| caches.begun_at(begun));
}

/// The caches in memory keep a file's facts again by its stamp where they trust it, and by no other.
///
/// Scenario: caches in memory that hold nothing, given for runs that began at the times the suite states, are held to the suite's keeping again by a stamp what they trust.
///
/// Expected behavior:
/// - the first run writes the three files, and the later run what it kept;
/// - the run after it gives the facts kept again by a trusted stamp, and none of a file whose stamp the later run did not trust, nor of one kept again by a stamp that was not kept for it.
#[test]
fn the_caches_in_memory_keep_again_by_a_stamp_what_they_trust() {
    let caches = MemoryCaches::new();
    assert_keeps_again_by_stamp_what_it_trusts(|begun| caches.begun_at(begun));
}

/// The caches in memory keep a tree's graph for the next run of its place, under its key alone.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping of a graph for the next run.
///
/// Expected behavior:
/// - a place that no run kept a graph for gives none, and a graph kept is written and given back as kept;
/// - another context, another extractor, another tree and another repository are given none;
/// - a graph kept again, under the same key or another, takes the place of the first.
#[test]
fn the_caches_in_memory_keep_a_graph_for_the_next_run() {
    assert_keeps_a_graph_for_the_next_run(&MemoryCaches::new());
}

/// The caches in memory keep the memory of a tree's folders for the next run of its place and extractor alone.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping of the memory of folders for the next run.
///
/// Expected behavior:
/// - a place that no run kept a memory for gives none, and a memory kept is written and given back as kept;
/// - another extractor, another tree of the repository and another repository are each given none;
/// - a memory kept again takes the place of the first.
#[test]
fn the_caches_in_memory_keep_the_memory_of_folders_for_the_next_run() {
    assert_keeps_folders_for_the_next_run(&MemoryCaches::new());
}

/// The caches in memory keep the recording of a run for the next run of its place and extractor alone.
///
/// Scenario: caches in memory are held to the suite's keeping of a recording for the next run.
///
/// Expected behavior:
/// - a place that no run kept a recording for gives none, and a recording kept is written and given back as kept;
/// - another extractor, another tree of the repository and another repository are each given none;
/// - a recording kept again takes the place of the first.
#[test]
fn the_caches_in_memory_keep_a_recording_for_the_next_run() {
    assert_keeps_a_recording_for_the_next_run(&MemoryCaches::new());
}

/// Returns the id of the files of the `number`th revision, 40 hexadecimal digits.
fn files_of(number: u64) -> String {
    format!("{number:040x}")
}

/// The caches in memory keep the graphs of the eight fixed revisions read most recently, each under the id of its files and its key.
///
/// Scenario: caches in memory keep the graphs of the files `0` to `7` of one repository; the graph of `0` is read; the graph of `8` is kept; each is then asked for, and the graph of `0` under another context and for another repository.
///
/// Expected behavior:
/// - each graph is written;
/// - the graph of `1`, read longest ago, is given none, and every other of the nine is given back;
/// - another context and another repository are given none.
#[test]
fn the_caches_in_memory_keep_the_eight_fixed_revisions_read_most_recently() {
    let caches = MemoryCaches::new();
    let repository = std::path::Path::new("/a/repository");
    let key = |context: &[u8]| GraphKey {
        extractor: EXTRACTOR,
        context: ContentId::of(context),
        extent: Extent::Whole,
    };
    let mut written = Vec::new();
    for number in 0..8 {
        written.push(caches.keep_revision_graph(repository, &files_of(number), &key(b"c"), b"g"));
    }

    let read = caches.revision_graph(repository, &files_of(0), &key(b"c"));
    written.push(caches.keep_revision_graph(repository, &files_of(8), &key(b"c"), b"g"));

    assert!(
        written.iter().all(|stored| *stored == Stored::Written),
        "{written:?}"
    );
    assert_eq!(read.as_deref(), Some(&b"g"[..]));
    let given: Vec<u64> = (0..9)
        .filter(|number| {
            caches
                .revision_graph(repository, &files_of(*number), &key(b"c"))
                .is_some()
        })
        .collect();
    assert_eq!(given, [0, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(
        caches.revision_graph(repository, &files_of(0), &key(b"other")),
        None
    );
    let other = std::path::Path::new("/another");
    assert_eq!(caches.revision_graph(other, &files_of(0), &key(b"c")), None);
}

/// The fixed revisions of a repository share one cache of facts, which reads the facts of the repository's newest tree beside its own.
///
/// Scenario: caches in memory keep, for a tree of a repository, the facts of `a.py`; a run of a fixed revision finds them by content id, and keeps `a.py` as read and `b.py` as made, each with a stamp; a second run of a fixed revision asks for each by its stamp.
///
/// Expected behavior:
/// - the first run of a fixed revision finds the facts of `a.py`, and writes;
/// - the second gives the facts of `a.py` and of `b.py` by their stamps.
#[test]
fn the_fixed_revisions_share_one_cache_that_reads_the_newest_tree_beside_it() {
    let caches = MemoryCaches::new();
    let repository = std::path::PathBuf::from("/a/repository");
    let place = Place {
        repository: repository.clone(),
        tree: repository.join("tree"),
    };
    let (a, b) = (
        TreePath::new("a.py").unwrap(),
        TreePath::new("b.py").unwrap(),
    );
    let (of_a, of_b) = (ContentId::of(b"a"), ContentId::of(b"b"));
    let (held_a, held_b) = (
        Stamp::held(&[1; 20]).unwrap(),
        Stamp::held(&[2; 20]).unwrap(),
    );
    let tree = caches.at(&place, EXTRACTOR).unwrap();
    tree.keep(&a, None, of_a, Kept::Made(b"facts of a".to_vec()));
    let _ = tree.write();

    let fixed = caches.of_revisions(&repository, EXTRACTOR).unwrap();
    let found = fixed.by_content(&of_a).map(<[u8]>::to_vec);
    fixed.keep(&a, Some(held_a), of_a, Kept::AsRead);
    fixed.keep(&b, Some(held_b), of_b, Kept::Made(b"facts of b".to_vec()));
    let written = fixed.write();
    let next = caches.of_revisions(&repository, EXTRACTOR).unwrap();

    assert_eq!(
        (found.as_deref(), written),
        (Some(&b"facts of a"[..]), Stored::Written)
    );
    assert_eq!(next.by_stamp(&a, &held_a), Some(&b"facts of a"[..]));
    assert_eq!(next.by_stamp(&b, &held_b), Some(&b"facts of b"[..]));
}
