// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trust that the cache's folder asks: a folder that is not the
//! user's own is not used; a write goes to the folder that was checked,
//! whatever is put in its place since; what stands where a pack or the
//! name of the newest should, and is no regular file, is read as nothing,
//! and never waited on; and the prune removes only what the cache writes,
//! in a folder that the cache made.

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use ordy_cache_disk::DiskCaches;
use ports::{Cache, Caches, Kept, Place, Stored, TreePath};
use ports_suite::cache::EXTRACTOR;

use crate::{at, files, fresh};

/// The second at which the first run begins, in 2004.
const FIRST: u64 = 1_100_000_000;

/// A week and a day, in seconds: past the prune's 7 days.
const WEEK: u64 = 8 * 24 * 60 * 60;

/// Returns the place of the repository and tree `tree`.
fn place(tree: &str) -> Place {
    Place {
        repository: PathBuf::from(tree),
        tree: PathBuf::from(tree),
    }
}

/// Returns the content id of the one file that a run keeps for `place`.
fn content(place: &Place) -> facts::ContentId {
    facts::ContentId::of(place.tree.as_os_str().as_encoded_bytes())
}

/// Returns the caches in `root` for a run that began at `begun`.
fn caches(root: &Path, begun: SystemTime) -> DiskCaches {
    DiskCaches::new(Some(root.to_path_buf()), begun)
}

/// Writes, by a run that began at `begun`, one file's facts for the tree
/// at `place`: not written where the caches give no cache.
fn written(root: &Path, place: &Place, begun: SystemTime) -> Stored {
    let Some(cache) = caches(root, begun).at(place, EXTRACTOR) else {
        return Stored::NotWritten("no cache is given".to_owned());
    };
    if let Ok(path) = TreePath::new("a.py") {
        cache.keep(&path, None, content(place), Kept::Made(b"facts".to_vec()));
    }
    cache.write()
}

/// Returns whether a run that began at `begun` reads the facts kept for
/// the tree at `place`, by their content id.
fn reads(root: &Path, place: &Place, begun: SystemTime) -> bool {
    caches(root, begun)
        .at(place, EXTRACTOR)
        .is_some_and(|cache| cache.by_content(&content(place)).is_some())
}

/// Sets the mode of `place` to `mode`.
fn moded(place: &Path, mode: u32) {
    let set = fs::set_permissions(place, fs::Permissions::from_mode(mode));
    assert!(
        set.is_ok(),
        "{} is set to {mode:o}: {set:?}",
        place.display()
    );
}

/// Returns the first file under `root` whose name ends with `name`.
fn found(root: &Path, name: &str) -> Option<PathBuf> {
    files(root)
        .into_iter()
        .find(|place| place.to_string_lossy().ends_with(name))
}

/// Puts a pipe at `place`, where a file stood.
fn piped(place: &Path) {
    let _ = fs::remove_file(place);
    let made = Command::new("mkfifo").arg(place).status();
    assert!(
        made.is_ok_and(|status| status.success()),
        "a pipe stands at {}",
        place.display()
    );
}

/// Puts a link to the device that gives zeros without end at `place`.
fn linked_to_zeros(place: &Path) {
    let _ = fs::remove_file(place);
    let linked = symlink("/dev/zero", place);
    assert!(
        linked.is_ok(),
        "{} links to zeros: {linked:?}",
        place.display()
    );
}

