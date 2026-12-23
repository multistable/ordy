// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file of a working tree holds whose line ends `git` wrote anew as it checked it out, held to what `git diff` says of it (1.81 of `docs/spec/graph.md`).

use std::path::Path;

use ordy_tree_git::Repository;
use ports::{Changes, Tree, TreePath};
use ports_suite::tree::{Folder, Prepared};

use super::asked::{changed, changed_by_git, write};
use crate::git::{checkout, git, states};
use crate::room::room;

/// Returns a clean checkout named `name` of `data.csv` and `run.sh`, of `image.bin`, which holds a zero byte, and of `dos.txt`, which the commit holds with CRLF; with a `.gitattributes` of `attributes`.
fn text_and_binary(name: &str, attributes: &str) -> Folder {
    let prepared = Prepared::new()
        .file(".gitattributes", attributes)
        .file("data.csv", "a,b\n1,2\n")
        .file("dos.txt", "one\r\ntwo\r\n")
        .file("image.bin", "\0a\nb\n")
        .file("run.sh", "exit 0\n");
    checkout(room(), name, &prepared)
}

/// Takes each of `names` away from the checkout at `top` and has `git` write it again.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn written_again(home: &Path, top: &Path, names: &[&str]) {
    for name in names {
        std::fs::remove_file(top.join(name)).expect("the file is removed");
    }
    let _ = git(home, top, &["checkout", "--quiet", "--", "."]);
}

/// Returns the bytes of the file `name` of the folder `top`.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn read(top: &Path, name: &str) -> Vec<u8> {
    std::fs::read(top.join(name)).expect("the file is read")
}

/// Returns the bytes that the working tree at `top` gives for the file `name`.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn given(top: &Path, name: &str) -> Vec<u8> {
    let opened = Repository::open(top).expect("the folder is a repository");
    let tree = opened.working_tree().expect("it has a working tree");
    let path = TreePath::new(name).expect("the path is a path");
    tree.bytes(&path).expect("the file is given")
}

/// Returns the change of each of `names` and of nothing else.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn only(names: &[&str]) -> Changes {
    let path = |name: &&str| TreePath::new(*name).expect("the path is a path");
    Changes {
        changed: names.iter().map(path).collect(),
        ..Changes::default()
    }
}

/// A file that `git` wrote into the working tree with other line ends than its commit holds is no change, whether a setting or an attribute asked for it, and an edit of one is, as `git diff` says of each.
///
/// Scenario: `git` writes `data.csv` and `run.sh` of two checkouts again, of one whose configuration sets `core.autocrlf` and of one whose `.gitattributes` says `eol=crlf` of every file that `git` takes for text; then a line of the first's `data.csv` is edited beside its CRLF, and a line end of its `image.bin`, which holds a zero byte, becomes a CRLF.
///
/// Expected behavior:
/// - `git` writes `data.csv` with CRLF in each, and `image.bin` as the commit holds it;
/// - the tree gives `data.csv` with LF, as the commit holds it;
/// - nothing is changed in either, as `git diff` says;
/// - then `data.csv` and `image.bin` alone are, as `git diff` says.
#[test]
fn a_file_that_git_wrote_with_other_line_ends_is_no_change_and_an_edit_of_one_is() {
    let set = text_and_binary("ends-set", "");
    states(set.path(), "[core]\n\tautocrlf = true\n");
    let attributed = text_and_binary("ends-attributed", "* text=auto eol=crlf\n");
    for folder in [&set, &attributed] {
        let (home, top) = (folder.home(), folder.path());

        written_again(home, top, &["data.csv", "run.sh"]);

        assert_eq!(read(top, "data.csv"), b"a,b\r\n1,2\r\n");
        assert_eq!(read(top, "image.bin"), b"\0a\nb\n");
        assert_eq!(given(top, "data.csv"), b"a,b\n1,2\n");
        assert_eq!(changed(top), Changes::default());
        assert_eq!(changed_by_git(home, top), []);
    }

    let (home, top) = (set.home(), set.path());
    write(top, "data.csv", "a,b\r\n1,3\r\n");
    write(top, "image.bin", "\0a\r\nb\n");

    let edited = only(&["data.csv", "image.bin"]);
    assert_eq!(changed(top), edited);
    assert_eq!(changed_by_git(home, top), edited.changed);
}

/// No setting and no attribute of `git` is read for it: a file whose LF an edit wrote as CRLF, and nothing else, holds what the index records until `git` records the edit, though `git`, told of neither, lists it; and a file whose recorded CRLF became LF, which `git` never writes, is changed.
///
/// Scenario: a checkout that states `core.autocrlf` to be false and has no attribute, in which `run.sh` is written with CRLF, `dos.txt`, which the commit holds with CRLF, with LF, and `new.txt`, which no commit holds, with CRLF; and then `run.sh` is added to the index.
///
/// Expected behavior:
/// - `dos.txt` alone is changed at first and `new.txt` added, where `git diff` names `run.sh` too;
/// - `run.sh` is changed as well once the index holds it with CRLF, as `git diff` says;
/// - the file that no commit holds is given as it stands on disk.
#[test]
fn an_edit_of_line_ends_alone_is_seen_once_git_records_it_whatever_git_is_told() {
    let folder = text_and_binary("ends-untold", "");
    let (home, top) = (folder.home(), folder.path());
    write(top, "run.sh", "exit 0\r\n");
    write(top, "dos.txt", "one\ntwo\n");
    write(top, "new.txt", "new\r\n");
    let with_new = |names: &[&str]| Changes {
        added: only(&["new.txt"]).changed,
        ..only(names)
    };

    let edited = (changed(top), changed_by_git(home, top));
    let _ = git(home, top, &["add", "run.sh"]);
    let recorded = (changed(top), changed_by_git(home, top));

    let both = with_new(&["dos.txt", "run.sh"]);
    assert_eq!(edited, (with_new(&["dos.txt"]), both.changed.clone()));
    assert_eq!(recorded, (both.clone(), both.changed));
    assert_eq!(given(top, "new.txt"), b"new\r\n");
}

/// A submodule whose files `git` wrote with other line ends than its commit holds is unmoved, and one with an edit beside them is not.
///
/// Scenario: a checkout whose submodule `sub` holds `inside.py`, which is written with CRLF there; and then with a line more.
///
/// Expected behavior:
/// - nothing is changed at first, and then `sub` alone is.
#[test]
fn a_submodule_whose_files_differ_by_their_line_ends_alone_is_unmoved() {
    let prepared = Prepared::new().file("a.txt", "a\n").nested("sub");
    let folder = checkout(room(), "ends-submodule", &prepared);
    let (top, sub) = (folder.path(), folder.path().join("sub"));

    write(&sub, "inside.py", "inside = 'the nested tree'\r\n");
    let turned = changed(top);
    write(&sub, "inside.py", "inside = 'the nested tree'\r\nx = 1\r\n");
    let edited = changed(top);

    assert_eq!((turned, edited), (Changes::default(), only(&["sub"])));
}
