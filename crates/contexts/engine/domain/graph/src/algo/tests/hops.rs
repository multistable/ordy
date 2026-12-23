// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edge that a hop shows where several join its files at one hop word: a certain one before a possible one, then one that keeps a line before one that keeps none, then one by an import statement before any other (3.11 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use crate::{Builder, Certainty, Followed, Graph, Head, Hop, Kind, Loads, Means, Point, Set};

/// A hop shows an edge that keeps a line before one that keeps none, where both join its files at one hop word and one certainty; the hop word and the certainty still come first.
///
/// Scenario: `t.py` reaches `c.py` by two certain edges at import, by `conftest` with no line and by `import statement` on line 7; `t.py` reaches `p.py` certainly at import by `parent package` with no line, and certainly later by `import statement` on line 9. The witnesses from `t.py` to `c.py` and to `p.py`, up to `mentioned`.
///
/// Expected behavior:
/// - the hop to `c.py` shows the edge by `import statement` on line 7, though `conftest` comes first by its label;
/// - the hop to `p.py` shows the edge by `parent package` at import, which keeps no line, since an edge at import comes before one that loads later.
#[test]
fn a_hop_shows_an_edge_that_keeps_a_line_before_one_that_keeps_none() {
    let mut builder = Builder::default();
    for file in ["t.py", "c.py", "p.py"] {
        builder.file(file, Kind::Source);
    }
    let (certain, at_import) = (Certainty::Certain, Loads::AtImport);
    builder.edge("t.py", "c.py", certain, at_import, "conftest", None);
    builder.edge(
        "t.py",
        "c.py",
        certain,
        at_import,
        "import statement",
        NonZeroU32::new(7),
    );
    builder.edge("t.py", "p.py", certain, at_import, "parent package", None);
    builder.edge(
        "t.py",
        "p.py",
        certain,
        Loads::Later,
        "import statement",
        NonZeroU32::new(9),
    );
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let shown = |to: &str| {
        let ends =
            |names: &[&str]| Set::of_files(names.iter().filter_map(|name| graph.file(name)), []);
        let followed = Followed::up_to(Point::Mentioned);
        let witness = graph
            .witness(&ends(&["t.py"]), &ends(&[to]), &followed, &ends(&[]))
            .unwrap();
        match witness.hops.as_slice() {
            [Hop::File(edge)] => Some((
                edge.loads,
                graph.label(edge.mechanism),
                graph.line(*edge).map(NonZeroU32::get),
            )),
            _ => None,
        }
    };

    assert_eq!(
        shown("c.py"),
        Some((Loads::AtImport, Some("import statement"), Some(7)))
    );
    assert_eq!(
        shown("p.py"),
        Some((Loads::AtImport, Some("parent package"), None))
    );
}

