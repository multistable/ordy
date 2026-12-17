// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the bound on what links add to a tree, in paths and in bytes, against 1.59 to 1.65 of `docs/spec/graph.md`.

use super::{file, left, left_out, link, read};
use crate::written::{Entry, NotThrough, Through};

/// Returns how many files of `read` stand at a path that opens with
/// `prefix`.
pub(super) fn under(read: &Through, prefix: &[u8]) -> usize {
    let beneath = |(path, _): &&(Vec<u8>, Vec<u8>)| path.starts_with(prefix);
    read.files.iter().filter(beneath).count()
}

/// Returns the entries of `count` files in the folder `folder`.
pub(super) fn folder_of(folder: &str, count: usize) -> Vec<Entry> {
    let named = |number: usize| file(&format!("{folder}/f{number:05}.py"));
    (0..count).map(named).collect()
}

/// Links add as many paths as the bound and no more, and every link to a folder after the first one past it is left out too.
///
/// Scenario: a tree lists 5,008 entries, so that its bound is 10,000: a folder `big` of 5,000 files; a folder `one` of one file; and seven links at the top, `a` and `b` to `big`, `c` and `e` to `one`, `d.py` to `one/f00000.py`, `g` to `absent`, and `side/up` to `..`. In the order of their paths, `a` and `b` add 5,000 paths each.
///
/// Expected behavior:
/// - `a` and `b` are read through: 10,000 paths stand under them;
/// - `c`, whose one path would be the 10,001st, is left out as past the bound, and so is `e`, after it;
/// - `d.py`, a link to a file, is read through all the same, `g` is left out as leading to nothing and `side/up` as a loop;
/// - the reading is cut at the bound.
#[test]
fn links_add_as_many_paths_as_the_bound_and_each_link_to_a_folder_from_the_first_past_it_is_left_out()
 {
    let mut tree = folder_of("big", 5_000);
    tree.extend(folder_of("one", 1));
    tree.extend([
        link("a", "big"),
        link("b", "big"),
        link("c", "one"),
        link("d.py", "one/f00000.py"),
        link("e", "one"),
        link("g", "absent"),
        link("side/up", ".."),
    ]);

    let read = read(&tree);

    let under = |link: &[u8]| {
        let beneath = |(path, _): &&(Vec<u8>, Vec<u8>)| path.starts_with(link);
        read.files.iter().filter(beneath).count()
    };
    assert_eq!((under(b"a/"), under(b"b/")), (5_000, 5_000));
    assert_eq!(
        read.left_out,
        left(&[
            ("c", NotThrough::Bound),
            ("e", NotThrough::Bound),
            ("g", NotThrough::Nothing),
            ("side/up", NotThrough::Loop),
        ])
    );
    assert_eq!(under(b"d.py"), 1);
    assert!(read.cut);
}

/// A link to a folder that stands after one past the bound is left out as past the bound too, though what it would add fits.
///
/// Scenario: a tree holds a folder `big` of 6,000 files, a folder `one` of one file, and the links `m` and `n` to `big` and `o` to `one`: the bound is 10,000. `m` adds 6,000 paths; `n` would bring them to 12,000; `o` would add one path to the 6,000.
///
/// Expected behavior:
/// - `m` is read through, and `n` is left out as past the bound;
/// - `o`, after `n` in the order of the paths, is left out as past the bound too, and no file stands under it;
/// - the reading is cut at the bound.
#[test]
fn a_link_to_a_folder_after_one_past_the_bound_is_left_out_though_it_would_fit() {
    let mut tree = folder_of("big", 6_000);
    tree.extend(folder_of("one", 1));
    tree.extend([link("m", "big"), link("n", "big"), link("o", "one")]);

    let read = read(&tree);

    let under = |link: &[u8]| {
        let beneath = |(path, _): &&(Vec<u8>, Vec<u8>)| path.starts_with(link);
        read.files.iter().filter(beneath).count()
    };
    assert_eq!((under(b"m/"), under(b"n/")), (6_000, 0));
    assert_eq!(
        read.left_out,
        left(&[("n", NotThrough::Bound), ("o", NotThrough::Bound)])
    );
    assert_eq!(under(b"o/"), 0);
    assert!(read.cut);
}

/// The bound is the number of the tree's entries where that is more than 10,000.
///
/// Scenario: the members are two trees, each a folder `big` of files and the link `a` to it: one of 10,001 files, 10,002 entries in all, and one of 10,002 files beside a second link, `b`, to `big`, 10,004 entries in all.
///
/// Expected behavior:
/// - in the first, `a` adds 10,001 paths, which the bound of 10,002 holds, and the reading is not cut at the bound;
/// - in the second, `a` adds 10,002 paths, and `b`, which would bring them to 20,004, is left out as past the bound of 10,004.
#[test]
fn the_bound_is_the_number_of_the_tree_s_entries_where_that_is_more_than_10_000() {
    let mut first = folder_of("big", 10_001);
    first.push(link("a", "big"));
    let mut second = folder_of("big", 10_002);
    second.extend([link("a", "big"), link("b", "big")]);

    let (first, second) = (read(&first), read(&second));

    assert_eq!(
        (first.files.len(), left_out(&first), first.cut),
        (20_002, Vec::new(), false)
    );
    assert_eq!(second.files.len(), 20_004);
    assert_eq!(second.left_out, left(&[("b", NotThrough::Bound)]));
    assert!(second.cut);
}

