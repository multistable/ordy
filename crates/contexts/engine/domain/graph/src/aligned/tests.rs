// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of two graphs aligned, made by hand: files paired by their paths, and the difference of their edges and of their edges into external packages; in `carried.rs`, the base's files that the moves carry, and in `folders.rs`, an `__init__.py` paired with its folder's.

use std::collections::BTreeSet;

use crate::{Alignment, Base, Builder, Certainty, FileId, Graph, Head, Kind, Loads, Snapshot};

mod carried;
mod folders;

/// The label of an import statement.
const STATEMENT: &str = "import statement";

/// Returns a graph of the files at `paths`, each a source file, with the
/// edges `edges`, each from a path to a path, of a certainty, at import by
/// an import statement; and the edges into external packages `entering`,
/// each from a path into a package at a hop word.
fn frozen(
    paths: &[&str],
    edges: &[(&str, &str, Certainty)],
    entering: &[(&str, &str, Loads)],
) -> Snapshot {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
    }
    for (from, to, certainty) in edges {
        builder.edge(from, to, *certainty, Loads::AtImport, STATEMENT, None);
    }
    for (from, package, loads) in entering {
        builder.external(from, package, *loads, None);
    }
    builder.freeze().unwrap()
}

/// Returns the difference of the base `old` and the head `new`, aligned:
/// the edges removed and the edges added, each as its two paths.
fn read(old: &Snapshot, new: &Snapshot) -> (Vec<String>, Vec<String>) {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(old), Graph::of(new));
    let difference = Alignment::of(base, head).difference();
    let removed: Vec<String> = difference
        .removed
        .iter()
        .map(|edge| {
            format!(
                "{} > {}",
                base.path(edge.from).unwrap(),
                base.path(edge.to).unwrap()
            )
        })
        .collect();
    let added: Vec<String> = difference
        .added
        .iter()
        .map(|edge| {
            format!(
                "{} > {}",
                head.path(edge.from).unwrap(),
                head.path(edge.to).unwrap()
            )
        })
        .collect();
    (removed, added)
}

/// Two graphs are aligned by their paths: a file is paired with the other graph's file at its path, or with none.
///
/// Scenario: a base of `a.py`, `b.py` and `d.py` and a head of `b.py`, `c.py` and `d.py`, each with no edge, are aligned, and each file of each is asked its pair.
///
/// Expected behavior:
/// - the base's `a.py` is paired with none, its `b.py` with the head's `b.py`, at place 0, and its `d.py` with the head's `d.py`, at place 2;
/// - the head's `b.py` is paired with the base's `b.py`, at place 1, its `c.py` with none, and its `d.py` with the base's `d.py`;
/// - the two graphs do not hold the same files.
#[test]
fn two_graphs_are_aligned_by_their_paths() {
    let (old, new) = (
        frozen(&["a.py", "b.py", "d.py"], &[], &[]),
        frozen(&["b.py", "c.py", "d.py"], &[], &[]),
    );
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));

    let aligned = Alignment::of(base, head);
    let heads: Vec<_> = base
        .files()
        .map(|file| aligned.head_file(file).map(FileId::index))
        .collect();
    let bases: Vec<_> = head
        .files()
        .map(|file| aligned.base_file(file).map(FileId::index))
        .collect();

    assert_eq!(heads, [None, Some(0), Some(2)]);
    assert_eq!(bases, [Some(1), None, Some(2)]);
    assert!(!aligned.same_files());
}

