// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the prune removes, what a run that reads and writes nothing
//! refreshes, and what a tree that no run wrote starts from once the
//! newest is gone.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ordy_cache_disk::{DiskCache, DiskCaches};
use ports::{Cache, Caches, Extent, GraphKey, Kept, Place, Stored, TreePath};
use ports_suite::cache::EXTRACTOR;

use crate::{at, files, fresh};

/// A day, in seconds.
const DAY: u64 = 24 * 60 * 60;

/// The second at which the first run begins, in 2004.
const FIRST: u64 = 1_100_000_000;

/// Returns the place of the tree `tree` of the repository `repository`.
fn place(repository: &str, tree: &str) -> Place {
    Place {
        repository: PathBuf::from(repository),
        tree: PathBuf::from(tree),
    }
}

/// Writes, by a run that began at `begun`, one file's facts for the tree at
/// `place`: not written where the caches give no cache.
fn written(root: &Path, place: &Place, begun: SystemTime) -> Stored {
    wrote(root, place, begun, made(), Cache::write)
}

/// Keeps `kept`, by a run that began at `begun`, as the facts of the one
/// file of the tree at `place`, and writes as `write` does: not written
/// where the caches give no cache.
fn wrote(
    root: &Path,
    place: &Place,
    begun: SystemTime,
    kept: Kept,
    write: fn(DiskCache) -> Stored,
) -> Stored {
    let caches = DiskCaches::new(Some(root.to_path_buf()), begun);
    let Some(cache) = caches.at(place, EXTRACTOR) else {
        return Stored::NotWritten("no cache is given".to_owned());
    };
    if let Ok(path) = TreePath::new("a.py") {
        cache.keep(&path, None, content(place), kept);
    }
    write(cache)
}

/// Returns the facts that a run makes of a tree's one file.
fn made() -> Kept {
    Kept::Made(b"facts".to_vec())
}

/// Returns the content id of the one file of the tree at `place`, which no
/// other tree's has.
fn content(place: &Place) -> facts::ContentId {
    facts::ContentId::of(place.tree.as_os_str().as_encoded_bytes())
}

/// Returns whether the tree at `place`, opened by a run that began at
/// `begun`, reads the facts kept of the tree at `from`.
fn starts_from(root: &Path, place: &Place, begun: SystemTime, from: &Place) -> bool {
    DiskCaches::new(Some(root.to_path_buf()), begun)
        .at(place, EXTRACTOR)
        .is_some_and(|cache| cache.by_content(&content(from)).is_some())
}

/// Returns the packs under `root`.
fn packs(root: &Path) -> Vec<PathBuf> {
    files(root)
        .into_iter()
        .filter(|place| place.extension().is_some_and(|ending| ending == "pack"))
        .collect()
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

/// Returns the names of the files under `root`, from `root`.
fn names(root: &Path) -> Vec<String> {
    files(root)
        .iter()
        .filter_map(|place| place.strip_prefix(root).ok())
        .map(|place| place.to_string_lossy().into_owned())
        .collect()
}

/// The prune removes, once a day at most, the packs that no run wrote for 7 days, and the folders it leaves empty.
///
/// Scenario: in a folder that the first run makes, two repositories' trees are written and every file is aged to the first run's second; a run 8 days later writes a third repository's tree; a run of the next hour ages nothing more and writes once more; and a run 16 days after the first writes the third again.
///
/// Expected behavior:
/// - after the run 8 days later, the cache holds the tag, the time of the last prune and the third repository's pack and newest, and nothing of the first two;
/// - the run of the next hour prunes nothing: the pack that it found aged to the first run's second stays;
/// - the run 16 days after the first, the next day's, prunes that pack.
#[test]
fn the_prune_removes_once_a_day_what_no_run_wrote_for_seven_days() {
    let root = fresh("prune").join("cache");
    let (one, two, three) = (
        place("/one", "/one"),
        place("/two", "/two"),
        place("/three", "/three"),
    );
    assert_eq!(
        written(&root, &one, at(FIRST)),
        Stored::Written,
        "the first is written"
    );
    assert_eq!(
        written(&root, &two, at(FIRST)),
        Stored::Written,
        "the second is written"
    );
    aged(&root, at(FIRST));

    assert_eq!(
        written(&root, &three, at(FIRST + 8 * DAY)),
        Stored::Written,
        "the third is written"
    );
    let after = names(&root);
    let kept: Vec<&str> = after
        .iter()
        .map(|name| name.rsplit('/').next().unwrap_or_default())
        .collect();
    assert_eq!(kept.len(), 4, "four files are left: {after:?}");
    assert!(
        kept.contains(&"CACHEDIR.TAG") && kept.contains(&"last-pruned") && kept.contains(&"newest"),
        "the tag, the time of the last prune and the newest stay: {after:?}"
    );
    assert_eq!(
        after
            .iter()
            .filter(|name| Path::new(name)
                .extension()
                .is_some_and(|ending| ending == "pack"))
            .count(),
        1,
        "one pack stays: {after:?}"
    );

    aged(&root, at(FIRST));
    fs::File::options()
        .write(true)
        .open(root.join("last-pruned"))
        .and_then(|file| file.set_modified(at(FIRST + 16 * DAY)))
        .expect("the time of the last prune is set");
    let pack = names(&root)
        .into_iter()
        .find(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|ending| ending == "pack")
        })
        .expect("a pack");
    assert_eq!(
        written(&root, &two, at(FIRST + 16 * DAY + 3600)),
        Stored::Written,
        "a run of the next hour writes"
    );
    assert!(
        root.join(&pack).exists(),
        "the run of the next hour prunes nothing"
    );

    assert_eq!(
        written(&root, &one, at(FIRST + 17 * DAY + 7200)),
        Stored::Written,
        "the next day's run writes"
    );
    assert!(
        !root.join(&pack).exists(),
        "the next day's run prunes the old pack"
    );
}

