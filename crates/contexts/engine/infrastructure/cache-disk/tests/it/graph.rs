// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's graph on disk: held to the suite of a graph, with the damage and the closing that only a disk has; read as none where what stands in its place is no file or the folder is not the user's own; and kept, refreshed and pruned beside its pack.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use facts::ContentId;
use ordy_cache_disk::DiskCaches;
use ports::{Cache, Caches, Extent, GraphKey, Kept, Place, Stored, TreePath};
use ports_suite::cache::{
    EXTRACTOR, assert_keeps_a_graph_for_the_next_run, assert_reads_a_damaged_graph_as_nothing,
    assert_refuses_nothing_when_a_graph_is_not_written,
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

/// Returns the key of the graphs that these tests keep.
fn key() -> GraphKey {
    GraphKey {
        extractor: EXTRACTOR,
        context: ContentId::of(b"a context"),
        extent: Extent::Whole,
    }
}

/// Returns the files under `root` whose name ends in `ending`.
fn ending(root: &Path, ending: &str) -> Vec<PathBuf> {
    files(root)
        .into_iter()
        .filter(|place| place.extension().is_some_and(|found| found == ending))
        .collect()
}

/// Writes, by a run that began at `begun`, one file's facts for the tree at `place`, and its graph.
fn kept(root: &Path, place: &Place, begun: SystemTime) {
    let caches = caches(root, begun);
    if let (Some(cache), Ok(path)) = (caches.at(place, EXTRACTOR), TreePath::new("a.py")) {
        let content = ContentId::of(place.tree.as_os_str().as_encoded_bytes());
        cache.keep(&path, None, content, Kept::Made(b"facts".to_vec()));
        assert_eq!(cache.write(), Stored::Written, "the facts are written");
    }
    assert_eq!(
        caches.keep_graph(place, &key(), b"a graph"),
        Stored::Written,
        "the graph is written"
    );
}

/// Sets the time of every file under `root` to `when`.
fn aged(root: &Path, when: SystemTime) {
    for place in files(root) {
        let set = fs::File::options()
            .write(true)
            .open(&place)
            .and_then(|file| file.set_modified(when));
        assert!(
            set.is_ok(),
            "the time of {} is set: {set:?}",
            place.display()
        );
    }
}

/// Returns the time of the file at `place`, where it has one.
fn time(place: &Path) -> Option<SystemTime> {
    fs::metadata(place)
        .and_then(|metadata| metadata.modified())
        .ok()
}

/// Damages a graph's file's bytes in one way.
type Damage = fn(Vec<u8>) -> Vec<u8>;

/// The caches on disk keep a tree's graph for the next run of its place, under its key alone.
///
/// Scenario: caches in a fresh folder are held to the suite's keeping of a graph for the next run.
///
/// Expected behavior:
/// - a place that no run kept a graph for gives none, and a graph kept is written and given back as kept;
/// - another context, another extractor, another tree and another repository are given none;
/// - a graph kept again, under the same key or another, takes the place of the first.
#[test]
fn the_caches_on_disk_keep_a_graph_for_the_next_run() {
    let root = fresh("graph-next");
    assert_keeps_a_graph_for_the_next_run(&caches(&root, at(FIRST)));
}

/// The caches on disk read a graph's file as none where its head is damaged, and write over it.
///
/// Scenario: in a fresh folder each time, caches are held to the suite's reading of a damaged graph as nothing, with each graph's file damaged in one way: its major made another, its bytes else as written; a byte of its context changed; cut inside its head; and replaced by a text that is no graph's file. A byte of the graph's own bytes is the run's to find, by the seal that it writes in them.
///
/// Expected behavior:
/// - a run keeps a graph and writes it;
/// - once damaged in each way, the next run is given none;
/// - a graph kept again is given to the run after it.
#[test]
fn the_caches_on_disk_read_a_graph_s_file_whose_head_is_damaged_as_none() {
    let damages: [(&str, Damage); 4] = [
        ("major", |mut bytes| {
            bytes.get_mut(0).into_iter().for_each(|byte| *byte ^= 1);
            bytes
        }),
        ("changed", |mut bytes| {
            bytes.get_mut(10).into_iter().for_each(|byte| *byte ^= 1);
            bytes
        }),
        ("cut", |mut bytes| {
            bytes.truncate(20);
            bytes
        }),
        ("foreign", |_| b"no graph at all\n".to_vec()),
    ];
    for (name, damaged) in damages {
        let root = fresh(&format!("graph-damaged-{name}"));
        assert_reads_a_damaged_graph_as_nothing(&caches(&root, at(FIRST)), || {
            for graph in ending(&root, "graph") {
                let bytes = fs::read(&graph).unwrap_or_else(|error| panic!("{graph:?}: {error}"));
                fs::write(&graph, damaged(bytes))
                    .unwrap_or_else(|error| panic!("{graph:?}: {error}"));
            }
        });
    }
}

/// The caches on disk refuse nothing when a graph cannot be written, and give the one kept before.
///
/// Scenario: caches in a fresh folder are held to the suite's refusing nothing when a graph is not written, every folder of the cache's then set to a mode that refuses writing, and given back their mode at the end.
///
/// Expected behavior:
/// - a run keeps a graph and writes it;
/// - once closed, a run that keeps another graph is told that it was not written, and why;
/// - the next run is given the graph that the earlier run kept.
#[test]
fn the_caches_on_disk_refuse_nothing_when_a_graph_cannot_be_written() {
    let root = fresh("graph-closed");
    let mut closed: Vec<PathBuf> = Vec::new();
    assert_refuses_nothing_when_a_graph_is_not_written(&caches(&root, at(FIRST)), || {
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

/// A pipe in the place of a graph's file, or a folder that the group may write, gives no graph.
///
/// Scenario: in a fresh folder, a tree's graph is kept, and its file is replaced by a pipe that a writer could hold open; then, in another fresh folder, a graph is kept, and the cache's folder is made writable by the group.
///
/// Expected behavior:
/// - the pipe gives no graph;
/// - the folder that the group may write gives no graph, and a graph kept there is not written.
#[test]
fn a_pipe_in_a_graph_s_place_or_a_folder_the_group_may_write_gives_no_graph() {
    let root = fresh("graph-pipe");
    kept(&root, &place("/piped"), at(FIRST));
    for graph in ending(&root, "graph") {
        fs::remove_file(&graph).unwrap_or_else(|error| panic!("{graph:?}: {error}"));
        let made = Command::new("mkfifo").arg(&graph).status();
        assert!(made.is_ok_and(|status| status.success()), "a pipe is made");
    }
    let open = fresh("graph-open");
    kept(&open, &place("/open"), at(FIRST));
    fs::set_permissions(&open, fs::Permissions::from_mode(0o770))
        .unwrap_or_else(|error| panic!("{open:?}: {error}"));

    let piped = caches(&root, at(FIRST)).graph(&place("/piped"), &key());
    let shared = caches(&open, at(FIRST));

    assert_eq!(piped, None);
    assert_eq!(shared.graph(&place("/open"), &key()), None);
    assert!(matches!(
        shared.keep_graph(&place("/open"), &key(), b"another"),
        Stored::NotWritten(_)
    ));
    let _ = fs::set_permissions(&open, fs::Permissions::from_mode(0o700));
}

/// A graph given refreshes its file and its pack where they are older than a day, so that the prune keeps a tree answered from its graph and removes one that no run read.
///
/// Scenario: in a folder that the first run makes, the trees `read` and `unread` each have their facts and their graph kept, and every file is aged to the first run's second; the graph of `read` is asked an hour later, and again two days later; then a run 31 days after the first writes the facts of a third tree, which prunes.
///
/// Expected behavior:
/// - the graph of `read` is given an hour later and two days later;
/// - the graph asked an hour later leaves each file's time;
/// - the graph asked two days later sets the time of one graph's file and one pack to that run's;
/// - there were two graphs and two packs before;
/// - after the prune, the graph of `read` stands, and is given, and that of `unread` is gone: one graph; the packs are those of `read` and of the third tree, two.
#[test]
fn a_graph_given_refreshes_its_files_and_the_prune_keeps_a_tree_answered_from_its_graph() {
    let root = fresh("graph-refresh").join("cache");
    let (read, unread) = (place("/read"), place("/unread"));
    kept(&root, &read, at(FIRST));
    kept(&root, &unread, at(FIRST));
    aged(&root, at(FIRST));
    let before = (ending(&root, "graph"), ending(&root, "pack"));
    let asked = |seconds| caches(&root, at(seconds)).graph(&read, &key());
    let mine = |files: &[PathBuf]| -> Vec<Option<SystemTime>> {
        files.iter().map(|file| time(file)).collect()
    };

    let hour = asked(FIRST + 3600);
    let after_hour = (mine(&before.0), mine(&before.1));
    let days = asked(FIRST + 2 * DAY);
    let after_days = (mine(&before.0), mine(&before.1));
    if let (Some(cache), Ok(path)) = (
        caches(&root, at(FIRST + 31 * DAY)).at(&place("/third"), EXTRACTOR),
        TreePath::new("a.py"),
    ) {
        cache.keep(
            &path,
            None,
            ContentId::of(b"third"),
            Kept::Made(b"facts".to_vec()),
        );
        assert_eq!(cache.write(), Stored::Written, "the third tree is written");
    }

    assert_eq!(
        (hour.as_deref(), days.as_deref()),
        (Some(&b"a graph"[..]), Some(&b"a graph"[..]))
    );
    assert_eq!(
        after_hour,
        (vec![Some(at(FIRST)); 2], vec![Some(at(FIRST)); 2])
    );
    let refreshed = |times: &[Option<SystemTime>]| {
        times
            .iter()
            .filter(|time| **time == Some(at(FIRST + 2 * DAY)))
            .count()
    };
    assert_eq!((refreshed(&after_days.0), refreshed(&after_days.1)), (1, 1));
    assert_eq!((before.0.len(), before.1.len()), (2, 2));
    let graphs = ending(&root, "graph");
    assert_eq!(graphs.len(), 1);
    assert_eq!(
        caches(&root, at(FIRST + 31 * DAY))
            .graph(&read, &key())
            .as_deref(),
        Some(&b"a graph"[..])
    );
    assert_eq!(ending(&root, "pack").len(), 2);
}

/// A graph of a part of a tree's codebase is kept in a file of its own beside the whole one's, and the prune removes it as it removes a whole one's.
///
/// Scenario: in a folder that the first run makes, the tree `both` has its facts, its graph and a graph of a part kept, and every file is aged to the first run's second; then a run 31 days after the first writes the facts of a second tree, which prunes.
///
/// Expected behavior:
/// - before the prune, each graph is given under its own key, from two files, one of them ending in `.part.graph`;
/// - after it, neither file stands.
#[test]
fn a_graph_of_a_part_is_kept_beside_the_whole_one_s_and_pruned_as_it_is() {
    let root = fresh("graph-part").join("cache");
    let both = place("/both");
    let part = GraphKey {
        extent: Extent::Part,
        ..key()
    };
    kept(&root, &both, at(FIRST));
    let written = caches(&root, at(FIRST)).keep_graph(&both, &part, b"a part's graph");
    aged(&root, at(FIRST));
    let given = {
        let caches = caches(&root, at(FIRST + 3600));
        (caches.graph(&both, &key()), caches.graph(&both, &part))
    };
    let before = ending(&root, "graph");
    if let (Some(cache), Ok(path)) = (
        caches(&root, at(FIRST + 31 * DAY)).at(&place("/second"), EXTRACTOR),
        TreePath::new("a.py"),
    ) {
        cache.keep(
            &path,
            None,
            ContentId::of(b"second"),
            Kept::Made(b"facts".to_vec()),
        );
        assert_eq!(cache.write(), Stored::Written, "the second tree is written");
    }

    assert_eq!(written, Stored::Written);
    assert_eq!(
        (given.0.as_deref(), given.1.as_deref()),
        (Some(&b"a graph"[..]), Some(&b"a part's graph"[..]))
    );
    let parts = before
        .iter()
        .filter(|file| file.to_string_lossy().ends_with(".part.graph"))
        .count();
    assert_eq!((before.len(), parts), (2, 1));
    assert_eq!(ending(&root, "graph"), Vec::<PathBuf>::new());
}

/// A graph given prunes the cache's folder as a write does, once a day at most, so that a run that only takes its graph still removes what no run kept for a month.
///
/// Scenario: in a folder that the first run makes, the trees `read` and `unread` each have their facts and their graph kept, and every file is aged to the first run's second. 31 days later the graph of `read` is asked, and no facts are written. Then the tree `late` has its facts and its graph kept, its files aged to the first run's second, and the folder's time of its last prune set to that run's; the graph of `read` is asked an hour after that run, and again three days after the first ask.
///
/// Expected behavior:
/// - each ask gives the graph of `read`;
/// - after the first ask, the graph and the pack of `unread` are gone, and those of `read` stand: one of each;
/// - after the ask an hour later, within a day of the prune, those of `late` still stand: two of each;
/// - after the ask three days later, those of `late` are gone: one of each, `read`'s.
#[test]
fn a_graph_given_prunes_as_a_write_does_once_a_day_at_most() {
    let root = fresh("graph-prunes").join("cache");
    let (read, unread, late) = (place("/read"), place("/unread"), place("/late"));
    kept(&root, &read, at(FIRST));
    kept(&root, &unread, at(FIRST));
    aged(&root, at(FIRST));
    let asked = |seconds| caches(&root, at(seconds)).graph(&read, &key());
    let counted = || (ending(&root, "graph").len(), ending(&root, "pack").len());
    let pruned_at = FIRST + 31 * DAY;

    let first = asked(pruned_at);
    let after_first = counted();
    kept(&root, &late, at(pruned_at + 60));
    let mut late_files: Vec<PathBuf> = ending(&root, "graph");
    late_files.extend(ending(&root, "pack"));
    for file in late_files {
        let set = fs::File::options()
            .write(true)
            .open(&file)
            .and_then(|opened| {
                let is_late = time(&file).is_some_and(|when| when >= at(pruned_at + 60));
                if is_late {
                    opened.set_modified(at(FIRST))
                } else {
                    Ok(())
                }
            });
        assert!(
            set.is_ok(),
            "the time of {} is set: {set:?}",
            file.display()
        );
    }
    let last = fs::File::options()
        .write(true)
        .open(root.join("last-pruned"))
        .and_then(|opened| opened.set_modified(at(pruned_at)));
    assert!(last.is_ok(), "the time of the last prune is set: {last:?}");
    let hour = asked(pruned_at + 3600);
    let after_hour = counted();
    let days = asked(pruned_at + 3 * DAY);

    let graph = Some(&b"a graph"[..]);
    assert_eq!(
        (first.as_deref(), hour.as_deref(), days.as_deref()),
        (graph, graph, graph)
    );
    assert_eq!(after_first, (1, 1));
    assert_eq!(after_hour, (2, 2));
    assert_eq!(counted(), (1, 1));
}
