// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree as one reading: what it remembers of the disk, what it looks
//! at in each request, what it reads by what its listing saw, and what
//! two trees of one repository tell of each other.

use std::os::unix::fs::symlink;

use ports::{Changes, Stamp, Stands, Tree, TreeError, TreePath};
use ports_suite::tree::{Folder, Prepared, assert_holds};

use crate::git::{add, checkout, repository};
use crate::room::{Locked, room, working};

/// A tree is one reading of the disk's names, and the next tree looks again.
///
/// Scenario: on a clean checkout of the suite's head, a working tree is listed, and then `pkg/late.py` is written, in a folder that the tree has looked at, and `pkg/kept.py` is written with other bytes; the first tree is listed once more, and it and a second tree are each asked for both files.
///
/// Expected behavior:
/// - the first tree's second listing is its first, with no `pkg/late.py`;
/// - the first tree refuses `pkg/late.py` as no such file, since the folder did not list it when the tree looked;
/// - the first tree gives the bytes of `pkg/kept.py` as they now stand on disk;
/// - the second tree lists `pkg/late.py`, and gives its bytes.
#[test]
fn a_tree_is_one_reading_of_the_disk_s_names_and_the_next_tree_looks_again() {
    let folder = checkout(room(), "reading-names", &Prepared::head());
    let first = working(&folder).expect("the repository has a working tree");
    let listed = first.entries().expect("the tree lists its entries");
    std::fs::write(folder.path().join("pkg/late.py"), "late = True\n")
        .expect("the file is written");
    std::fs::write(folder.path().join("pkg/kept.py"), "import sys\n").expect("the file is written");
    let late = TreePath::new("pkg/late.py").expect("the path is a path");
    let kept = TreePath::new("pkg/kept.py").expect("the path is a path");

    let again = first.entries();
    let second = working(&folder).expect("the repository has a working tree");

    assert!(listed.iter().all(|entry| entry.path != late));
    assert_eq!(again, Ok(listed));
    assert_eq!(
        first.bytes(&late),
        Err(TreeError::NoSuchFile { path: late.clone() })
    );
    assert_eq!(first.bytes(&kept), Ok(b"import sys\n".to_vec()));
    let held = Prepared::head()
        .file("pkg/late.py", "late = True\n")
        .file("pkg/kept.py", "import sys\n");
    assert_holds(&second, &held);
}

/// A folder that became a link after a tree read beneath it is passed no longer.
///
/// Scenario: on a clean checkout of the suite's head, a working tree is listed and gives the bytes of `pkg/kept.py`; then the folder `pkg` is replaced by a link to a folder outside the repository that holds `kept.py` with other bytes, and the same tree is asked for the file and listed once more.
///
/// Expected behavior:
/// - before, the bytes of `pkg/kept.py` are the head's;
/// - after, they are refused as no such file, and never given from outside;
/// - after, the tree lists `pkg` as a link with its target, and no path beneath it.
#[test]
fn a_folder_that_became_a_link_after_a_tree_read_beneath_it_is_passed_no_longer() {
    let folder = checkout(room(), "reading-linked", &Prepared::head());
    let outside = Folder::fresh(room(), "reading-linked-outside");
    add(
        outside.home(),
        &Prepared::new().file("kept.py", "from outside\n"),
        outside.path(),
    );
    let tree = working(&folder).expect("the repository has a working tree");
    let kept = TreePath::new("pkg/kept.py").expect("the path is a path");
    let pkg = TreePath::new("pkg").expect("the path is a path");
    let _ = tree.entries().expect("the tree lists its entries");
    let before = tree.bytes(&kept);
    std::fs::remove_dir_all(folder.path().join("pkg")).expect("the folder is removed");
    std::os::unix::fs::symlink(outside.path(), folder.path().join("pkg"))
        .expect("the link is made");

    let after = tree.bytes(&kept);
    let listed = tree.entries().expect("the tree lists its entries");

    assert_eq!(before, Ok(b"import os\n".to_vec()));
    assert_eq!(after, Err(TreeError::NoSuchFile { path: kept.clone() }));
    let target = outside.path().as_os_str().as_encoded_bytes().to_vec();
    let beneath: Vec<&TreePath> = listed
        .iter()
        .map(|entry| &entry.path)
        .filter(|listed| listed.as_bytes().starts_with(b"pkg"))
        .collect();
    assert_eq!(beneath, [&pkg]);
    assert!(
        listed
            .iter()
            .any(|entry| entry.path == pkg && entry.stands == Stands::Link(target.clone()))
    );
}