/// What no run wrote or refreshed is kept 7 days: the prune removes a pack written 8 days before it, and keeps one written 6 days before it.
///
/// Scenario: in a folder that the first run makes, the tree `old` is written and every file aged to the first run's second; a run 2 days later writes the tree `recent`, whose files are aged to that run's second; a run 8 days after the first writes the tree `third`, which prunes.
///
/// Expected behavior:
/// - the pack of `old`, 8 days old, is gone;
/// - the packs of `recent`, 6 days old, and of `third` stand.
#[test]
fn the_prune_keeps_for_seven_days_what_no_run_used() {
    let root = fresh("prune-week").join("cache");
    let [old, recent, third] = ["/old", "/recent", "/third"].map(|tree| place(tree, tree));
    assert_eq!(written(&root, &old, at(FIRST)), Stored::Written);
    aged(&root, at(FIRST));
    let olds = packs(&root);
    assert_eq!(
        written(&root, &recent, at(FIRST + 2 * DAY)),
        Stored::Written
    );
    let recents: Vec<PathBuf> = packs(&root)
        .into_iter()
        .filter(|pack| !olds.contains(pack))
        .collect();
    let folder = recents.first().and_then(|pack| pack.parent());
    aged(folder.expect("the folder of `recent`"), at(FIRST + 2 * DAY));

    assert_eq!(written(&root, &third, at(FIRST + 8 * DAY)), Stored::Written);

    let left = packs(&root);
    assert_eq!(olds.len(), 1, "one pack of `old`: {olds:?}");
    assert!(
        !left.contains(&olds[0]),
        "the pack of `old` is gone: {left:?}"
    );
    assert!(
        left.contains(&recents[0]),
        "the pack of `recent` stands: {left:?}"
    );
    assert_eq!(left.len(), 2, "two packs stand: {left:?}");
}

/// A run that reads a pack and writes nothing refreshes the pack's time where it is older than a day, and no sooner.
///
/// Scenario: in a fresh folder, a tree's pack is written and aged to the first run's second; a run an hour later keeps what it read; then a run two days later keeps what it read.
///
/// Expected behavior:
/// - each run that keeps what it read writes nothing;
/// - the run an hour later leaves the pack's time as it was;
/// - the run two days later sets the pack's time to when it began.
#[test]
fn a_run_that_writes_nothing_refreshes_a_pack_older_than_a_day() {
    let root = fresh("refresh");
    let here = place("/refreshed", "/refreshed");
    assert_eq!(
        written(&root, &here, at(FIRST)),
        Stored::Written,
        "the tree is written"
    );
    aged(&root, at(FIRST));
    let pack = files(&root)
        .into_iter()
        .find(|place| place.extension().is_some_and(|ending| ending == "pack"))
        .expect("a pack");
    let time = |place: &Path| {
        fs::metadata(place)
            .and_then(|metadata| metadata.modified())
            .expect("a time")
    };
    let reread = |begun| {
        let caches = DiskCaches::new(Some(root.clone()), begun);
        let cache = caches.at(&here, EXTRACTOR).expect("a cache");
        let path = TreePath::new("a.py").expect("a path");
        cache.keep(
            &path,
            None,
            facts::ContentId::of(b"/refreshed"),
            Kept::AsRead,
        );
        cache.write()
    };

    assert_eq!(
        reread(at(FIRST + 3600)),
        Stored::Unchanged,
        "the run an hour later writes nothing"
    );
    assert_eq!(
        time(&pack),
        at(FIRST),
        "the run an hour later leaves the pack's time"
    );
    assert_eq!(
        reread(at(FIRST + 2 * DAY)),
        Stored::Unchanged,
        "the run two days later writes nothing"
    );
    assert_eq!(
        time(&pack),
        at(FIRST + 2 * DAY),
        "the run two days later sets the pack's time"
    );
}

