// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each change at a looked-at file's path after the listing: its bytes, the
//! file replaced, removed, made a folder, a pipe or a link, moved with a link
//! put in its place, a folder above it made a link, and the top moved.

use std::os::unix::fs::symlink;
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use ports::{Stamp, Tree, TreeError, TreePath};
use ports_suite::tree::{Folder, Prepared};

use crate::git::checkout;
use crate::room::{room, working};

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
    let path = |text: &str| TreePath::new(text).expect("the path is a path");
    let folder = checkout(room(), "looked-changed-since", &Prepared::head());
    let outside = Folder::fresh(room(), "looked-changed-since-outside");
    std::fs::create_dir_all(outside.path()).expect("the folder is made");
    std::fs::write(outside.path().join("o.py"), "from outside\n").expect("the file is written");
    let top = folder.path();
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

/// A looked-at file moved with a link to it put in its place, its bytes and their time held, is not a file.
///
/// Scenario: on a clean checkout of the suite's head, a working tree is listed; then `pkg/kept.py` is moved to `pkg/kept_away.py`, its bytes and the time of their change as they were, and a link to it is put at `pkg/kept.py`. The same tree is asked for the bytes of `pkg/kept.py`.
///
/// Expected behavior:
/// - the moved file's size and time of its bytes are the ones it had, and the time of its record moved;
/// - the bytes are refused as not a file, and never read through the link.
#[test]
fn a_looked_at_file_moved_with_a_link_in_its_place_and_its_bytes_held_is_not_a_file() {
    let path = |text: &str| TreePath::new(text).expect("the path is a path");
    let folder = checkout(room(), "looked-moved-held", &Prepared::head());
    let top = folder.path();
    let tree = working(&folder).expect("the repository has a working tree");
    let _ = tree.entries().expect("the tree lists its entries");
    let before = tree
        .stamp(&path("pkg/kept.py"))
        .expect("the file has a stamp");
    std::fs::rename(top.join("pkg/kept.py"), top.join("pkg/kept_away.py"))
        .expect("the file is moved");
    symlink("kept_away.py", top.join("pkg/kept.py")).expect("the link is made");

    let read = tree.bytes(&path("pkg/kept.py"));

    let after = std::fs::symlink_metadata(top.join("pkg/kept_away.py")).expect("the file stands");
    let after = Stamp::of(&after);
    assert_eq!(
        (after.size, after.modified, after.record),
        (before.size, before.modified, before.record)
    );
    assert_ne!(after.changed, before.changed);
    assert_eq!(
        read,
        Err(TreeError::NotAFile {
            path: path("pkg/kept.py")
        })
    );
}

/// A pipe put at a looked-at file's path is no file, and the read answers at once.
///
/// Scenario: on a clean checkout of the suite's head, a working tree is listed; then `pkg/kept.py` is replaced by a named pipe that no program writes to, and the same tree is asked for its bytes on a thread of its own, waited on for ten seconds at most.
///
/// Expected behavior:
/// - the answer comes within the wait, and refuses the path as no such file.
#[test]
fn a_pipe_put_at_a_looked_at_file_s_path_is_no_file_and_the_read_answers_at_once() {
    let path = |text: &str| TreePath::new(text).expect("the path is a path");
    let folder = checkout(room(), "looked-pipe", &Prepared::head());
    let top = folder.path().to_path_buf();
    let tree = working(&folder).expect("the repository has a working tree");
    let _ = tree.entries().expect("the tree lists its entries");
    std::fs::remove_file(top.join("pkg/kept.py")).expect("the file is removed");
    let made = Command::new("mkfifo").arg(top.join("pkg/kept.py")).status();
    assert!(
        made.is_ok_and(|status| status.success()),
        "the pipe is made"
    );

    let (sent, answer) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sent.send(tree.bytes(&path("pkg/kept.py")));
    });
    let read = answer.recv_timeout(Duration::from_secs(10));

    assert_eq!(
        read,
        Ok(Err(TreeError::NoSuchFile {
            path: path("pkg/kept.py")
        }))
    );
}

/// A folder above a looked-at file, moved and a link to it put in its place, is passed no longer, though it leads to that same file.
///
/// Scenario: on a clean checkout of the suite's head, a working tree is listed; then the folder `pkg/sub` is moved to `pkg/sub_away`, which changes no file in it, and a link to it is put at `pkg/sub`. The same tree, and a second tree made after that, are each asked for the bytes of `pkg/sub/after.py`.
///
/// Expected behavior:
/// - each refuses the path as no such file: nothing is read through a link, even one that leads to the file that the listing saw, unchanged.
#[test]
fn a_folder_above_a_looked_at_file_moved_and_linked_in_its_place_is_passed_no_longer() {
    let path = |text: &str| TreePath::new(text).expect("the path is a path");
    let folder = checkout(room(), "looked-folder-moved", &Prepared::head());
    let top = folder.path();
    let after = path("pkg/sub/after.py");
    let first = working(&folder).expect("the repository has a working tree");
    let _ = first.entries().expect("the tree lists its entries");
    std::fs::rename(top.join("pkg/sub"), top.join("pkg/sub_away")).expect("the folder is moved");
    symlink("sub_away", top.join("pkg/sub")).expect("the link is made");

    let read = first.bytes(&after);
    let second = working(&folder).expect("the repository has a working tree");
    let _ = second.entries().expect("the tree lists its entries");

    let refused = Err(TreeError::NoSuchFile {
        path: after.clone(),
    });
    assert_eq!(read, refused);
    assert_eq!(second.bytes(&after), refused);
}

/// A looked-at file is read beneath the top that the tree was made at, wherever that top went since.
///
/// Scenario: on a clean checkout of the suite's head, a working tree is listed; then the checkout's folder is moved into its home, and a folder is made where it stood that holds `pkg/kept.py` with other bytes. The same tree is asked for the bytes of `pkg/kept.py`.
///
/// Expected behavior:
/// - the bytes are the head's, of the file that the listing looked at, read beneath the top's handle and checked by that handle's stamp, and not those of the file that stands at the top's old path now.
#[test]
fn a_looked_at_file_is_read_beneath_the_top_that_the_tree_was_made_at_wherever_it_went() {
    let path = |text: &str| TreePath::new(text).expect("the path is a path");
    let folder = checkout(room(), "looked-top-moved", &Prepared::head());
    let top = folder.path();
    let tree = working(&folder).expect("the repository has a working tree");
    let _ = tree.entries().expect("the tree lists its entries");
    std::fs::rename(top, folder.home().join("moved")).expect("the top is moved");
    std::fs::create_dir_all(top.join("pkg")).expect("the folder is made");
    std::fs::write(top.join("pkg/kept.py"), "where the top stood\n").expect("the file is written");

    let read = tree.bytes(&path("pkg/kept.py"));

    assert_eq!(read, Ok(b"import os\n".to_vec()));
}
