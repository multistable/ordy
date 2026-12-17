// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the caches on disk keep of a repository's fixed revisions: the
//! graph of each under the id of its files, the eight read most recently,
//! and the one pack of their files beside the newest pack of the
//! repository's trees; and what the prune removes of them.

use std::path::{Path, PathBuf};

use facts::ContentId;
use ordy_cache_disk::DiskCaches;
use ports::{
    Cache, Caches, Extent, GraphKey, Kept, Place, REVISIONS_KEPT, Stamp, Stored, TreePath,
};
use ports_suite::cache::EXTRACTOR;

use crate::{at, files, fresh};

/// The second at which the first run begins, in 2004.
const FIRST: u64 = 1_100_000_000;

/// A day, in seconds.
const DAY: u64 = 24 * 60 * 60;

/// The repository whose fixed revisions these tests keep.
const REPOSITORY: &str = "/a/repository";

/// Returns the caches in `root` for a run that began `seconds` after the first.
fn caches(root: &Path, seconds: u64) -> DiskCaches {
    DiskCaches::new(Some(root.to_path_buf()), at(FIRST + seconds))
}

/// Returns the id of the files of the `number`th revision, 40 hexadecimal digits.
fn files_of(number: u64) -> String {
    format!("{number:040x}")
}

/// Returns the key of the graphs that these tests keep, under the context `context`.
fn key(context: &[u8]) -> GraphKey {
    GraphKey {
        extractor: EXTRACTOR,
        context: ContentId::of(context),
        extent: Extent::Whole,
    }
}

/// Returns the names of the graphs of fixed revisions under `root`, in order.
fn graphs(root: &Path) -> Vec<String> {
    let mut named: Vec<String> = files(root)
        .into_iter()
        .filter(|place| {
            place
                .parent()
                .is_some_and(|folder| folder.ends_with("revisions"))
        })
        .filter_map(|place| Some(place.file_name()?.to_str()?.to_owned()))
        .collect();
    named.sort();
    named
}

/// A fixed revision's graph is kept under the id of its files and its repository, and given back under its key alone.
///
/// Scenario: in a fresh folder, a run keeps a graph for the files `1` of a repository; a later run asks for it under the same key, under another context, for the files `2`, for another repository, and for files named by no id; and keeps a graph under files named by no id.
///
/// Expected behavior:
/// - the graph is written, and stands as `revisions/<id of the files>.graph`;
/// - it is given back under its key;
/// - another context, other files, another repository and a name that is no id are given none;
/// - a graph under a name that is no id is not written.
#[test]
fn a_fixed_revision_s_graph_is_kept_under_its_files_and_given_under_its_key() {
    let root = fresh("revisions-kept").join("cache");
    let (repository, files) = (Path::new(REPOSITORY), files_of(1));

    let written = caches(&root, 0).keep_revision_graph(repository, &files, &key(b"c"), b"a graph");
    let later = caches(&root, 1);

    assert_eq!(written, Stored::Written);
    assert_eq!(graphs(&root), [format!("{files}.graph")]);
    assert_eq!(
        later.revision_graph(repository, &files, &key(b"c")),
        Some(b"a graph".to_vec())
    );
    assert_eq!(
        later.revision_graph(repository, &files, &key(b"other")),
        None
    );
    assert_eq!(
        later.revision_graph(repository, &files_of(2), &key(b"c")),
        None
    );
    assert_eq!(
        later.revision_graph(Path::new("/another"), &files, &key(b"c")),
        None
    );
    assert_eq!(later.revision_graph(repository, "../x", &key(b"c")), None);
    assert!(matches!(
        later.keep_revision_graph(repository, "../x", &key(b"c"), b"a graph"),
        Stored::NotWritten(_)
    ));
}

/// The graphs of the eight fixed revisions read most recently are kept, and a ninth's keeping removes the one read longest ago.
///
/// Scenario: in a fresh folder, eight runs a second apart each keep the graph of the files `0` to `7`; a later run reads the graph of `0`; another keeps the graph of `8`.
///
/// Expected behavior:
/// - the graphs kept are at most eight;
/// - the graph of `1`, read longest ago, is removed, and the graph of `0`, read since, is kept;
/// - the graph of `0` is given still.
#[test]
fn the_eight_read_most_recently_are_kept() {
    let root = fresh("revisions-eight").join("cache");
    let repository = Path::new(REPOSITORY);
    for number in 0..8 {
        let kept = caches(&root, number).keep_revision_graph(
            repository,
            &files_of(number),
            &key(b"c"),
            b"g",
        );
        assert_eq!(kept, Stored::Written);
    }

    let read = caches(&root, 10).revision_graph(repository, &files_of(0), &key(b"c"));
    let ninth = caches(&root, 11).keep_revision_graph(repository, &files_of(8), &key(b"c"), b"g");

    let expected: Vec<String> = [0, 2, 3, 4, 5, 6, 7, 8]
        .map(|number| format!("{}.graph", files_of(number)))
        .to_vec();
    assert_eq!((read.is_some(), ninth), (true, Stored::Written));
    assert_eq!(REVISIONS_KEPT, 8);
    assert_eq!(graphs(&root), expected);
    assert!(
        caches(&root, 12)
            .revision_graph(repository, &files_of(0), &key(b"c"))
            .is_some()
    );
}