/// A part written after the prune removed its repository's newest names its tree newest, so a tree that no run wrote starts from it.
///
/// Scenario: in a folder that the first run makes, a repository's first tree is written whole and every file aged to the first run's second; a run 8 days later writes a second tree as a part; a third tree, that no run wrote, is opened then.
///
/// Expected behavior:
/// - the part is written, and the prune removes the first tree's pack;
/// - the third tree reads the second's facts by their content id.
#[test]
fn a_part_written_after_the_prune_removed_the_newest_names_its_tree_newest() {
    let root = fresh("pruned-newest").join("cache");
    let [first, second, third] = ["/first", "/second", "/third"].map(|tree| place("/one", tree));
    assert_eq!(written(&root, &first, at(FIRST)), Stored::Written);
    aged(&root, at(FIRST));

    let later = at(FIRST + 8 * DAY);
    assert_eq!(
        wrote(&root, &second, later, made(), Cache::write_part),
        Stored::Written
    );

    assert_eq!(packs(&root).len(), 1);
    assert!(starts_from(&root, &third, later, &second));
}

/// A run that takes its graph after the prune removed its repository's newest names its tree newest, so a tree that no run wrote starts from what is kept of it.
///
/// Scenario: in a folder that the first run makes, a repository's first tree and its second are each written as a part, the second with its graph, and every file is aged to the first run's second; a run 40 days later asks the second's graph and writes nothing; a third tree, that no run wrote, is opened then.
///
/// Expected behavior:
/// - the graph is given, and the prune removes the first tree's pack, the newest's;
/// - the third tree reads the second's facts by their content id.
#[test]
fn a_run_that_takes_its_graph_after_the_prune_removed_the_newest_names_its_tree_newest() {
    let root = fresh("pruned-newest-graph").join("cache");
    let [first, second, third] = ["/first", "/second", "/third"].map(|tree| place("/one", tree));
    let key = GraphKey {
        extractor: EXTRACTOR,
        context: facts::ContentId::of(b"a context"),
        extent: Extent::Part,
    };
    for tree in [&first, &second] {
        assert_eq!(
            wrote(&root, tree, at(FIRST), made(), Cache::write_part),
            Stored::Written
        );
    }
    let caches = |begun| DiskCaches::new(Some(root.clone()), begun);
    assert_eq!(
        caches(at(FIRST)).keep_graph(&second, &key, b"a graph"),
        Stored::Written
    );
    aged(&root, at(FIRST));

    let later = at(FIRST + 40 * DAY);
    let graph = caches(later).graph(&second, &key);

    assert_eq!(graph.as_deref(), Some(b"a graph".as_slice()));
    assert_eq!(packs(&root).len(), 1);
    assert!(starts_from(&root, &third, later, &second));
}

/// A run that read every file of its tree and writes nothing names its tree newest after the prune removed its repository's newest.
///
/// Scenario: in a folder that the first run makes, a repository's first tree and then its second are written whole, and every file is aged to the first run's second; a run 8 days later keeps what it read of the first, and writes; a third tree, that no run wrote, is opened then.
///
/// Expected behavior:
/// - the run writes nothing, and the prune removes the second tree's pack, the newest's;
/// - the third tree reads the first's facts by their content id.
#[test]
fn an_unchanged_write_after_the_prune_removed_the_newest_names_its_tree_newest() {
    let root = fresh("pruned-newest-unchanged").join("cache");
    let [first, second, third] = ["/first", "/second", "/third"].map(|tree| place("/one", tree));
    for tree in [&first, &second] {
        assert_eq!(written(&root, tree, at(FIRST)), Stored::Written);
    }
    aged(&root, at(FIRST));

    let later = at(FIRST + 8 * DAY);
    assert_eq!(
        wrote(&root, &first, later, Kept::AsRead, Cache::write),
        Stored::Unchanged
    );

    assert_eq!(packs(&root).len(), 1);
    assert!(starts_from(&root, &third, later, &first));
}

/// A part names its tree newest where its repository's newest names a tree whose pack is gone from the folder.
///
/// Scenario: in a fresh folder, a repository's first tree is written whole and its pack removed, the name of the newest left; a run an hour later writes a second tree as a part; a third tree, that no run wrote, is opened then.
///
/// Expected behavior:
/// - the part is written;
/// - the third tree reads the second's facts by their content id.
#[test]
fn a_part_names_its_tree_newest_where_the_newest_names_a_pack_that_is_gone() {
    let root = fresh("gone-newest");
    let [first, second, third] = ["/first", "/second", "/third"].map(|tree| place("/one", tree));
    assert_eq!(written(&root, &first, at(FIRST)), Stored::Written);
    for pack in packs(&root) {
        fs::remove_file(pack).expect("the pack is removed");
    }
    assert!(names(&root).iter().any(|name| name.ends_with("newest")));

    let later = at(FIRST + 3600);
    assert_eq!(
        wrote(&root, &second, later, made(), Cache::write_part),
        Stored::Written
    );

    assert!(starts_from(&root, &third, later, &second));
}
