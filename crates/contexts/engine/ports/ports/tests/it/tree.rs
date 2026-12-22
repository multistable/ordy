// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a tree, and of the revisions that give one, held
//! to the suite of the tree.

use std::path::Path;

use ordy_ports::{
    LeftOut, MemoryFolders, MemoryRevisions, MemoryTree, NotThrough, Revision, Revisions as _,
    Tree, TreeError, TreePath, WorkingTrees as _,
};
use ports_suite::tree::{
    Prepared, assert_follows_bytes, assert_gives, assert_gives_bytes_to_threads,
    assert_history_holds_from, assert_holds, assert_holds_from, assert_is_cut, assert_knows_no,
    assert_names_one_revision, assert_reads_links_through, assert_refuses, assert_refuses_folders,
    assert_refuses_past_the_limit, assert_stands_at, assert_tells, assert_tokens_as_asked,
};

/// Returns the in-memory form of `prepared`, at the fixed revision `id`.
fn held(prepared: &Prepared, id: &str) -> Result<MemoryTree, TreeError> {
    prepared.in_memory(Revision::Fixed(id.to_owned()))
}

/// Returns a history in memory that holds the suite's base as the revision `r1` under the names `main` and `v1`, and its head as `r2` under `next`.
fn history() -> Result<MemoryRevisions, TreeError> {
    let base = held(&Prepared::base(), "r1")?;
    Ok(MemoryRevisions::new()
        .with("main", base.clone())
        .with("v1", base)
        .with("next", held(&Prepared::head(), "r2")?))
}

/// The in-memory form holds what it was given, in the order of the paths.
///
/// Scenario: the suite's base, eighteen files, three links and two nested trees, stands in memory at the fixed revision `r1`.
///
/// Expected behavior:
/// - the tree says that it is the fixed revision `r1`;
/// - the entries stand in the order of their paths, byte by byte, each path once;
/// - the entries are exactly the prepared paths, a file, a link with its target or a nested tree as each was placed;
/// - the bytes of each file are the prepared bytes;
/// - the tokens, asked together, are one for each file, and two files carry equal tokens exactly where their bytes are equal.
#[test]
fn the_in_memory_form_holds_what_it_was_given_in_the_order_of_the_paths() {
    let prepared = Prepared::base();

    let tree = held(&prepared, "r1").expect("a prepared tree stands in memory");

    assert_eq!(tree.revision(), Revision::Fixed("r1".to_owned()));
    assert_holds(&tree, &prepared);
}

/// The in-memory form lists its links so that its listing, read through them, is the reading written out for the suite's tree of links.
///
/// Scenario: the suite's tree of links, six files, a nested tree and thirty-one links, one of each kind that a reading through links meets and one for each way in which an adapter may give a target otherwise than the link holds it, stands in memory at the fixed revision `r1`.
///
/// Expected behavior:
/// - the tree lists nothing beneath a link, and each link with its prepared target, byte for byte;
/// - its listing is a tree's, and read through its links it is the reading written out: each file with the path of the file whose bytes it holds, the nested tree, each link left out with why, and not cut at the bound;
/// - it gives the prepared bytes at the path of the file whose bytes each file holds.
#[test]
fn the_in_memory_form_lists_its_links_so_that_they_are_read_through_to_the_reading_written_out() {
    let prepared = Prepared::linked();

    let tree = held(&prepared, "r1");

    let tree = tree.expect("a prepared tree stands in memory");
    assert_reads_links_through(&tree, &prepared, &Prepared::linked_read_through());
}