/// The fixed revisions' facts are kept in one pack, which reads the newest pack of the repository's trees beside it and keeps only what that one does not hold.
///
/// Scenario: in a fresh folder, a run of a working tree of the repository keeps the facts of `a.py`; a run of a fixed revision keeps `a.py`, its facts found in that pack, and `b.py`, whose facts it made, each with the stamp of its id; a third run of a fixed revision asks for each by its stamp; a fourth run of the working tree asks for its own.
///
/// Expected behavior:
/// - the fixed revision's run finds the facts of `a.py` by their content id, in the working tree's pack;
/// - its write is written, as `revisions.pack`, and the working tree's pack stays the newest;
/// - the next fixed revision's run gives the facts of `a.py` and `b.py` by their stamps;
/// - the working tree's next run gives its own facts of `a.py` by their content id.
#[test]
fn the_fixed_revisions_keep_one_pack_beside_the_newest() {
    let root = fresh("revisions-pack").join("cache");
    let repository = PathBuf::from(REPOSITORY);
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
    let working = caches(&root, 0).at(&place, EXTRACTOR).unwrap();
    working.keep(&a, None, of_a, Kept::Made(b"facts of a".to_vec()));
    assert_eq!(working.write(), Stored::Written);

    let fixed = caches(&root, 1)
        .of_revisions(&repository, EXTRACTOR)
        .unwrap();
    let found = fixed.by_content(&of_a).map(<[u8]>::to_vec);
    fixed.keep(&a, Some(held_a), of_a, Kept::AsRead);
    fixed.keep(&b, Some(held_b), of_b, Kept::Made(b"facts of b".to_vec()));
    let written = fixed.write();

    let next = caches(&root, 2)
        .of_revisions(&repository, EXTRACTOR)
        .unwrap();
    let again = caches(&root, 3).at(&place, EXTRACTOR).unwrap();
    assert_eq!(found, Some(b"facts of a".to_vec()));
    assert_eq!(written, Stored::Written);
    let packs: Vec<String> = files(&root)
        .into_iter()
        .filter(|place| place.extension().is_some_and(|found| found == "pack"))
        .filter_map(|place| Some(place.file_name()?.to_str()?.to_owned()))
        .collect();
    assert!(
        packs.contains(&"revisions.pack".to_owned()) && packs.len() == 2,
        "{packs:?}"
    );
    assert_eq!(next.by_stamp(&a, &held_a), Some(&b"facts of a"[..]));
    assert_eq!(next.by_stamp(&b, &held_b), Some(&b"facts of b"[..]));
    assert_eq!(again.by_content(&of_a), Some(&b"facts of a"[..]));
}

/// The prune removes what no run of a fixed revision read for thirty days: its graphs, their folder once empty, and their pack.
///
/// Scenario: in a fresh folder, a run keeps the pack of a fixed revision's facts and its graph, and every file is set to the time of that run; a run 31 days later keeps the facts of a working tree, which prunes.
///
/// Expected behavior:
/// - before the prune, the pack and the graph stand;
/// - after it, neither stands, and nor does the folder of the graphs.
#[test]
fn the_prune_removes_what_no_fixed_revision_s_run_read_for_thirty_days() {
    let root = fresh("revisions-pruned").join("cache");
    let repository = PathBuf::from(REPOSITORY);
    let a = TreePath::new("a.py").unwrap();
    let first = caches(&root, 0);
    let fixed = first.of_revisions(&repository, EXTRACTOR).unwrap();
    fixed.keep(&a, None, ContentId::of(b"a"), Kept::Made(b"f".to_vec()));
    assert_eq!(fixed.write(), Stored::Written);
    let graph = first.keep_revision_graph(&repository, &files_of(1), &key(b"c"), b"g");
    assert_eq!(graph, Stored::Written);
    for place in files(&root) {
        let set = std::fs::File::options()
            .write(true)
            .open(&place)
            .and_then(|file| file.set_modified(at(FIRST)));
        assert!(set.is_ok(), "{}: {set:?}", place.display());
    }
    let stood = named(&root);

    let place = Place {
        repository: repository.clone(),
        tree: repository.join("tree"),
    };
    let working = caches(&root, 31 * DAY).at(&place, EXTRACTOR).unwrap();
    working.keep(&a, None, ContentId::of(b"a"), Kept::Made(b"f".to_vec()));
    let _ = working.write();

    let left = named(&root);
    assert!(
        stood.iter().any(|name| name.ends_with("/revisions.pack")),
        "{stood:?}"
    );
    assert!(
        stood.iter().any(|name| name.contains("/revisions/")),
        "{stood:?}"
    );
    assert!(
        !left.iter().any(|name| name.ends_with("/revisions.pack")),
        "{left:?}"
    );
    assert!(
        !left.iter().any(|name| name.contains("/revisions/")),
        "{left:?}"
    );
    assert!(
        !folder_named(&root, "revisions"),
        "the folder of the graphs is gone"
    );
}

/// Returns the paths of the files under `root`, as text.
fn named(root: &Path) -> Vec<String> {
    files(root)
        .into_iter()
        .filter_map(|place| Some(place.to_str()?.to_owned()))
        .collect()
}

/// Returns whether a folder named `name` stands anywhere under `root`.
fn folder_named(root: &Path, name: &str) -> bool {
    std::fs::read_dir(root).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            let path = entry.path();
            path.is_dir() && (path.ends_with(name) || folder_named(&path, name))
        })
    })
}