/// A folder of the tree that cannot be read fails the request, and hides no file.
///
/// Scenario: the members are two clean checkouts of the suite's head, in each of which the folder `pkg/sub`, which holds two tracked files, is set to a mode that refuses its owner: `000` in the first, at which it cannot be listed, and `400` in the second, at which it is listed and what stands in it cannot be looked at. Each tree is listed, and asked for the bytes of `pkg/sub/after.py`.
///
/// Expected behavior:
/// - the first's folder is one that the test's user cannot list;
/// - in the first, the listing and the bytes are each refused as unreadable, and the refusal names the folder `pkg/sub` of the working tree;
/// - in the second, each is refused as unreadable, and the refusal names what stands at `pkg/sub/after.py`.
#[test]
fn a_folder_of_the_tree_that_cannot_be_read_fails_the_request_and_hides_no_file() {
    let members = [
        (
            "reading-unlisted",
            0o000,
            "The folder `pkg/sub` of the working tree",
        ),
        (
            "reading-unentered",
            0o400,
            "What stands at `pkg/sub/after.py` of the working tree",
        ),
    ];
    let asked = TreePath::new("pkg/sub/after.py").expect("the path is a path");

    for (name, mode, named) in members {
        let folder = checkout(room(), name, &Prepared::head());
        let sub = folder.path().join("pkg/sub");
        let tree = working(&folder).expect("the repository has a working tree");
        let _locked = Locked::at(&sub, mode).expect("the folder's mode is set");

        let listed = tree.entries().map(|_| ());
        let read = tree.bytes(&asked).map(|_| ());

        assert_eq!(std::fs::read_dir(&sub).is_err(), mode == 0o000, "{name}");
        for refused in [listed, read] {
            assert!(
                matches!(&refused, Err(TreeError::Unreadable { what, .. }) if what == named),
                "{name}: {refused:?}"
            );
        }
    }
}

/// An untracked folder that cannot be listed fails the listing, and an ignored one is never looked into.
///
/// Scenario: on a clean checkout of the suite's head stand, unrecorded, a `.gitignore` that names `closed/`, and the files `closed/x.py` and `scratch/y.py`. The folder `closed` is set to the mode `000`, and a tree is listed; then the folder `scratch` is set to the mode `000` too, and another tree is listed.
///
/// Expected behavior:
/// - neither folder is one that the test's user can list, once its mode is set;
/// - with `closed` alone at that mode, the tree holds the head's entries, `.gitignore` and `scratch/y.py`: a folder that a rule ignores is not read;
/// - with `scratch` at that mode, the listing is refused as unreadable, and the refusal names the folder `scratch` of the working tree: it is never read as an empty folder.
#[test]
fn an_untracked_folder_that_cannot_be_listed_fails_the_listing_and_an_ignored_one_is_never_looked_into()
 {
    let folder = checkout(room(), "reading-untracked-closed", &Prepared::head());
    let top = folder.path();
    let unrecorded = Prepared::new()
        .file(".gitignore", "closed/\n")
        .file("closed/x.py", "x = 1\n")
        .file("scratch/y.py", "y = 1\n");
    add(folder.home(), &unrecorded, top);
    let (closed, scratch) = (top.join("closed"), top.join("scratch"));
    let _closed = Locked::at(&closed, 0o000).expect("the folder's mode is set");

    let ignored = working(&folder).expect("the repository has a working tree");
    let held = Prepared::head()
        .file(".gitignore", "closed/\n")
        .file("scratch/y.py", "y = 1\n");
    assert_holds(&ignored, &held);
    let _scratch = Locked::at(&scratch, 0o000).expect("the folder's mode is set");
    let unlisted = working(&folder).expect("the repository has a working tree");
    let refused = unlisted.entries().map(|_| ());

    assert!(std::fs::read_dir(&closed).is_err());
    assert!(std::fs::read_dir(&scratch).is_err());
    let named = "The folder `scratch` of the working tree";
    assert!(
        matches!(&refused, Err(TreeError::Unreadable { what, .. }) if what == named),
        "{refused:?}"
    );
}

