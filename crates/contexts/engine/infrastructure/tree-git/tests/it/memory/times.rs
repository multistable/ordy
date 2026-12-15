// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stamps that a memory is trusted by: a file's own, asked by its path
//! where its folder was taken from the memory, and never a read's; a
//! folder's, not settled or from the future; a folder above made a link,
//! before, during or while a listing reads; a folder closed; and a memory
//! damaged.

use std::os::unix::fs::symlink;

use ports::{Stamp, Tree, TreeError, TreePath};
use ports_suite::tree::Folder;

use super::given::{LATER, Outcome, forged, kept, listings, outcome, paths, shape, took};
use crate::git::checkout;
use crate::room::{Locked, room, working};

/// Returns the time, in nanoseconds since the Unix epoch, at which the
/// file `pkg/a.py` of `folder` last changed, as its stamp says: within a
/// tick of the last change of its folder, which the checkout made with it.
fn changed(folder: &Folder) -> Option<i128> {
    let tree = working(folder).ok()?;
    let stamp: Stamp = {
        let _ = tree.entries().ok()?;
        tree.stamp(&TreePath::new("pkg/a.py").ok()?)?
    };
    Some(stamp.changed.max(stamp.modified))
}

/// A file's bytes changed in place after a memory was kept give it the stamp that a tree given no memory gives it.
///
/// Scenario: on a fresh checkout of the shape, whose memory is kept, a tree gives the stamp of `pkg/a.py`; the file is rewritten in place with other bytes; a tree given the memory and a tree given none each give its stamp.
///
/// Expected behavior:
/// - the tree given the memory lists as a tree given none and as git, and keeps no memory anew;
/// - it gives `pkg/a.py` the stamp that the tree given none gives, which is not the stamp from before.
#[test]
fn a_file_changed_in_place_is_given_the_stamp_that_a_tree_given_no_memory_gives() {
    let folder = checkout(room(), "memory-times-bytes", &shape());
    let memory = kept(&folder, LATER).unwrap();
    let path = TreePath::new("pkg/a.py").unwrap();
    let before = {
        let tree = working(&folder).unwrap();
        let _ = tree.entries().unwrap();
        tree.stamp(&path)
    };
    std::fs::write(folder.path().join("pkg/a.py"), "import os\nimport sys\n").unwrap();

    let listed = outcome(&folder, &memory, LATER).unwrap();
    let recalled = {
        let tree = working(&folder).unwrap();
        tree.recall(&memory, LATER);
        let _ = tree.entries().unwrap();
        tree.stamp(&path)
    };
    let fresh = {
        let tree = working(&folder).unwrap();
        let _ = tree.entries().unwrap();
        tree.stamp(&path)
    };

    assert_eq!(
        listed,
        Outcome {
            as_fresh: true,
            as_git: true,
            kept: false
        }
    );
    assert!(recalled.is_some() && recalled == fresh && recalled != before);
}

/// A memory whose folders are not settled, or from the future, is not trusted, and one damaged is no memory.
///
/// Scenario: on a fresh checkout of the shape, the memory is kept by a run that began one second after `pkg/a.py` last changed, within the two seconds that a stamp settles in, and another at the far run's start; each is forged so that `pkg` is said to list `q.py`. A tree is given the first; a tree the second as by a run that began before `pkg` last changed; a tree the second at the far run's start, as a control; and trees are given the unforged memories, the second with one byte changed.
///
/// Expected behavior:
/// - given the memory not settled, or from the future, the tree takes no folder from it: it lists no `pkg/q.py`; given the control, it does;
/// - given the memory not settled, or damaged, each tree lists as a tree given none and as git, and keeps a memory anew.
#[test]
fn a_memory_not_settled_from_the_future_or_damaged_is_not_trusted() {
    let folder = checkout(room(), "memory-times-settled", &shape());
    let near = changed(&folder).unwrap() + 1_000_000_000;
    let unsettled = kept(&folder, near).unwrap();
    let memory = kept(&folder, LATER).unwrap();
    let mut damaged = memory.clone();
    damaged[20] ^= 1;

    let taken = [
        took(&folder, &forged(&unsettled).unwrap(), LATER).unwrap(),
        took(&folder, &forged(&memory).unwrap(), 0).unwrap(),
        took(&folder, &forged(&memory).unwrap(), LATER).unwrap(),
    ];
    let outcomes = [
        outcome(&folder, &unsettled, LATER).unwrap(),
        outcome(&folder, &damaged, LATER).unwrap(),
    ];

    assert_eq!(taken, [false, false, true]);
    assert_eq!(
        outcomes,
        [Outcome {
            as_fresh: true,
            as_git: true,
            kept: true
        }; 2]
    );
}