/// A folder that is not the user's own, or that the group or others may write, is not used.
///
/// Scenario: caches are asked the cache of a place in `/`, which another user owns; in a fresh folder that everyone may write; in one that the group may write; in one that only the user may write, whose `facts` the group may write; in one that only the user may write, whose `facts` others may read; and in one whose `facts` is a link to a folder of the user's own.
///
/// Expected behavior:
/// - in `/`, they give no cache;
/// - in the folder that everyone may write, none;
/// - in the folder that the group may write, none;
/// - in the folder whose `facts` the group may write, none;
/// - in the folder whose `facts` others may only read, a cache;
/// - in the folder whose `facts` is a link, none.
#[test]
fn a_folder_that_is_not_the_user_s_own_is_not_used() {
    let here = place("/trusted");
    let given = |root: &Path| caches(root, at(FIRST)).at(&here, EXTRACTOR).is_some();
    let everyone = fresh("everyone");
    moded(&everyone, 0o777);
    let group = fresh("group");
    moded(&group, 0o770);
    let facts_of_group = fresh("facts-of-group");
    fs::create_dir(facts_of_group.join("facts")).expect("facts is made");
    moded(&facts_of_group.join("facts"), 0o770);
    let own = fresh("own");
    fs::create_dir(own.join("facts")).expect("facts is made");
    moded(&own.join("facts"), 0o755);
    let facts_linked = fresh("facts-linked");
    fs::create_dir(facts_linked.join("elsewhere")).expect("a folder is made");
    moded(&facts_linked.join("elsewhere"), 0o700);
    symlink(facts_linked.join("elsewhere"), facts_linked.join("facts")).expect("the link is made");

    assert!(!given(Path::new("/")), "in `/`, no cache");
    assert!(
        !given(&everyone),
        "in the folder that everyone may write, none"
    );
    assert!(
        !given(&group),
        "in the folder that the group may write, none"
    );
    assert!(
        !given(&facts_of_group),
        "in the folder whose `facts` the group may write, none"
    );
    assert!(
        given(&own),
        "in the folder whose `facts` others may only read, a cache"
    );
    assert!(
        !given(&facts_linked),
        "in the folder whose `facts` is a link, none"
    );
}

/// A run writes into the folder that was checked when its cache was given, and never into one put in its place since.
///
/// Scenario: in a fresh folder, a run writes a tree's pack; a second run is given the cache of the tree; the cache's folder is then moved aside and an empty folder, that everyone may write, is made at its path; the second run keeps another file and writes.
///
/// Expected behavior:
/// - the second run writes;
/// - the folder moved aside holds one pack, which a run given that folder reads with the second run's file;
/// - nothing is written into the folder made in its place.
#[test]
fn a_run_writes_into_the_folder_that_was_checked_and_never_into_one_put_in_its_place() {
    let outside = fresh("swapped");
    let (root, aside) = (outside.join("cache"), outside.join("aside"));
    let here = place("/swapped");
    assert_eq!(written(&root, &here, at(FIRST)), Stored::Written, "written");
    let cache = caches(&root, at(FIRST))
        .at(&here, EXTRACTOR)
        .expect("a cache");
    fs::rename(&root, &aside).expect("the folder is moved aside");
    fs::create_dir(&root).expect("a folder is made in its place");
    moded(&root, 0o777);
    let other = facts::ContentId::of(b"another file");
    cache.keep(
        &TreePath::new("b.py").expect("a path"),
        None,
        other,
        Kept::Made(b"other facts".to_vec()),
    );

    let stored = cache.write();

    assert_eq!(stored, Stored::Written, "the second run writes");
    let reads_aside = caches(&aside, at(FIRST))
        .at(&here, EXTRACTOR)
        .is_some_and(|cache| cache.by_content(&other).is_some());
    assert!(
        reads_aside
            && files(&aside)
                .iter()
                .filter(|file| file.to_string_lossy().ends_with(".pack"))
                .count()
                == 1,
        "the folder moved aside holds the one pack, with the second run's file"
    );
    assert_eq!(
        files(&root),
        Vec::<PathBuf>::new(),
        "nothing in the folder put in its place"
    );
}

/// A cache's folder named through a link of the user's is used, as the folder that the link leads to.
///
/// Scenario: a fresh folder holds a folder of the user's alone and a link to it; a run that names the link as the cache's folder writes a tree's pack, and a run that names it again reads it.
///
/// Expected behavior:
/// - the run writes;
/// - the next run reads the pack that was written;
/// - the pack stands in the folder that the link leads to.
#[test]
fn a_folder_named_through_a_link_of_the_user_s_is_used() {
    let outside = fresh("named-through-a-link");
    let (real, link) = (outside.join("real"), outside.join("link"));
    fs::create_dir(&real).expect("the folder is made");
    moded(&real, 0o700);
    symlink(&real, &link).expect("the link is made");
    let here = place("/linked-root");

    let stored = written(&link, &here, at(FIRST));

    assert_eq!(stored, Stored::Written, "the run writes");
    assert!(
        reads(&link, &here, at(FIRST)),
        "the next run reads the pack"
    );
    assert!(
        found(&real, ".pack").is_some(),
        "the pack stands where the link leads"
    );
}