/// A link that is read through under another counts as one path of what that one adds, with what stands under it.
///
/// Scenario: the members are two trees, each with a folder `far` of files, a folder `near` that holds the link `near/n` to `../far` and nothing else, and the links `a`, `b` and `c` to `near`: in one `far` holds 3,332 files, in the other 3,333, so that the bound is 10,000 in both. Under each of the three stand the link `n` and what it gives.
///
/// Expected behavior:
/// - with 3,332 files, each of the three adds 3,333 paths, 9,999 in all, and is read through: 3,332 files stand under `c/n`; and `near/n`, after them, is left out as past the bound;
/// - with 3,333 files, each adds 3,334, and `c`, with which they would be 10,002, is left out as past the bound, nothing standing under it, and so is `near/n`, after it.
#[test]
fn a_link_read_through_under_another_counts_as_one_path_with_what_stands_under_it() {
    let tree = |files: usize| {
        let mut tree = folder_of("far", files);
        tree.push(link("near/n", "../far"));
        tree.extend(["a", "b", "c"].map(|at| link(at, "near")));
        read(&tree)
    };

    let (fits, passes) = (tree(3_332), tree(3_333));

    let under = |read: &crate::written::Through, link: &[u8]| {
        let beneath = |(path, _): &&(Vec<u8>, Vec<u8>)| path.starts_with(link);
        read.files.iter().filter(beneath).count()
    };
    assert_eq!(under(&fits, b"c/n/"), 3_332);
    assert_eq!(fits.left_out, left(&[("near/n", NotThrough::Bound)]));
    assert_eq!((under(&passes, b"b/n/"), under(&passes, b"c/")), (3_333, 0));
    assert_eq!(
        passes.left_out,
        left(&[("c", NotThrough::Bound), ("near/n", NotThrough::Bound)])
    );
}

/// Folders that each link to every other are read up to the bound and no further.
///
/// Scenario: a tree holds twelve folders, `d00` to `d11`, each with one file and a link to each of the other eleven, 144 entries in all. Read with no bound, the links would add millions of paths.
///
/// Expected behavior:
/// - the first link in the order of the paths, `d00/to01`, is left out as past the bound, and the reading is cut at the bound;
/// - each of the 132 links is left out at its own path as past the bound, and no file stands at a path through a link.
#[test]
fn folders_that_each_link_to_every_other_are_read_up_to_the_bound_and_no_further() {
    let mut tree = Vec::new();
    for from in 0..12 {
        tree.push(file(&format!("d{from:02}/f.py")));
        for to in (0..12).filter(|to| *to != from) {
            tree.push(link(
                &format!("d{from:02}/to{to:02}"),
                &format!("../d{to:02}"),
            ));
        }
    }

    let read = read(&tree);

    let first = read.left_out.first();
    assert_eq!(first, Some(&(b"d00/to01".to_vec(), NotThrough::Bound)));
    assert!(read.cut);
    let bound = |(_, why): &&(Vec<u8>, NotThrough)| *why == NotThrough::Bound;
    assert_eq!(read.left_out.iter().filter(bound).count(), 132);
    assert_eq!((read.left_out.len(), read.files.len()), (132, 12));
}

/// The links to folders are taken in the order of their whole paths, byte by byte, and not folder by folder.
///
/// Scenario: a tree holds a folder `big` of 6,000 files and two links to it, `m-n/all` and `m/all`: the bound is 10,000, and the two together would add 12,000 paths. Byte by byte `m-n/all` is the first, since `-` stands before `/`; folder by folder `m` would be.
///
/// Expected behavior:
/// - `m-n/all` is read through: 6,000 files stand under it;
/// - `m/all` is left out as past the bound, nothing standing under it.
#[test]
fn the_links_are_taken_in_the_order_of_their_whole_paths_byte_by_byte() {
    let mut tree = folder_of("big", 6_000);
    tree.extend([link("m/all", "../big"), link("m-n/all", "../big")]);

    let read = read(&tree);

    assert_eq!(
        (under(&read, b"m-n/all/"), under(&read, b"m/all/")),
        (6_000, 0)
    );
    assert_eq!(read.left_out, left(&[("m/all", NotThrough::Bound)]));
}

/// A link that is past the bound at its own path is read through at each path at which it stands under a link that is read through.
///
/// Scenario: a tree holds a folder `big` of 4,000 files, the link `hub/in` to `../big`, and the links `a`, `b` and `c` to `hub`: the bound is 10,000. Each of the three would add 4,001 paths, the link `in` and what it gives; `hub/in` stands after them in the order of paths.
///
/// Expected behavior:
/// - `a` and `b` are read through, and `in` is read through under each: 4,000 files stand under `a/in` and under `b/in`;
/// - `c`, with which the paths would be 12,003, is left out as past the bound, and so is `hub/in` at its own path, after it: nothing stands under either;
/// - the reading is cut at the bound.
#[test]
fn a_link_past_the_bound_at_its_own_path_is_read_through_under_links_that_are_read_through() {
    let mut tree = folder_of("big", 4_000);
    tree.extend([
        link("hub/in", "../big"),
        link("a", "hub"),
        link("b", "hub"),
        link("c", "hub"),
    ]);

    let read = read(&tree);

    assert_eq!(
        (under(&read, b"a/in/"), under(&read, b"b/in/")),
        (4_000, 4_000)
    );
    assert_eq!(
        read.left_out,
        left(&[("c", NotThrough::Bound), ("hub/in", NotThrough::Bound)])
    );
    assert_eq!((under(&read, b"c/"), under(&read, b"hub/in/")), (0, 0));
    assert!(read.cut);
}