/// The in-memory form gives a target that no link on a disk holds as it was put: one with a NUL byte, and an empty one.
///
/// Scenario: the suite's tree of links stands in memory with two links more, whose targets no link on a disk holds, though a checkout that holds each link as a plain file holds both, and which the suite's tree on a disk is not given: `links/nul.py`, whose target is `../lib/core.py`, a NUL byte and `junk`, and `links/empty`, whose target is empty. The reading written out for the suite's tree is given the two, each left out as leading to nothing: a NUL byte is a byte of a name, and the tree holds no name `core.py` with one; and an empty target leads to nothing.
///
/// Expected behavior:
/// - the tree lists nothing beneath a link, and each link with its target as it was put, byte for byte, the NUL byte and what follows it among them, and the empty one;
/// - its listing is a tree's, and read through its links it is the reading written out with the two links left out, each as leading to nothing;
/// - it gives the prepared bytes at the path of the file whose bytes each file holds.
#[test]
fn the_in_memory_form_gives_a_target_that_no_link_on_a_disk_holds_as_it_was_put() {
    let prepared = Prepared::linked()
        .link("links/nul.py", b"../lib/core.py\0junk")
        .link("links/empty", b"");
    let mut expected = Prepared::linked_read_through();
    for at in ["links/nul.py", "links/empty"] {
        expected.left_out.push(LeftOut {
            path: TreePath::new(at).expect("the path names a place inside a tree"),
            why: NotThrough::Nothing,
        });
    }
    expected.left_out.sort();

    let tree = held(&prepared, "r1");

    let tree = tree.expect("a prepared tree stands in memory");
    assert_reads_links_through(&tree, &prepared, &expected);
}

/// The in-memory form gives its tokens as they are asked.
///
/// Scenario: the suite's base stands in memory, and its tokens are asked last path first, the first file once more, and then for a file and two paths that it does not hold.
///
/// Expected behavior:
/// - the prepared tree holds two files or more;
/// - the tree gives one token for each path asked, the path asked twice answered twice;
/// - the tokens stand in the order asked;
/// - the refusal is for the first path asked that is no file;
/// - asked for the link `links/escape` and then for `no/such/file.py`, and for it and then for a file, the tree refuses the link as not a file.
#[test]
fn the_in_memory_form_gives_its_tokens_as_they_are_asked() {
    let prepared = Prepared::base();

    let tree = held(&prepared, "r1").expect("a prepared tree stands in memory");

    assert_tokens_as_asked(&tree, &prepared);
}

/// The in-memory form gives its files' bytes to several threads at once.
///
/// Scenario: the suite's base stands in memory, and four threads that start together each ask once for the bytes of every file, from a file of its own on in the order of the paths.
///
/// Expected behavior:
/// - the prepared tree holds two files or more;
/// - each thread is given each file's bytes as the base holds them.
#[test]
fn the_in_memory_form_gives_its_files_bytes_to_several_threads_at_once() {
    let prepared = Prepared::base();

    let tree = held(&prepared, "r1").expect("a prepared tree stands in memory");

    assert_gives_bytes_to_threads(&tree, &prepared);
}

/// The in-memory form refuses what is no file of it.
///
/// Scenario: the suite's base stands in memory, and what is no file of it is asked.
///
/// Expected behavior:
/// - the bytes of each of these, its token asked alone and its token asked after a file, before one, among every file and after every file are refused as no such file: `no/such/file.py`, each folder, of what a disk would reach through the link `links/folder`, of `inside.py` beneath each file, link and nested tree, of each prepared path spelled in the other case or with its `é` decomposed, and of each prepared file's path as a system that reads names otherwise would take it;
/// - asked in the same six ways, each link and each nested tree is refused as not a file.
#[test]
fn the_in_memory_form_refuses_what_is_no_file_of_it() {
    let prepared = Prepared::base();

    let tree = held(&prepared, "r1").expect("a prepared tree stands in memory");

    assert_refuses(&tree, &prepared);
}

/// The in-memory form tells what changed by the plain comparison.
///
/// Scenario: the suite's base and head stand in memory, and the head is asked what changed since the base.
///
/// Expected behavior:
/// - what changed is exactly the suite's plain answer: seven paths added, six removed, three changed, and `pkg/before.py` moved whole to `pkg/sub/after.py`;
/// - with no move, it is what the plain comparison of the two trees gives with no move;
/// - nothing changed from the head to itself.
#[test]
fn the_in_memory_form_tells_what_changed_by_the_plain_comparison() {
    let base = held(&Prepared::base(), "r1").expect("a prepared tree stands in memory");
    let head = held(&Prepared::head(), "r2").expect("a prepared tree stands in memory");
    let expected = Prepared::plainly_changed().expect("the suite's paths are paths");

    assert_tells(&base, &head, &expected);
}

