// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what the bound counts, in paths and in bytes, each edge held one path or one byte apart, against 1.56 and 1.59 to 1.62 of `docs/spec/graph.md`.

use super::bound::{folder_of, under};
use super::{file, left, link, nested, read};
use crate::written::{Entry, NotThrough};

/// Returns a tree whose links add exactly the bound's 10,000 paths, with `more` beside it: a folder `box` of 997 files, a nested tree, a link to nothing and a link to one of its files, 1,000 entries, and ten links to it at the top, `to0` to `to9`.
fn boxed(more: &[Entry]) -> Vec<Entry> {
    let mut tree: Vec<Entry> = (0..997)
        .map(|number| file(&format!("box/f{number:03}.py")))
        .collect();
    tree.extend([
        nested("box/vendored"),
        link("box/gone", "absent"),
        link("box/same.py", "f000.py"),
    ]);
    tree.extend((0..10).map(|number| link(&format!("to{number}"), "box")));
    tree.extend(more.iter().cloned());
    tree
}

/// Returns the paths at which `tree`, read, leaves a link out as past the bound, and whether the reading is cut there.
fn past(tree: &[Entry]) -> (Vec<String>, bool) {
    let read = read(tree);
    let past = read.left_out.iter();
    let past = past.filter(|(_, why)| *why == NotThrough::Bound);
    let paths = past.map(|(path, _)| String::from_utf8_lossy(path).into_owned());
    (paths.collect(), read.cut)
}

/// A nested tree under a link that is read through counts as a path of what the link adds.
///
/// Scenario: the members are two trees. In the first, a folder `box` holds 1,000 entries, a nested tree among them, and ten links lead to it, so that they add 10,000 paths, the bound. The second holds one nested tree more in `box`, `box/vendored2`, so that each link adds 1,001.
///
/// Expected behavior:
/// - in the first, no link is past the bound, and the reading is not cut;
/// - in the second, `to9`, the tenth link, with which the paths would be 10,010, is left out as past the bound, and the reading is cut.
#[test]
fn a_nested_tree_under_a_link_that_is_read_through_counts_as_a_path() {
    let (fits, passes) = (boxed(&[]), boxed(&[nested("box/vendored2")]));

    let answers = (past(&fits), past(&passes));

    assert_eq!(
        answers,
        ((Vec::new(), false), (vec!["to9".to_owned()], true))
    );
}

/// A link that is left out under a link that is read through counts as a path of what that one adds.
///
/// Scenario: the members are two trees. In the first, a folder `box` holds 1,000 entries, a link to nothing among them, and ten links lead to it, so that they add 10,000 paths, the bound. The second holds one link to nothing more in `box`, `box/gone2`, so that each link adds 1,001.
///
/// Expected behavior:
/// - in the first, no link is past the bound, and the reading is not cut;
/// - in the second, `to9` is left out as past the bound, and the reading is cut.
#[test]
fn a_link_that_is_left_out_under_a_link_that_is_read_through_counts_as_a_path() {
    let (fits, passes) = (boxed(&[]), boxed(&[link("box/gone2", "absent")]));

    let answers = (past(&fits), past(&passes));

    assert_eq!(
        answers,
        ((Vec::new(), false), (vec!["to9".to_owned()], true))
    );
}

/// A link to a file adds no path at its own path, and counts as one path where it stands under a link that is read through.
///
/// Scenario: the members are two trees, each the folder `box` of 1,000 entries with ten links to it, which add 10,000 paths, the bound. The first holds one link to a file more at the top, `alias.py` to `box/f000.py`. The second holds one more in `box`, `box/twin.py` to `f001.py`, which stands under each of the ten.
///
/// Expected behavior:
/// - in the first, no link is past the bound, and the reading is not cut: `alias.py` adds nothing;
/// - in the second, `to9` is left out as past the bound, and the reading is cut.
#[test]
fn a_link_to_a_file_adds_no_path_at_its_own_path_and_counts_as_one_under_a_link() {
    let at_the_top = boxed(&[link("alias.py", "box/f000.py")]);
    let under_each = boxed(&[link("box/twin.py", "f001.py")]);

    let answers = (past(&at_the_top), past(&under_each));

    assert_eq!(
        answers,
        ((Vec::new(), false), (vec!["to9".to_owned()], true))
    );
}

/// The bound counts the entries that the tree lists, its nested trees among them, and not its files alone.
///
/// Scenario: the members are two trees, each a folder `big` of 5,500 files with the links `a` and `b` to it, which would add 11,000 paths, and a folder `v` of nested trees: 5,498 of them in the first, 11,000 entries in all, and 5,497 in the second, 10,999 in all.
///
/// Expected behavior:
/// - in the first, both links are read through, 5,500 files under each, and the reading is not cut: the bound is the 11,000 entries, where the files alone are 5,500;
/// - in the second, `b` is left out as past the bound of 10,999.
#[test]
fn the_bound_counts_the_entries_that_the_tree_lists_and_not_its_files_alone() {
    let with = |trees: usize| {
        let mut tree = folder_of("big", 5_500);
        tree.extend((0..trees).map(|number| nested(&format!("v/n{number:04}"))));
        tree.extend([link("a", "big"), link("b", "big")]);
        tree
    };
    let (fits, passes) = (with(5_498), with(5_497));

    let (first, second) = (read(&fits), read(&passes));

    assert_eq!(
        (under(&first, b"a/"), under(&first, b"b/"), first.cut),
        (5_500, 5_500, false)
    );
    assert_eq!(second.left_out, left(&[("b", NotThrough::Bound)]));
}