/// A folder above a remembered folder made a link, before a listing or during one, is passed no longer, and a file beneath it is never read through it.
///
/// Scenario: on a fresh checkout of the shape, whose memory is kept, `pkg` is replaced by a link to a folder outside the tree that holds the same names, and a tree is given the memory; then, on another such checkout, a tree is given the memory and listed, `pkg/sub`, a folder taken from the memory, is replaced by a link to the outside folder's `sub`, and the tree is asked for the bytes of `pkg/sub/b.py` and for its stamp.
///
/// Expected behavior:
/// - before the listing, the tree lists as a tree given none, `pkg` a link, which departs from git's listing of the tracked files beneath it, and keeps a memory anew;
/// - during it, the bytes of `pkg/sub/b.py` are refused as no such file, since a read looks at each folder above it, and its stamp, asked by its path, is not the stamp of the file that the listing held.
#[test]
fn a_folder_above_made_a_link_is_passed_no_longer() {
    let outside = Folder::fresh(room(), "memory-times-outside");
    std::fs::create_dir_all(outside.path().join("sub")).unwrap();
    for (name, text) in [
        ("__init__.py", "\n"),
        ("a.py", "elsewhere = 1\n"),
        ("sub/b.py", "b = 1\n"),
    ] {
        std::fs::write(outside.path().join(name), text).unwrap();
    }
    let before = checkout(room(), "memory-times-link-before", &shape());
    let memory = kept(&before, LATER).unwrap();
    std::fs::remove_dir_all(before.path().join("pkg")).unwrap();
    symlink(outside.path(), before.path().join("pkg")).unwrap();
    let during = checkout(room(), "memory-times-link-during", &shape());
    let kept_during = kept(&during, LATER).unwrap();
    let path = TreePath::new("pkg/sub/b.py").unwrap();

    let listed = outcome(&before, &memory, LATER).unwrap();
    let tree = working(&during).unwrap();
    tree.recall(&kept_during, LATER);
    let _ = tree.entries().unwrap();
    let listed_stamp = {
        let fresh = working(&during).unwrap();
        let _ = fresh.entries().unwrap();
        fresh.stamp(&path)
    };
    std::fs::remove_dir_all(during.path().join("pkg/sub")).unwrap();
    symlink(outside.path().join("sub"), during.path().join("pkg/sub")).unwrap();
    let bytes = tree.bytes(&path);
    let stamp = tree.stamp(&path);

    let expected = Outcome {
        as_fresh: true,
        as_git: false,
        kept: true,
    };
    assert_eq!(listed, expected);
    assert_eq!(bytes, Err(TreeError::NoSuchFile { path }));
    assert!(listed_stamp.is_some() && stamp != listed_stamp);
}

/// A file of a folder taken from a memory is never read by the stamp that its path gave.
///
/// Scenario: on a fresh checkout of the shape, whose memory is kept, a tree is given the memory and listed; then `pkg/sub`, a folder taken from the memory, is replaced by a link to a folder outside the tree that holds `b.py`, and the tree is asked for the stamp of `pkg/sub/b.py` and then for its bytes, in the order in which a build asks them.
///
/// Expected behavior:
/// - the stamp is the one that the system gives the outside file, asked by the path;
/// - the bytes are refused as no such file, and never given from outside: a stamp that no listing took through the folders' names lets no file be read by it.
#[test]
fn a_file_of_a_remembered_folder_is_never_read_by_the_stamp_that_its_path_gave() {
    let outside = Folder::fresh(room(), "memory-times-asked-outside");
    std::fs::create_dir_all(outside.path()).unwrap();
    std::fs::write(outside.path().join("b.py"), "b = 'outside'\n").unwrap();
    let folder = checkout(room(), "memory-times-asked", &shape());
    let memory = kept(&folder, LATER).unwrap();
    let path = TreePath::new("pkg/sub/b.py").unwrap();
    let tree = working(&folder).unwrap();
    tree.recall(&memory, LATER);
    let _ = tree.entries().unwrap();
    std::fs::remove_dir_all(folder.path().join("pkg/sub")).unwrap();
    symlink(outside.path(), folder.path().join("pkg/sub")).unwrap();

    let stamp = tree.stamp(&path);
    let bytes = tree.bytes(&path);

    let system = std::fs::symlink_metadata(outside.path().join("b.py")).unwrap();
    assert_eq!(stamp, Some(Stamp::of(&system)));
    assert_eq!(bytes, Err(TreeError::NoSuchFile { path }));
}