/// A hop shows a certain edge before a possible one, where both join its files at one hop word, though only the possible one keeps a line: the certainty comes before the line.
///
/// Scenario: `t.py` reaches `c.py` at import by a certain edge by `conftest` with no line and by a possible edge by `string` on line 4. The chain from `t.py` to `c.py` on the possible graph, up to `mentioned`, which follows both.
///
/// Expected behavior:
/// - the one hop shows the certain edge by `conftest`, which keeps no line, and not the possible one, which keeps line 4.
#[test]
fn a_hop_shows_a_certain_edge_before_a_possible_one_that_keeps_a_line() {
    let mut builder = Builder::default();
    for file in ["t.py", "c.py"] {
        builder.file(file, Kind::Source);
    }
    let at_import = Loads::AtImport;
    builder.edge(
        "t.py",
        "c.py",
        Certainty::Certain,
        at_import,
        "conftest",
        None,
    );
    let line = NonZeroU32::new(4);
    builder.edge(
        "t.py",
        "c.py",
        Certainty::Possible,
        at_import,
        "string",
        line,
    );
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let ends = |names: &[&str]| Set::of_files(names.iter().filter_map(|name| graph.file(name)), []);
    let view = graph.view(Certainty::Possible, &Followed::up_to(Point::Mentioned));

    let chains = view.chains(&ends(&["t.py"]), &ends(&["c.py"]), &ends(&[]));

    let shown: Vec<_> = chains
        .iter()
        .map(|chain| match chain.hops.as_slice() {
            [Hop::File(edge)] => Some((
                edge.certainty,
                graph.label(edge.mechanism),
                graph.line(*edge).map(NonZeroU32::get),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(shown, [Some((Certainty::Certain, Some("conftest"), None))]);
}

/// A hop shows an edge by an import statement before one by any other mechanism, where both join its files at one hop word and one certainty and each keeps a line, whatever the labels' order.
///
/// Scenario: `a.py` reaches `b.py` by two certain edges at import that keep a line: by `declared` on line 32 and by `import statement` on line 2. The witness from `a.py` to `b.py`, up to `mentioned`.
///
/// Expected behavior:
/// - the one hop shows the edge by `import statement` on line 2, though `declared` comes first by its label.
#[test]
fn a_hop_shows_an_import_statement_before_another_mechanism_of_equal_standing() {
    let mut builder = Builder::default();
    for file in ["a.py", "b.py"] {
        builder.file(file, Kind::Source);
    }
    let (certain, at_import) = (Certainty::Certain, Loads::AtImport);
    builder.edge(
        "a.py",
        "b.py",
        certain,
        at_import,
        "declared",
        NonZeroU32::new(32),
    );
    let statement = NonZeroU32::new(2);
    builder.edge(
        "a.py",
        "b.py",
        certain,
        at_import,
        "import statement",
        statement,
    );
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let ends = |names: &[&str]| Set::of_files(names.iter().filter_map(|name| graph.file(name)), []);
    let followed = Followed::up_to(Point::Mentioned);

    let witness = graph.witness(&ends(&["a.py"]), &ends(&["b.py"]), &followed, &ends(&[]));

    let shown = witness.map(|witness| match witness.hops.as_slice() {
        [Hop::File(edge)] => Some((
            graph.label(edge.mechanism),
            graph.line(*edge).map(NonZeroU32::get),
        )),
        _ => None,
    });
    assert_eq!(shown, Some(Some((Some("import statement"), Some(2)))));
}

/// A hop into an external package shows an edge as a hop between two files does: the hop word first, then a certain edge before a possible one, then one that keeps a line before one that keeps none, then an import statement's before a declaration's.
///
/// Scenario: `t.py` has edges into five packages: into `both`, at import, by a statement on line 9 and a declaration on line 2; into `bare`, at import, by a statement with no line and a declaration on line 3; into `sure`, at import, by a call on line 1 and a declaration on line 5; into `thin`, at import, by a statement with no line and a call on line 1; and into `soon`, by a statement on line 4, later, and a call on line 6, at import. The chain from `t.py` to each on the possible graph, up to `mentioned`.
///
/// Expected behavior:
/// - the hop into `both` shows the statement, on line 9, and the one into `bare` the declaration, on line 3;
/// - the hop into `sure` shows the declaration, on line 5, and the one into `thin` the statement, which is certain, though it keeps no line and the call keeps one;
/// - the hop into `soon` shows the call, on line 6.
#[test]
fn a_hop_into_a_package_shows_an_edge_in_the_order_of_any_hop() {
    let (statement, declaration, call) = (Means::Statement, Means::Declaration, Means::Call);
    let (at_import, later) = (Loads::AtImport, Loads::Later);
    let edges = [
        ("both", (at_import, statement), 9),
        ("both", (at_import, declaration), 2),
        ("bare", (at_import, statement), 0),
        ("bare", (at_import, declaration), 3),
        ("sure", (at_import, call), 1),
        ("sure", (at_import, declaration), 5),
        ("thin", (at_import, statement), 0),
        ("thin", (at_import, call), 1),
        ("soon", (later, statement), 4),
        ("soon", (at_import, call), 6),
    ];
    let mut builder = Builder::default();
    builder.file("t.py", Kind::Source);
    for (package, entry, line) in edges {
        builder.external_by("t.py", package, entry, NonZeroU32::new(line));
    }
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let view = graph.view(Certainty::Possible, &Followed::up_to(Point::Mentioned));
    let start = Set::of_files(graph.file("t.py"), []);

    let shown = ["both", "bare", "sure", "thin", "soon"].map(|package| {
        let end = Set::of_files([], graph.external(package));
        let chains = view.chains(&start, &end, &Set::of_files([], []));
        match chains.first().map(|chain| chain.hops.as_slice()) {
            Some([Hop::External(edge)]) => {
                Some((edge.means, graph.external_line(*edge).map(NonZeroU32::get)))
            }
            _ => None,
        }
    });

    assert_eq!(
        shown,
        [
            Some((statement, Some(9))),
            Some((declaration, Some(3))),
            Some((declaration, Some(5))),
            Some((statement, None)),
            Some((call, Some(6))),
        ]
    );
}