/// A folder that becomes a repository between two listings of one tree stays a folder of that tree.
///
/// Scenario: on a clean checkout of the suite's head, `late/f.py` is made, unrecorded, and a tree is listed; then the folder `late` is made a repository of its own, and the same tree is listed once more and asked for the file. A second tree is made after that.
///
/// Expected behavior:
/// - the first listing holds `late/f.py`;
/// - the first tree's second listing is its first, and it gives the bytes of `late/f.py`: which folder is a nested repository is decided by the names that the tree first saw;
/// - the second tree holds the head's entries and `late` as a nested tree, and refuses `late/f.py` as no such file.
#[test]
fn a_folder_that_becomes_a_repository_between_two_listings_of_one_tree_stays_a_folder_of_it() {
    let folder = checkout(room(), "reading-became-repository", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    add(home, &Prepared::new().file("late/f.py", "late = 1\n"), top);
    let file = TreePath::new("late/f.py").expect("the path is a path");
    let first = working(&folder).expect("the repository has a working tree");
    let listed = first.entries().expect("the tree lists its entries");
    repository(home, &top.join("late"));

    let again = first.entries();
    let second = working(&folder).expect("the repository has a working tree");

    assert!(listed.iter().any(|entry| entry.path == file));
    assert_eq!(again, Ok(listed));
    assert_eq!(first.bytes(&file), Ok(b"late = 1\n".to_vec()));
    assert_holds(&second, &Prepared::head().nested("late"));
    assert_eq!(
        second.bytes(&file),
        Err(TreeError::NoSuchFile { path: file.clone() })
    );
}

/// A nested repository whose own folder is emptied between two listings of one tree stays a nested tree of it.
///
/// Scenario: on a clean checkout of the suite's head, a repository of its own is made at `vendor/untracked`, unrecorded, which holds `inside.py`; a tree is listed, and then the nested repository's `.git` is replaced by an empty folder, which git takes for no repository. The same tree is listed once more and asked for the file, and a second tree is made after that.
///
/// Expected behavior:
/// - the first tree's second listing is its first, which holds `vendor/untracked` as a nested tree, and it refuses `vendor/untracked/inside.py` as no such file, as its first listing said;
/// - the second tree holds the head's entries and `vendor/untracked/inside.py` as a file, with its bytes.
#[test]
fn a_nested_repository_whose_own_folder_is_emptied_between_two_listings_stays_a_nested_tree() {
    let folder = checkout(room(), "reading-emptied-repository", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    add(home, &Prepared::new().nested("vendor/untracked"), top);
    let inside = TreePath::new("vendor/untracked/inside.py").expect("the path is a path");
    let first = working(&folder).expect("the repository has a working tree");
    let listed = first.entries().expect("the tree lists its entries");
    let own = top.join("vendor/untracked/.git");
    std::fs::remove_dir_all(&own).expect("the folder is removed");
    std::fs::create_dir(&own).expect("the empty folder is made");

    let again = first.entries();
    let second = working(&folder).expect("the repository has a working tree");

    let nested = TreePath::new("vendor/untracked").expect("the path is a path");
    assert!(
        listed
            .iter()
            .any(|entry| entry.path == nested && entry.stands == Stands::Nested)
    );
    assert_eq!(again, Ok(listed));
    assert_eq!(
        first.bytes(&inside),
        Err(TreeError::NoSuchFile {
            path: inside.clone()
        })
    );
    let held = Prepared::head().file("vendor/untracked/inside.py", "inside = 'the nested tree'\n");
    assert_holds(&second, &held);
}

/// A folder's rules that are written after a tree first listed the folder change nothing in its next listing.
///
/// Scenario: on a clean checkout of the suite's head, `scratch/x.log` and `scratch/y.py` are made, unrecorded, and a tree is listed; then `scratch/.gitignore`, which names `*.log`, is written, and the same tree is listed once more. A second tree is made after that.
///
/// Expected behavior:
/// - the first listing holds `scratch/x.log`;
/// - the first tree's second listing is its first: the folder listed no rules when the tree looked;
/// - the second tree holds the head's entries, `scratch/.gitignore` and `scratch/y.py`, and no `scratch/x.log`.
#[test]
fn a_folder_s_rules_written_after_a_tree_first_listed_it_change_nothing_in_its_next_listing() {
    let folder = checkout(room(), "reading-late-rules", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    let unrecorded = Prepared::new()
        .file("scratch/x.log", "noise\n")
        .file("scratch/y.py", "y = 1\n");
    add(home, &unrecorded, top);
    let first = working(&folder).expect("the repository has a working tree");
    let listed = first.entries().expect("the tree lists its entries");
    add(
        home,
        &Prepared::new().file("scratch/.gitignore", "*.log\n"),
        top,
    );

    let again = first.entries();
    let second = working(&folder).expect("the repository has a working tree");

    let noise = TreePath::new("scratch/x.log").expect("the path is a path");
    assert!(listed.iter().any(|entry| entry.path == noise));
    assert_eq!(again, Ok(listed));
    let held = Prepared::head()
        .file("scratch/.gitignore", "*.log\n")
        .file("scratch/y.py", "y = 1\n");
    assert_holds(&second, &held);
}

/// Two working trees of one repository tell no edit that was made between them.
///
/// Scenario: on a clean checkout of the suite's head, a working tree is made and listed; then `pkg/kept.py` is written with other bytes and `pkg/late.py` is made, and a second working tree of the same repository is made and asked what changed since the first.
///
/// Expected behavior:
/// - `pkg/kept.py` is not told as changed: both trees read the bytes that stand on disk now;
/// - `pkg/late.py` is told as added, since the first tree had looked at its folder before the file was made, and nothing else is told.
#[test]
fn two_working_trees_of_one_repository_tell_no_edit_that_was_made_between_them() {
    let folder = checkout(room(), "reading-two-trees", &Prepared::head());
    let first = working(&folder).expect("the repository has a working tree");
    let _ = first.entries().expect("the tree lists its entries");
    std::fs::write(folder.path().join("pkg/kept.py"), "import sys\n").expect("the file is written");
    std::fs::write(folder.path().join("pkg/late.py"), "late = True\n")
        .expect("the file is written");
    let second = working(&folder).expect("the repository has a working tree");

    let changed = second.changed_since(&first);

    let late = TreePath::new("pkg/late.py").expect("the path is a path");
    assert_eq!(
        changed,
        Ok(Changes {
            added: vec![late],
            ..Changes::default()
        })
    );
}

/// A file that a listing looked at is read as it stands when it is asked, whatever changed at its path since.
///
/// Scenario: on a clean checkout of the suite's head, a working tree is listed and gives the stamp of `pkg/edited.py`; then `pkg/edited.py` is written again in place, longer; `pkg/twin_a.py` is replaced by another file renamed over it; `pkg/copy.py` is removed; `pkg/twin_b.py` is replaced by a link to a file outside the repository; `a.py` is replaced by a folder; and `pkg/kept.py` is moved to `pkg/kept_away.py`, written longer there, and a link to it is put at `pkg/kept.py`. The same tree is asked for the bytes of each, and of `pkg/sub/after.py`, which nothing changed, then listed once more and asked for the stamp of `pkg/edited.py`.
///
/// Expected behavior:
/// - `pkg/sub/after.py` gives the head's bytes;
/// - `pkg/edited.py` and `pkg/twin_a.py` give the bytes that stand there now;
/// - `pkg/copy.py` and `a.py` are refused as no such file;
/// - `pkg/twin_b.py` and `pkg/kept.py` are refused as not a file, and never give the bytes that their links lead to;
/// - after the second listing, the stamp of `pkg/edited.py` is what the system says of it now, and not the first listing's.
#[test]
fn a_file_that_a_listing_looked_at_is_read_as_it_stands_whatever_changed_at_its_path_since() {
    let folder = checkout(room(), "reading-changed-since", &Prepared::head());
    let outside = Folder::fresh(room(), "reading-changed-since-outside");
    std::fs::create_dir_all(outside.path()).expect("the folder is made");
    std::fs::write(outside.path().join("o.py"), "from outside\n").expect("the file is written");
    let top = folder.path();
    let path = |text: &str| TreePath::new(text).expect("the path is a path");
    let tree = working(&folder).expect("the repository has a working tree");
    let _ = tree.entries().expect("the tree lists its entries");
    let first = tree.stamp(&path("pkg/edited.py"));
    std::fs::write(top.join("pkg/edited.py"), "x = 'written again, longer'\n")
        .expect("the file is written");
    std::fs::write(top.join("pkg/twin_a.new"), "twin = 'replaced'\n").expect("the file is written");
    std::fs::rename(top.join("pkg/twin_a.new"), top.join("pkg/twin_a.py"))
        .expect("the file is renamed");
    std::fs::remove_file(top.join("pkg/copy.py")).expect("the file is removed");
    std::fs::remove_file(top.join("pkg/twin_b.py")).expect("the file is removed");
    symlink(outside.path().join("o.py"), top.join("pkg/twin_b.py")).expect("the link is made");
    std::fs::remove_file(top.join("a.py")).expect("the file is removed");
    std::fs::create_dir(top.join("a.py")).expect("the folder is made");
    std::fs::rename(top.join("pkg/kept.py"), top.join("pkg/kept_away.py"))
        .expect("the file is moved");
    std::fs::write(top.join("pkg/kept_away.py"), "import os\nimport sys\n")
        .expect("the file is written");
    symlink("kept_away.py", top.join("pkg/kept.py")).expect("the link is made");

    let read = |text: &str| tree.bytes(&path(text));
    let unchanged = read("pkg/sub/after.py");
    let (edited, replaced) = (read("pkg/edited.py"), read("pkg/twin_a.py"));
    let (removed, folder_now) = (read("pkg/copy.py"), read("a.py"));
    let (outward, moved) = (read("pkg/twin_b.py"), read("pkg/kept.py"));
    let _ = tree.entries().expect("the tree lists its entries");
    let again = tree.stamp(&path("pkg/edited.py"));

    assert_eq!(unchanged, Ok(b"moved = 'whole'\n".to_vec()));
    assert_eq!(edited, Ok(b"x = 'written again, longer'\n".to_vec()));
    assert_eq!(replaced, Ok(b"twin = 'replaced'\n".to_vec()));
    for (refused, text) in [(removed, "pkg/copy.py"), (folder_now, "a.py")] {
        assert_eq!(refused, Err(TreeError::NoSuchFile { path: path(text) }));
    }
    for (refused, text) in [(outward, "pkg/twin_b.py"), (moved, "pkg/kept.py")] {
        assert_eq!(refused, Err(TreeError::NotAFile { path: path(text) }));
    }
    let now = std::fs::symlink_metadata(top.join("pkg/edited.py")).expect("the file stands");
    assert_eq!(again, Some(Stamp::of(&now)));
    assert!(first.is_some() && again != first);
}

/// A folder above a file that a listing looked at, moved since and a link to it put in its place, leads the read to that same file.
///
/// Scenario: on a clean checkout of the suite's head, a working tree is listed; then the folder `pkg/sub` is moved to `pkg/sub_away`, which changes no file in it, and a link to it is put at `pkg/sub`. The same tree, and a second tree made after that, are each asked for the bytes of `pkg/sub/after.py`.
///
/// Expected behavior:
/// - the first tree gives the head's bytes: the folders above a file that its listing looked at are not looked at again, and the file that opens is the one that the listing saw, unchanged;
/// - the second tree, whose listing finds the link, refuses the path as no such file.
#[test]
fn a_folder_above_a_looked_at_file_moved_and_linked_in_its_place_leads_to_that_same_file() {
    let folder = checkout(room(), "reading-folder-moved", &Prepared::head());
    let top = folder.path();
    let after = TreePath::new("pkg/sub/after.py").expect("the path is a path");
    let first = working(&folder).expect("the repository has a working tree");
    let _ = first.entries().expect("the tree lists its entries");
    std::fs::rename(top.join("pkg/sub"), top.join("pkg/sub_away")).expect("the folder is moved");
    symlink("sub_away", top.join("pkg/sub")).expect("the link is made");

    let read = first.bytes(&after);
    let second = working(&folder).expect("the repository has a working tree");
    let _ = second.entries().expect("the tree lists its entries");

    assert_eq!(read, Ok(b"moved = 'whole'\n".to_vec()));
    assert_eq!(
        second.bytes(&after),
        Err(TreeError::NoSuchFile {
            path: after.clone()
        })
    );
}