/// The difference of two graphs is the edges that each holds and the other does not, an edge whose certainty differs in both lists.
///
/// Scenario: a base of `a.py`, `b.py` and `c.py`, where `a.py` loads `b.py`, certain, and `c.py`, possible, and enters `requests` at import; and a head that adds `d.py`, where `a.py` loads `b.py` and `c.py`, both certain, and `d.py`, and enters `requests` later. The two are aligned and asked their difference.
///
/// Expected behavior:
/// - the edges removed are the base's one from `a.py` to `c.py`, possible;
/// - the edges added are the head's from `a.py` to `c.py`, certain, and to `d.py`;
/// - the edges into external packages removed are the base's from `a.py` into `requests` at import, and those added the head's from `a.py` into `requests` later.
#[test]
fn the_difference_of_two_graphs_is_what_each_holds_and_the_other_does_not() {
    let (certain, possible) = (Certainty::Certain, Certainty::Possible);
    let old = frozen(
        &["a.py", "b.py", "c.py"],
        &[("a.py", "b.py", certain), ("a.py", "c.py", possible)],
        &[("a.py", "requests", Loads::AtImport)],
    );
    let new = frozen(
        &["a.py", "b.py", "c.py", "d.py"],
        &[
            ("a.py", "b.py", certain),
            ("a.py", "c.py", certain),
            ("a.py", "d.py", certain),
        ],
        &[("a.py", "requests", Loads::Later)],
    );
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));

    let difference = Alignment::of(base, head).difference();
    let removed: Vec<_> = difference
        .removed
        .iter()
        .map(|edge| (base.path(edge.from), base.path(edge.to), edge.certainty))
        .collect();
    let added: Vec<_> = difference
        .added
        .iter()
        .map(|edge| (head.path(edge.from), head.path(edge.to), edge.certainty))
        .collect();
    let removed_externals: Vec<_> = difference
        .removed_externals
        .iter()
        .map(|edge| {
            (
                base.path(edge.from),
                base.external_name(edge.package),
                edge.loads,
            )
        })
        .collect();
    let added_externals: Vec<_> = difference
        .added_externals
        .iter()
        .map(|edge| {
            (
                head.path(edge.from),
                head.external_name(edge.package),
                edge.loads,
            )
        })
        .collect();

    assert_eq!(removed, [(Some("a.py"), Some("c.py"), possible)]);
    assert_eq!(
        added,
        [
            (Some("a.py"), Some("c.py"), certain),
            (Some("a.py"), Some("d.py"), certain),
        ]
    );
    assert_eq!(
        removed_externals,
        [(Some("a.py"), Some("requests"), Loads::AtImport)]
    );
    assert_eq!(
        added_externals,
        [(Some("a.py"), Some("requests"), Loads::Later)]
    );
}

/// The difference reads a target set by the paths of its files, and never by its place among the target sets.
///
/// Scenario: two pairs of graphs, each base with `a.py` loading `b.py` and `c.py` in one edge row, certain, at import, by an import statement, and each head with `a.py` loading `b.py` and `d.py` so. In the first pair, both also hold `d.py` loading `b.py` and `c.py`, so that the base's one target set stands paired with the head's first, and the head's `a.py` goes to its second. In the second, the head adds `0.py` before every file, and holds no other edge, so that the head's one target set stands at the place of the base's. Each pair is aligned and asked its difference.
///
/// Expected behavior:
/// - in each pair, the edge removed is the base's from `a.py` to `c.py`, and the edge added the head's from `a.py` to `d.py`.
#[test]
fn the_difference_reads_a_target_set_by_its_files_and_never_by_its_place() {
    let certain = Certainty::Certain;
    let abcd = ["a.py", "b.py", "c.py", "d.py"];
    let first_base = frozen(
        &abcd,
        &[
            ("a.py", "b.py", certain),
            ("a.py", "c.py", certain),
            ("d.py", "b.py", certain),
            ("d.py", "c.py", certain),
        ],
        &[],
    );
    let first_head = frozen(
        &abcd,
        &[
            ("a.py", "b.py", certain),
            ("a.py", "d.py", certain),
            ("d.py", "b.py", certain),
            ("d.py", "c.py", certain),
        ],
        &[],
    );
    let second_base = frozen(
        &abcd,
        &[("a.py", "b.py", certain), ("a.py", "c.py", certain)],
        &[],
    );
    let second_head = frozen(
        &["0.py", "a.py", "b.py", "c.py", "d.py"],
        &[("a.py", "b.py", certain), ("a.py", "d.py", certain)],
        &[],
    );
    let expected = (
        vec!["a.py > c.py".to_owned()],
        vec!["a.py > d.py".to_owned()],
    );

    assert_eq!(read(&first_base, &first_head), expected);
    assert_eq!(read(&second_base, &second_head), expected);
}

/// The difference pairs a target set only with one of all its files, and takes the two graphs' target sets as paired in place only where they hold the same files.
///
/// Scenario: two pairs of graphs, each edge certain, at import, by an import statement. In the first, a file is dropped: the base's `f.py` loads `a.py`, `b.py` and `gone.py` in one edge row, and the head, without `gone.py`, has `f.py` load `a.py` and `b.py`, a target set of the files that the base's has at the head's paths. In the second, a file is renamed in place: the base's `f.py` loads `a.py` and `c.py`, and the head's `f.py` loads `a.py` and `d.py`, `d.py` standing where `c.py` stood, so that the two graphs' target sets and edge rows are the same bytes. Each pair is aligned and asked its difference.
///
/// Expected behavior:
/// - in the first, the edge removed is the base's from `f.py` to `gone.py`, and none is added;
/// - in the second, the edge removed is the base's from `f.py` to `c.py`, and the edge added the head's from `f.py` to `d.py`.
#[test]
fn the_difference_pairs_a_target_set_whole_and_in_place_only_with_the_same_files() {
    let certain = Certainty::Certain;
    let dropped_base = frozen(
        &["a.py", "b.py", "f.py", "gone.py"],
        &[
            ("f.py", "a.py", certain),
            ("f.py", "b.py", certain),
            ("f.py", "gone.py", certain),
        ],
        &[],
    );
    let dropped_head = frozen(
        &["a.py", "b.py", "f.py"],
        &[("f.py", "a.py", certain), ("f.py", "b.py", certain)],
        &[],
    );
    let renamed_base = frozen(
        &["a.py", "c.py", "f.py"],
        &[("f.py", "a.py", certain), ("f.py", "c.py", certain)],
        &[],
    );
    let renamed_head = frozen(
        &["a.py", "d.py", "f.py"],
        &[("f.py", "a.py", certain), ("f.py", "d.py", certain)],
        &[],
    );

    assert_eq!(
        read(&dropped_base, &dropped_head),
        (vec!["f.py > gone.py".to_owned()], vec![])
    );
    assert_eq!(
        read(&renamed_base, &renamed_head),
        (
            vec!["f.py > c.py".to_owned()],
            vec!["f.py > d.py".to_owned()]
        )
    );
}