/// A file that a run refreshes is never one that a link in its place leads to.
///
/// Scenario: in a fresh folder, a tree's pack is written and aged to the first run's second; it is moved outside the cache's folder and a link to it stands in its place, both aged; a run two days later keeps what it read, which writes nothing and refreshes the pack's time where it is older than a day.
///
/// Expected behavior:
/// - the run writes nothing;
/// - the file that the link leads to keeps its time.
#[test]
fn a_refresh_never_touches_what_a_link_in_a_file_s_place_leads_to() {
    let outside = fresh("refresh-link");
    let root = outside.join("cache");
    let here = place("/refreshed-link");
    assert_eq!(written(&root, &here, at(FIRST)), Stored::Written, "written");
    let pack = found(&root, ".pack").expect("a pack");
    let aside = outside.join("aside.pack");
    fs::rename(&pack, &aside).expect("the pack is moved outside");
    symlink(&aside, &pack).expect("a link stands in its place");
    let aged = fs::File::options()
        .write(true)
        .open(&aside)
        .and_then(|file| file.set_modified(at(FIRST)));
    assert!(aged.is_ok(), "the pack outside is aged: {aged:?}");
    let later = at(FIRST + 2 * 24 * 60 * 60);

    let stored = caches(&root, later).at(&here, EXTRACTOR).map(Cache::write);

    assert_eq!(stored, Some(Stored::Unchanged), "the run writes nothing");
    let time = fs::metadata(&aside)
        .and_then(|metadata| metadata.modified())
        .ok();
    assert_eq!(
        time,
        Some(at(FIRST)),
        "the file the link leads to keeps its time"
    );
}

/// A pipe or a link to a device where a pack or the newest's name should be is read as nothing, and not waited on.
///
/// Scenario: in a fresh folder, a tree's pack is written; then it is moved aside and a link to it stands in its place, and a run reads it; then a pipe stands in its place, and a run reads it; then a link to the device of zeros stands in its place, and a run reads it. In another fresh folder, a tree's pack is written, and another tree of its repository, that no run wrote, starts from it; then a pipe stands where the newest's name was, and a run of the other tree reads; then a link to the device of zeros.
///
/// Expected behavior:
/// - the run reads the pack that was written;
/// - with a link to it in its place, the run reads nothing;
/// - with a pipe in its place, the run reads nothing, and returns;
/// - with a link to the device of zeros in its place, the run reads nothing, and returns;
/// - the other tree starts from the newest pack of its repository;
/// - with a pipe where the newest's name was, it starts from nothing;
/// - with a link to the device of zeros there, it starts from nothing.
#[test]
fn a_pipe_or_a_device_where_a_file_of_the_cache_should_be_is_read_as_nothing() {
    let (root, seeded) = (fresh("pipe-pack"), fresh("pipe-newest"));
    let here = place("/piped");
    let other = Place {
        repository: here.repository.clone(),
        tree: PathBuf::from("/piped-other"),
    };
    assert_eq!(written(&root, &here, at(FIRST)), Stored::Written, "written");
    let read_before = reads(&root, &here, at(FIRST));
    let pack = found(&root, ".pack").expect("a pack");
    let aside = root.join("aside.pack");
    fs::rename(&pack, &aside).expect("the pack is moved aside");
    symlink(&aside, &pack).expect("a link stands in its place");
    let read_through_a_link = reads(&root, &here, at(FIRST));
    piped(&pack);
    let read_through_a_pipe = reads(&root, &here, at(FIRST));
    linked_to_zeros(&pack);
    let read_through_a_device = reads(&root, &here, at(FIRST));
    assert_eq!(
        written(&seeded, &here, at(FIRST)),
        Stored::Written,
        "written"
    );
    let starts = || {
        let cache = caches(&seeded, at(FIRST))
            .at(&other, EXTRACTOR)
            .expect("a cache");
        cache.by_content(&content(&here)).is_some()
    };
    let started_before = starts();
    let newest = found(&seeded, "newest").expect("the newest's name");
    piped(&newest);
    let started_through_a_pipe = starts();
    linked_to_zeros(&newest);
    let started_through_a_device = starts();

    assert!(read_before, "the run reads the pack that was written");
    assert!(
        !read_through_a_link,
        "with a link to it in its place, nothing"
    );
    assert!(!read_through_a_pipe, "with a pipe in its place, nothing");
    assert!(
        !read_through_a_device,
        "with a link to zeros in its place, nothing"
    );
    assert!(started_before, "the other tree starts from the newest pack");
    assert!(
        !started_through_a_pipe,
        "with a pipe for the newest's name, nothing"
    );
    assert!(
        !started_through_a_device,
        "with a link to zeros for it, nothing"
    );
}

