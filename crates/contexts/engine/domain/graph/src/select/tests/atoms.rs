// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a graph's atoms keep beside the files of each glob and kind: the files of each universe's selector, kept by the whole selector, and whether a path, a glob, a unit or a kind names a file (1.2 and 1.8 to 1.13 of `docs/spec/selector.md`; 1.18, 1.19 and 1.23 of `docs/spec/rules.md`).

use crate::{
    Atoms, Builder, Certainty, Followed, Graph, Head, Kind, Point, Position, Selector, Set, Signs,
    Snapshot,
};

/// The files of the graph, each with its kind: a file at a folder's own
/// path among them, and a folder with no file of its own path.
const FILES: [(&str, Kind); 7] = [
    ("a", Kind::Source),
    ("a/b.py", Kind::Source),
    ("a/c.py", Kind::Test),
    ("ab.py", Kind::Source),
    ("b/a.py", Kind::Source),
    ("b/t.py", Kind::Test),
    ("c/d.py", Kind::Source),
];

/// The units of the graph, each with its files: one with none among them.
const UNITS: [(&str, &[&str]); 4] = [
    ("a", &["a/b.py", "a/c.py"]),
    ("ab", &["ab.py"]),
    ("b", &["b/a.py", "b/t.py"]),
    ("e", &[]),
];

/// Returns the graph of [`FILES`] and [`UNITS`], frozen.
fn snapshot() -> Snapshot {
    let mut builder = Builder::default();
    for (path, kind) in FILES {
        builder.file(path, kind);
    }
    for (name, files) in UNITS {
        builder.unit(name, files);
    }
    builder.freeze().unwrap()
}

/// Returns the signs of the strict reading, each edge followed as `every`
/// says.
const fn strict(every: &Followed) -> Signs<'_> {
    Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: every,
    }
}

/// Returns the paths of the files of `set` on `graph`.
fn paths<'g>(graph: &Graph<'g, Head>, set: &Set<Head>) -> Vec<&'g str> {
    set.files(graph)
        .filter_map(|file| graph.path(file))
        .collect()
}

/// A universe asked through a graph's atoms names the files that its selector names alone, kept by the whole selector, so that two universes that share a part are each their own.
///
/// Scenario: on a graph of seven files of both kinds and four units, one of them with no file, eleven selectors of universes, most sharing a path, a kind or a unit with another, and one that names the member in hand, are asked through one graph's atoms in turn, and then again in turn; each is asked alone besides, at the strict reading's signs.
///
/// Expected behavior:
/// - each names both times the files that its selector names alone, as a set of files;
/// - `//a` names `a`, `a/b.py` and `a/c.py`; `//a union //b` those and `b/a.py` and `b/t.py`; `//a intersect //b` none; `//a except //a/c.py` `a` and `a/b.py`;
/// - `kind:test` names `a/c.py` and `b/t.py`; `kind:test union //c` those and `c/d.py`; `kind:test except unit:b` `a/c.py`;
/// - `unit:a` and `files(unit:a)` name `a/b.py` and `a/c.py`; `unit:e` none;
/// - `self`, which names the member in hand, names none.
#[test]
fn a_universe_asked_through_atoms_is_kept_by_its_whole_selector() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let every = Followed::up_to(Point::Mentioned);
    let named: [(&str, &[&str]); 11] = [
        ("//a", &["a", "a/b.py", "a/c.py"]),
        (
            "//a union //b",
            &["a", "a/b.py", "a/c.py", "b/a.py", "b/t.py"],
        ),
        ("//a intersect //b", &[]),
        ("//a except //a/c.py", &["a", "a/b.py"]),
        ("kind:test", &["a/c.py", "b/t.py"]),
        ("kind:test union //c", &["a/c.py", "b/t.py", "c/d.py"]),
        ("kind:test except unit:b", &["a/c.py"]),
        ("unit:a", &["a/b.py", "a/c.py"]),
        ("files(unit:a)", &["a/b.py", "a/c.py"]),
        ("unit:e", &[]),
        ("self", &[]),
    ];
    let selectors: Vec<Selector> = named
        .iter()
        .map(|(text, _)| Selector::read(text, "").unwrap())
        .collect();
    let atoms = Atoms::of(&graph);

    let first: Vec<Set<Head>> = selectors.iter().map(|it| atoms.universe(it)).collect();
    let again: Vec<Set<Head>> = selectors.iter().map(|it| atoms.universe(it)).collect();

    for ((selector, (text, expected)), (first, again)) in
        selectors.iter().zip(named).zip(first.iter().zip(&again))
    {
        let alone = selector.set(&graph, strict(&every), None).map_or_else(
            |_| Set::of_files([], []),
            |set| Set::of_files(set.files(&graph), []),
        );
        assert_eq!([first, again], [&alone; 2], "{text}");
        assert_eq!(paths(&graph, first), expected, "{text}");
    }
}

/// Whether a path, a glob, a unit or a kind names a file is answered through a graph's atoms as the set of the position alone answers it, and every other position names none.
///
/// Scenario: on the graph of seven files and four units, one with no file, the positions asked are paths with no `*`, a file's, a folder's with and without a file of its own, the top's and one of no file; globs of paths that name files and one that names none; units by their names, the one with no file and one that the graph lacks among them, and by globs; both kinds; and an external package, missing names, the member in hand, its siblings and a walk. Each is asked through one graph's atoms, and as the selector of it alone at the strict reading's signs.
///
/// Expected behavior:
/// - each is said to name a file exactly where the set of its selector alone holds a file;
/// - the paths `a`, `a/b.py`, `b` and the top, the globs `a/*` and `*/t.py`, the units `a`, `b` and the globs `a*` and `*`, and both kinds name a file;
/// - the path `b/z.py`, the path `a/b`, the glob `z*`, the units `e` and `z`, the glob `e*`, and every other position name none.
#[test]
fn whether_a_position_names_a_file_is_answered_through_atoms_as_its_set_answers() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let every = Followed::up_to(Point::Mentioned);
    let naming = [
        Position::Path("a"),
        Position::Path("a/b.py"),
        Position::Path("b"),
        Position::Path(""),
        Position::Path("a/*"),
        Position::Path("*/t.py"),
        Position::Unit("a"),
        Position::Unit("b"),
        Position::Unit("a*"),
        Position::Unit("*"),
        Position::Kind(Kind::Source),
        Position::Kind(Kind::Test),
    ];
    let none = [
        Position::Path("b/z.py"),
        Position::Path("a/b"),
        Position::Path("z*"),
        Position::Unit("e"),
        Position::Unit("z"),
        Position::Unit("e*"),
        Position::External("httpx"),
        Position::Missing(None),
        Position::Member,
        Position::Siblings,
        Position::Walk,
    ];
    let atoms = Atoms::of(&graph);

    let said = |positions: &[Position<'_>]| -> Vec<bool> {
        positions.iter().map(|it| atoms.names_a_file(*it)).collect()
    };
    let (named, unnamed) = (said(&naming), said(&none));

    for (position, said) in naming.iter().chain(&none).zip(named.iter().chain(&unnamed)) {
        let alone = position
            .selector()
            .and_then(|selector| selector.set(&graph, strict(&every), None).ok())
            .is_some_and(|set| set.files(&graph).next().is_some());
        assert_eq!(*said, alone, "{position:?}");
    }
    assert_eq!(named, [true; 12]);
    assert_eq!(unnamed, [false; 11]);
}