/// Returns a graph of the one source file `app.py`, which names each of
/// `packages` at import, the first part of a dotted name a package with no
/// file of the codebase.
fn naming(packages: &[&str]) -> Snapshot {
    let mut builder = Builder::default();
    builder.file("app.py", Kind::Source);
    let namespaces: BTreeSet<&str> = packages
        .iter()
        .filter_map(|package| package.split_once('.').map(|(first, _)| first))
        .collect();
    for namespace in namespaces {
        builder.package(namespace);
    }
    for package in packages {
        builder.external("app.py", package, Loads::AtImport, None);
    }
    builder.freeze().unwrap()
}

/// Returns the names of the head's packages paired with each of the
/// base's, in the order of the base's names, aligning the base `old` and
/// the head `new`; and whether the pairing is one to one.
fn packages(old: &Snapshot, new: &Snapshot) -> (Vec<(String, Vec<String>)>, bool) {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(old), Graph::of(new));
    let packages = Alignment::of(base, head).packages();
    let heads = base
        .externals()
        .map(|package| {
            let names = packages
                .heads(package)
                .map(|paired| head.external_name(paired).unwrap().to_owned())
                .collect();
            (base.external_name(package).unwrap().to_owned(), names)
        })
        .collect();
    (heads, packages.one_to_one())
}

/// The external packages of two graphs are paired by the same name, or by a name that one graph extends where the other names no package of it, and each pair reads back from the head's side.
///
/// Scenario: a base whose file `app.py` names `google`, `googleapis`, `httpx` and `zope.event`, under a package `zope` with no file, is aligned with a head whose `app.py` names `google.auth`, `google.cloud`, `googleapis`, `requests` and `zope`, under a package `google` with no file, as a head whose codebase gains a namespace package `google` and loses one `zope`; then the base is aligned with itself.
///
/// Expected behavior:
/// - the base's `google` is paired with `google.auth` and `google.cloud`, `googleapis` with itself and not with `google.auth` though it shares a first part, `httpx` with none, and `zope.event` with `zope`;
/// - the head's `google.cloud` reads back the base's `google` alone, and `requests` none;
/// - the pairing is not one to one;
/// - the base aligned with itself pairs each package with itself alone, one to one.
#[test]
fn external_packages_are_paired_by_their_names() {
    let old = naming(&["google", "googleapis", "httpx", "zope.event"]);
    let new = naming(&[
        "google.auth",
        "google.cloud",
        "googleapis",
        "requests",
        "zope",
    ]);
    let owned = |names: &[&str]| {
        names
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>()
    };

    let (heads, one_to_one) = packages(&old, &new);
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
    let paired = Alignment::of(base, head).packages();
    let back = |name: &str| -> Vec<&str> {
        paired
            .bases(head.external(name).unwrap())
            .map(|package| base.external_name(package).unwrap())
            .collect()
    };
    let (itself, itself_one_to_one) = packages(&old, &old);

    assert_eq!(
        heads,
        [
            ("google".to_owned(), owned(&["google.auth", "google.cloud"])),
            ("googleapis".to_owned(), owned(&["googleapis"])),
            ("httpx".to_owned(), Vec::new()),
            ("zope.event".to_owned(), owned(&["zope"])),
        ]
    );
    assert_eq!(
        (back("google.cloud"), back("requests")),
        (vec!["google"], vec![])
    );
    assert!(!one_to_one);
    assert_eq!(
        itself,
        [
            ("google".to_owned(), owned(&["google"])),
            ("googleapis".to_owned(), owned(&["googleapis"])),
            ("httpx".to_owned(), owned(&["httpx"])),
            ("zope.event".to_owned(), owned(&["zope.event"])),
        ]
    );
    assert!(itself_one_to_one);
}