/// Nothing stands under a link that is past the bound: no file, and no nested tree.
///
/// Scenario: a tree holds the nested tree `big/0vendored`, which stands first under `big` in the order of paths and is given first, a folder `big` of 5,000 files, and the links `a`, `b` and `c` to `big`: the bound is 10,000, and each link would add 5,001 paths, the nested tree the first of them.
///
/// Expected behavior:
/// - `a` is read through, and `b` and `c` are left out as past the bound;
/// - the nested trees are `a/0vendored` and `big/0vendored`: none stands under `b`, whose reading met one before it passed the bound, or under `c`, and no file does.
#[test]
fn nothing_stands_under_a_link_that_is_past_the_bound() {
    let mut tree = vec![nested("big/0vendored")];
    tree.extend(folder_of("big", 5_000));
    tree.extend([link("a", "big"), link("b", "big"), link("c", "big")]);

    let read = read(&tree);

    assert_eq!(
        read.left_out,
        left(&[("b", NotThrough::Bound), ("c", NotThrough::Bound)])
    );
    assert_eq!(
        read.nested,
        [b"a/0vendored".to_vec(), b"big/0vendored".to_vec()]
    );
    assert_eq!((under(&read, b"b/"), under(&read, b"c/")), (0, 0));
}

/// Links add paths of 1,048,576 bytes together where the tree's own paths hold fewer, and not one byte more.
///
/// Scenario: the members are two trees, each two folders of 1,024 files, `w` and `x`, seven links to `w`, `k0` to `k6`, and the link `k7` to `x`. In the first each file's name holds 125 bytes, so that a path under a link holds 128 and the eight links add 8,192 paths of 1,048,576 bytes. In the second one name of `x` holds 126 bytes, so that `k7` would add one byte more. The tree's own paths hold about 260,000 bytes in both, and the bound in paths, 10,000, is not met.
///
/// Expected behavior:
/// - in the first, the eight links are read through, 1,024 files under the last, and the reading is not cut;
/// - in the second, `k7`, with which the bytes would be 1,048,577, is left out as past the bound, and the reading is cut.
#[test]
fn links_add_paths_of_1_048_576_bytes_where_the_tree_s_own_hold_fewer_and_not_one_byte_more() {
    let folder = |name: &str, longer: usize| {
        let named = |number: usize| {
            let digits = if number < longer { 123 } else { 122 };
            file(&format!("{name}/{number:0digits$}.py"))
        };
        (0..1_024).map(named).collect::<Vec<Entry>>()
    };
    let with = |longer: usize| {
        let mut tree = folder("w", 0);
        tree.extend(folder("x", longer));
        tree.extend((0..7).map(|number| link(&format!("k{number}"), "w")));
        tree.push(link("k7", "x"));
        tree
    };
    let (fits, passes) = (with(0), with(1));

    let (first, second) = (read(&fits), read(&passes));

    assert_eq!(
        (under(&first, b"k7/"), first.left_out.len(), first.cut),
        (1_024, 0, false)
    );
    assert_eq!(second.left_out, left(&[("k7", NotThrough::Bound)]));
    assert!(second.cut);
}

/// The bound in bytes is what the tree's own paths hold together where that is more than 1,048,576.
///
/// Scenario: the members are two trees, each a folder `w` of 1,100 files whose paths hold 1,000 bytes each, the link `k0` to `w`, under which each path holds 1,001, and one file at the top whose name holds 1,098 bytes in the first and 1,097 in the second. The tree's own paths hold 1,101,100 bytes in the first and 1,101,099 in the second, and the link would add 1,101,100.
///
/// Expected behavior:
/// - in the first, `k0` is read through, 1,100 files under it, and the reading is not cut;
/// - in the second, `k0` is left out as past the bound, one byte short.
#[test]
fn the_bound_in_bytes_is_what_the_tree_s_own_paths_hold_where_that_is_more_than_1_048_576() {
    let with = |ballast: usize| {
        let mut tree: Vec<Entry> = (0..1_100)
            .map(|number| file(&format!("w/{number:0995}.py")))
            .collect();
        tree.extend([link("k0", "w"), file(&"z".repeat(ballast))]);
        tree
    };
    let (fits, passes) = (with(1_098), with(1_097));

    let (first, second) = (read(&fits), read(&passes));

    assert_eq!(
        (under(&first, b"k0/"), first.left_out.len(), first.cut),
        (1_100, 0, false)
    );
    assert_eq!(second.left_out, left(&[("k0", NotThrough::Bound)]));
}