/// The prune leaves a folder that the cache did not make, and writes no tag into it.
///
/// Scenario: a fresh folder of the user's, which holds a note of theirs and, under `facts`, a folder of a major with a repository's folder holding a pack and a file of their own, is named as the cache's folder; every file is aged to the first run's second, and a run a week and a day later writes a tree there.
///
/// Expected behavior:
/// - the run writes;
/// - every file that the user's folder held stays;
/// - no tag and no time of a prune are written into it.
#[test]
fn the_prune_leaves_a_folder_that_the_cache_did_not_make() {
    let root = fresh("users");
    let repository = root.join("facts/v1-e4/0123456789abcdef0123456789abcdef");
    fs::create_dir_all(&repository).expect("the folders are made");
    let theirs = [
        root.join("notes.txt"),
        repository.join("fedcba9876543210fedcba9876543210.pack"),
        repository.join("theirs.txt"),
    ];
    for file in &theirs {
        fs::write(file, b"the user's").expect("the user's file is written");
        let aged = fs::File::options()
            .write(true)
            .open(file)
            .and_then(|opened| opened.set_modified(at(FIRST)));
        assert!(aged.is_ok(), "{} is aged: {aged:?}", file.display());
    }

    let stored = written(&root, &place("/users"), at(FIRST + WEEK));

    assert_eq!(stored, Stored::Written, "the run writes");
    assert!(
        theirs.iter().all(|file| file.exists()),
        "every file of the user's stays"
    );
    assert!(
        !root.join("CACHEDIR.TAG").exists() && !root.join("last-pruned").exists(),
        "no tag and no time of a prune"
    );
}

/// The prune of the cache's own folder removes only what the cache writes, and follows no link.
///
/// Scenario: a run makes the cache's folder and writes a tree; a user's folder outside it holds a pack aged to the first run's second, a link under `facts` named as a major's folder leads to it, a file of the user's named as no file of the cache stands in the repository's folder, and every file is aged to the first run's second; a run a week and a day later writes another tree.
///
/// Expected behavior:
/// - the folder that the run made holds the tag;
/// - the run a week and a day later writes;
/// - the pack of the first tree, old, is removed;
/// - the pack behind the link stays, and so does the link;
/// - the file of the user's in the repository's folder stays.
#[test]
fn the_prune_removes_only_what_the_cache_writes_and_follows_no_link() {
    let outside = fresh("pruned-links");
    let root = outside.join("cache");
    let (first, later) = (place("/linked"), place("/linked-later"));
    assert_eq!(
        written(&root, &first, at(FIRST)),
        Stored::Written,
        "written"
    );
    let tagged = root.join("CACHEDIR.TAG").exists();
    let old = found(&root, ".pack").expect("a pack");
    let behind = outside.join("users");
    fs::create_dir(&behind).expect("the user's folder is made");
    let hidden = behind.join("0123456789abcdef0123456789abcdef");
    fs::create_dir(&hidden).expect("a folder of the user's is made");
    let kept_behind = hidden.join("fedcba9876543210fedcba9876543210.pack");
    fs::write(&kept_behind, b"the user's").expect("the user's pack is written");
    let link = root.join("facts/v1-e9");
    symlink(&behind, &link).expect("the link is made");
    let note = old.with_file_name("notes.txt");
    fs::write(&note, b"the user's").expect("the user's note is written");
    for file in files(&outside).iter().chain([&kept_behind]) {
        let _ = fs::File::options()
            .write(true)
            .open(file)
            .and_then(|opened| opened.set_modified(at(FIRST)));
    }

    let stored = written(&root, &later, at(FIRST + WEEK));

    assert!(tagged, "the folder that the run made holds the tag");
    assert_eq!(
        stored,
        Stored::Written,
        "the run a week and a day later writes"
    );
    assert!(!old.exists(), "the old pack is removed");
    assert!(
        kept_behind.exists() && fs::symlink_metadata(&link).is_ok(),
        "the pack behind the link stays, and so does the link"
    );
    assert!(note.exists(), "the user's file stays");
}