/// A folder made a link while a tree given a memory lists it lets no file beneath it be read through the link.
///
/// Scenario: on a fresh checkout of the shape, whose memory is kept, `pkg/sub/new.py` is written, so that `pkg/sub` is read anew; a tree is given the memory, and then `pkg/sub` is replaced by a link to the folder `sub` of a folder outside the tree, whose `b.py` holds other bytes; the tree is listed and asked for the bytes of `pkg/sub/b.py`.
///
/// Expected behavior:
/// - the bytes are refused as no such file, as a read that looks at each folder above the file refuses them, and the outside file's bytes are never given.
#[test]
fn a_folder_made_a_link_while_a_tree_given_a_memory_lists_it_lets_nothing_be_read_through_it() {
    let outside = Folder::fresh(room(), "memory-times-listed-outside");
    std::fs::create_dir_all(outside.path().join("sub")).unwrap();
    std::fs::write(outside.path().join("sub/b.py"), "b = 'from outside'\n").unwrap();
    let folder = checkout(room(), "memory-times-listed", &shape());
    let memory = kept(&folder, LATER).unwrap();
    std::fs::write(folder.path().join("pkg/sub/new.py"), "new = 1\n").unwrap();
    let path = TreePath::new("pkg/sub/b.py").unwrap();
    let tree = working(&folder).unwrap();
    tree.recall(&memory, LATER);
    std::fs::remove_dir_all(folder.path().join("pkg/sub")).unwrap();
    symlink(outside.path().join("sub"), folder.path().join("pkg/sub")).unwrap();

    let _ = tree.entries().unwrap();
    let bytes = tree.bytes(&path);

    assert_eq!(bytes, Err(TreeError::NoSuchFile { path }));
}

/// A remembered folder closed to its owner after a memory was kept is refused as a tree given no memory refuses it.
///
/// Scenario: on a fresh checkout of the shape, whose memory is kept, `pkg/sub` is set to a mode that refuses its owner; a tree given the memory and a tree given none are listed; the mode is given back.
///
/// Expected behavior:
/// - both refuse the listing, with the same refusal.
#[test]
fn a_folder_closed_is_refused_as_a_tree_given_no_memory_refuses_it() {
    let folder = checkout(room(), "memory-times-closed", &shape());
    let memory = kept(&folder, LATER).unwrap();
    let sub = folder.path().join("pkg/sub");
    let locked = Locked::at(&sub, 0o000).unwrap();

    let listed = listings(&folder, &memory, LATER).unwrap();

    drop(locked);
    assert!(listed.recalled.is_err());
    assert_eq!(listed.recalled, listed.fresh);
}

/// A folder taken from a memory is not read: what the memory says it lists is listed.
///
/// Scenario: on a fresh checkout of the shape, the memory is kept and forged so that `pkg` is said to list `q.py` in place of `a.py`; a tree given it is listed.
///
/// Expected behavior:
/// - the tree lists `pkg/q.py` and not `pkg/a.py`: the folder `pkg`, whose stamp is the one kept, was taken from the memory and not read.
#[test]
fn a_folder_taken_from_a_memory_is_not_read() {
    let folder = checkout(room(), "memory-times-forged", &shape());
    let memory = forged(&kept(&folder, LATER).unwrap()).unwrap();

    let tree = working(&folder).unwrap();
    tree.recall(&memory, LATER);
    let listed = paths(&tree.entries().unwrap());

    assert!(listed.contains(&b"pkg/q.py".to_vec()));
    assert!(!listed.contains(&b"pkg/a.py".to_vec()));
}