/// Returns, for each file of `base` aligned with `head` across `moves`,
/// the path of the head's file paired with it, and for each file of the
/// head the path of the base's.
fn paired_across(
    old: &Snapshot,
    new: &Snapshot,
    moves: &[(&str, &str)],
) -> (Vec<Option<String>>, Vec<Option<String>>) {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(old), Graph::of(new));
    let aligned = Alignment::of(base, head).moved(moves.iter().copied());
    let heads = base
        .files()
        .map(|file| aligned.head_file(file).and_then(|file| head.path(file)))
        .map(|path| path.map(str::to_owned))
        .collect();
    let bases = head
        .files()
        .map(|file| aligned.base_file(file).and_then(|file| base.path(file)))
        .map(|path| path.map(str::to_owned))
        .collect();
    (heads, bases)
}

/// Two graphs aligned across moves pair each file that a move takes from the one to the other, and each move that names a path either graph holds at both ends, or a path that another move names, pairs nothing.
///
/// Scenario: a base of `keep.py`, `one.py`, `stay.py`, `two.py` and `vendor/web.py`, and a head of `_vendor/web.py`, `keep.py`, `left.py`, `new.py` and `stay.py`, so that the moved file is last of the base and first of the head, aligned across five moves: `vendor/web.py` to `_vendor/web.py`; `keep.py` to `new.py`, though both graphs hold `keep.py`; `one.py` and `two.py` both to `left.py`; and `gone.py`, which the base does not hold, to nowhere the head holds. Each file of each is asked its pair.
///
/// Expected behavior:
/// - the base's `vendor/web.py` is paired with the head's `_vendor/web.py`, and back;
/// - `keep.py` and `stay.py` are paired with themselves, by their paths;
/// - `one.py`, `two.py`, `left.py` and `new.py` are paired with none;
/// - the answer is the same with the moves given in the other order.
#[test]
fn two_graphs_aligned_across_moves_pair_each_file_that_a_move_takes_across() {
    let (old, new) = (
        frozen(
            &["keep.py", "one.py", "stay.py", "two.py", "vendor/web.py"],
            &[],
            &[],
        ),
        frozen(
            &["_vendor/web.py", "keep.py", "left.py", "new.py", "stay.py"],
            &[],
            &[],
        ),
    );
    let moves = [
        ("vendor/web.py", "_vendor/web.py"),
        ("keep.py", "new.py"),
        ("one.py", "left.py"),
        ("two.py", "left.py"),
        ("gone.py", "nowhere.py"),
    ];
    let mut reversed = moves;
    reversed.reverse();

    let (heads, bases) = paired_across(&old, &new, &moves);
    let otherwise = paired_across(&old, &new, &reversed);

    let named = |paths: &[Option<&str>]| -> Vec<Option<String>> {
        paths.iter().map(|path| path.map(str::to_owned)).collect()
    };
    assert_eq!(
        heads,
        named(&[
            Some("keep.py"),
            None,
            Some("stay.py"),
            None,
            Some("_vendor/web.py")
        ])
    );
    assert_eq!(
        bases,
        named(&[
            Some("vendor/web.py"),
            Some("keep.py"),
            None,
            None,
            Some("stay.py")
        ])
    );
    assert_eq!(otherwise, (heads, bases));
}

/// A move changes nothing of the difference of two graphs, which reads their files by their paths alone.
///
/// Scenario: a base where `app/vendor/web.py` loads `app/main.py`, and a head where `app/_vendor/web.py` loads it; the two are aligned with and without the move from the one path to the other, and each alignment is asked its difference.
///
/// Expected behavior:
/// - with no move, the base's edge is removed and the head's added;
/// - with the move, the difference is the same.
#[test]
fn a_move_changes_nothing_of_the_difference_of_two_graphs() {
    let certain = Certainty::Certain;
    let (old, new) = (
        frozen(
            &["app/main.py", "app/vendor/web.py"],
            &[("app/vendor/web.py", "app/main.py", certain)],
            &[],
        ),
        frozen(
            &["app/_vendor/web.py", "app/main.py"],
            &[("app/_vendor/web.py", "app/main.py", certain)],
            &[],
        ),
    );
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
    let moves = [("app/vendor/web.py", "app/_vendor/web.py")];

    let plain = Alignment::of(base, head).difference();
    let across = Alignment::of(base, head).moved(moves).difference();

    assert_eq!(
        read(&old, &new),
        (
            vec!["app/vendor/web.py > app/main.py".to_owned()],
            vec!["app/_vendor/web.py > app/main.py".to_owned()]
        )
    );
    assert_eq!(across, plain);
}