/// The tokens of the in-memory form follow the bytes from one tree to another.
///
/// Scenario: the suite's base and head stand in memory, and the token of each file that both hold is compared.
///
/// Expected behavior:
/// - of the paths that both hold as files, some carry the same bytes in both and some other bytes;
/// - each such path carries the same token in both trees exactly where its bytes are the same.
#[test]
fn the_tokens_of_the_in_memory_form_follow_the_bytes() {
    let base = held(&Prepared::base(), "r1").expect("a prepared tree stands in memory");
    let head = held(&Prepared::head(), "r2").expect("a prepared tree stands in memory");

    assert_follows_bytes(&base, &head);
}

/// A whole history in memory gives each tree under its revision's own id, and refuses a name that it does not hold.
///
/// Scenario: a whole history in memory holds the suite's base as the revision `r1` under `main` and `v1`, and its head as `r2` under `next`; it is asked for those names and for `nope`.
///
/// Expected behavior:
/// - two names of one revision are asked;
/// - the tree at each of the three names is a fixed revision;
/// - `main` and `v1` give one id, list the same entries and give the same bytes;
/// - `next` gives another id;
/// - `main` gives the suite's base, and `next` its head, each tree holding what was prepared;
/// - `nope` is refused as no such revision, with the name that was asked.
#[test]
fn a_whole_history_in_memory_gives_each_tree_under_its_revision_s_own_id() {
    let whole = history().expect("the prepared trees stand in memory");

    assert_names_one_revision(&whole, &["main", "v1"], "next");
    assert_gives(&whole, "main", &Prepared::base());
    assert_gives(&whole, "next", &Prepared::head());
    assert_knows_no(&whole, "nope");
}

/// A cut history in memory gives what it holds, and refuses any other name as a shallow clone does.
///
/// Scenario: the same history, cut, is asked for `main`, which it holds, and for `main~5`, which it does not.
///
/// Expected behavior:
/// - `main` is given;
/// - `main~5` is refused as a cut history refuses, with the name that was asked;
/// - two names of one revision are asked, each tree is a fixed revision, `main` and `v1` give one id and list the same entries, and `next` another id.
#[test]
fn a_cut_history_in_memory_gives_what_it_holds_and_refuses_any_other_name_as_a_shallow_clone_does()
{
    let cut = history().expect("the prepared trees stand in memory").cut();

    assert_is_cut(&cut, "main", "main~5");
    assert_names_one_revision(&cut, &["main", "v1"], "next");
}

/// A name moved to another revision gives that revision's id.
///
/// Scenario: in the same whole history, the name `main` is given the head, the revision `r2`, in place of the base; the ids of `main` and `next`, now two names of one revision, and of `v1`, which still names the base, are asked.
///
/// Expected behavior:
/// - two names of one revision are asked, and each tree is a fixed revision;
/// - `main` and `next` give one id, list the same entries and give the same bytes;
/// - `v1` gives another id;
/// - `main` says the id `r2`, and no longer `r1`, which it said before it was moved.
#[test]
fn a_name_moved_to_another_revision_gives_that_revision_s_id() {
    let head = held(&Prepared::head(), "r2").expect("a prepared tree stands in memory");
    let whole = history().expect("the prepared trees stand in memory");
    let before = whole.tree("main").map(|tree| tree.revision());

    let moved = whole.with("main", head);

    assert_names_one_revision(&moved, &["main", "next"], "v1");
    let after = moved.tree("main").map(|tree| tree.revision());
    assert_eq!(
        (before, after),
        (
            Ok(Revision::Fixed("r1".to_owned())),
            Ok(Revision::Fixed("r2".to_owned()))
        )
    );
}

/// The in-memory form holds a name that is not UTF-8, by its bytes.
///
/// Scenario: a prepared tree of two files, `a.py` and one whose name is `pkg/caf`, the byte `0xE9` and `.py`, a name in Latin-1, stands in memory.
///
/// Expected behavior:
/// - the entries stand in the order of their paths and are the two prepared files, the second named by the same bytes;
/// - the bytes of each are the prepared bytes, and their tokens differ, as their bytes do.
#[test]
fn the_in_memory_form_holds_a_name_that_is_not_utf_8_by_its_bytes() {
    let prepared = Prepared::new()
        .file("a.py", "a = 1\n")
        .file(b"pkg/caf\xe9.py", "accent = True\n");

    let tree = held(&prepared, "r1").expect("a prepared tree stands in memory");

    assert_holds(&tree, &prepared);
}

/// A disk in memory gives the working tree at a folder, and refuses what is no folder that it can read.
///
/// Scenario: a disk in memory holds the suite's head, made as the fixed revision `r2`, at the folder `/srv/code`, and in its history as `HEAD`; a file at `/srv/code/README.md`; and a folder `/srv/locked` that cannot be read. The working trees at those three places, at `/srv/absent` and beneath the file are asked, and the working tree and the history that hold `/srv/code` and `/srv/code/pkg/sub`.
///
/// Expected behavior:
/// - the tree at `/srv/code` is given, says that it is the working tree, and holds what the suite's head holds;
/// - the same tree holds `/srv/code`, with an empty path from the top, and `/srv/code/pkg/sub`, with `pkg/sub`;
/// - the same history holds both, with the same paths, and gives at `HEAD` what the suite's head holds;
/// - `/srv/absent` is refused as no such folder, with the folder asked;
/// - `/srv/code/README.md` is refused as not a folder, with the folder asked;
/// - `/srv/code/README.md/beneath` is refused as no such folder, with the folder asked;
/// - `/srv/locked` is refused as unreadable.
#[test]
fn a_disk_in_memory_gives_the_working_tree_at_a_folder_and_refuses_what_is_no_folder_that_it_can_read()
 {
    let head = held(&Prepared::head(), "r2").expect("a prepared tree stands in memory");
    let disk = MemoryFolders::new()
        .with("/srv/code", head.clone())
        .with_history("/srv/code", MemoryRevisions::new().with("HEAD", head))
        .with_file("/srv/code/README.md")
        .with_unreadable("/srv/locked");

    assert_stands_at(&disk, Path::new("/srv/code"), &Prepared::head());
    assert_holds_from(&disk, Path::new("/srv/code"), "pkg/sub", &Prepared::head());
    assert_history_holds_from(
        &disk,
        (Path::new("/srv/code"), "pkg/sub"),
        "HEAD",
        &Prepared::head(),
    );
    assert_refuses_folders(
        &disk,
        Path::new("/srv/absent"),
        Path::new("/srv/code/README.md"),
        Path::new("/srv/locked"),
    );
}

/// A disk in memory, which takes a name of any length, refuses a long name where nothing stands as no such folder, as the suite's check of the limit asks of a disk with no limit.
///
/// Scenario: a disk in memory holds a file at `/srv/code/README.md`, and the suite's check of the limit is asked in `/srv`, as of a disk that takes every name.
///
/// Expected behavior:
/// - a name of 300 letters and a name of 400 bytes are each refused as no such folder, with the folder asked.
#[test]
fn a_disk_in_memory_refuses_a_long_name_where_nothing_stands_as_no_such_folder() {
    let disk = MemoryFolders::new().with_file("/srv/code/README.md");

    assert_refuses_past_the_limit(&disk, Path::new("/srv"), &|_| false);
}

/// A disk in memory names a folder that it refuses as the tree writes a path, a backslash as two and a byte that is no UTF-8 as `\x` and two hexadecimal digits, as the suite asks of every adapter.
///
/// Scenario: a disk in memory holds a file at `/srv/a\file` and a folder `/srv/a\locked` that cannot be read. The suite asks its refusals at `/srv/a\absent`, at the file and at the locked folder; then the working tree is asked at the bytes of `/srv/odd` and then `0xff`, where nothing stands.
///
/// Expected behavior:
/// - the suite's checks of the refusals pass, each folder named with its backslash as two;
/// - the folder of bytes is refused as no such folder, named `/srv/odd\xff`.
#[cfg(unix)]
#[test]
fn a_disk_in_memory_names_a_folder_that_it_refuses_as_the_tree_writes_a_path() {
    use std::os::unix::ffi::OsStrExt as _;
    let disk = MemoryFolders::new()
        .with_file("/srv/a\\file")
        .with_unreadable("/srv/a\\locked");
    let odd = Path::new(std::ffi::OsStr::from_bytes(b"/srv/odd\xff"));

    assert_refuses_folders(
        &disk,
        Path::new("/srv/a\\absent"),
        Path::new("/srv/a\\file"),
        Path::new("/srv/a\\locked"),
    );
    assert_eq!(
        disk.working_tree(odd).map(|tree| tree.revision()),
        Err(TreeError::NoSuchFolder {
            folder: "/srv/odd\\xff".to_owned()
        })
    );
}
