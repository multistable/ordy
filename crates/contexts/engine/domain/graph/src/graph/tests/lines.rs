// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the line that a frozen graph is asked for: an edge known by what tells two edges apart, an edge into an external package, a missing import, and what the graph does not hold (2.29 of `docs/spec/graph.md`).

use super::{PACKAGE, STATEMENT};
use crate::Fails;
use crate::line::numbered as line;
use crate::{
    Builder, Certainty, Edge, External, ExternalId, FileId, Graph, Head, Kind, Loads, Means,
    MechanismId, Missing, Snapshot,
};

/// Returns a graph of `app.py`, `lib.py` and `util.py`, frozen, whose
/// statements stand `down` lines below where the tests place them:
/// `app.py` has three edges to `lib.py`, at import by an import statement,
/// certain, on line 7; later by an import statement, possible, on line 12;
/// and at import by a parent package on line 3; an edge to `util.py` with
/// no line; an edge into `httpx` at import on line 2 and later on line 21;
/// and the missing import `pkg.gone` at import on line 5 and for types
/// only on line 9. `lib.py` has an edge to `util.py` on line 4.
fn graph(down: u32) -> Snapshot {
    let on = |number: u32| line(number + down);
    let (certain, possible) = (Certainty::Certain, Certainty::Possible);
    let (at_import, later) = (Loads::AtImport, Loads::Later);
    let mut builder = Builder::default();
    for path in ["app.py", "lib.py", "util.py"] {
        builder.file(path, Kind::Source);
    }
    builder.package("pkg");
    builder.edge("app.py", "lib.py", certain, at_import, STATEMENT, on(7));
    builder.edge("app.py", "lib.py", possible, later, STATEMENT, on(12));
    builder.edge("app.py", "lib.py", certain, at_import, PACKAGE, on(3));
    builder.edge("app.py", "util.py", certain, at_import, STATEMENT, None);
    builder.edge("lib.py", "util.py", certain, at_import, STATEMENT, on(4));
    builder.external("app.py", "httpx", at_import, on(2));
    builder.external("app.py", "httpx", later, on(21));
    builder.missing("app.py", "pkg.gone", at_import, on(5), Fails::default());
    builder.missing(
        "app.py",
        "pkg.gone",
        Loads::ForTypes,
        on(9),
        Fails::default(),
    );
    builder.freeze().unwrap()
}

/// An edge is asked its line by its two files, its mechanism and its hop word, whatever certainty it is asked with and from whichever end it was read.
///
/// Scenario: in the graph of `app.py`, `lib.py` and `util.py`, each edge that goes from `app.py` is asked its line as the graph gives it, and again with the other certainty; each edge that goes to `lib.py` and to `util.py` is asked as the graph gives it from that end.
///
/// Expected behavior:
/// - the edges from `app.py` keep, in the order of their edge rows, none to `util.py`, then the lines 7, 12 and 3 to `lib.py`;
/// - each, asked with the other certainty, gives the same line;
/// - the three edges read as they go to `lib.py` give 7, 12 and 3, and the two that go to `util.py` none, from `app.py`, and 4, from `lib.py`.
#[test]
fn an_edge_is_asked_its_line_by_what_tells_it_apart_whatever_its_certainty_and_its_end() {
    let snapshot = graph(0);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let [app, lib, util] = ["app.py", "lib.py", "util.py"].map(|path| graph.file(path).unwrap());
    let other = |edge: Edge<Head>| Edge {
        certainty: match edge.certainty {
            Certainty::Certain => Certainty::Possible,
            Certainty::Possible => Certainty::Certain,
        },
        ..edge
    };

    let from: Vec<_> = graph.edges_from(app).map(|edge| graph.line(edge)).collect();
    let turned: Vec<_> = graph
        .edges_from(app)
        .map(|edge| graph.line(other(edge)))
        .collect();
    let to_lib: Vec<_> = graph.edges_to(lib).map(|edge| graph.line(edge)).collect();
    let to_util: Vec<_> = graph.edges_to(util).map(|edge| graph.line(edge)).collect();

    assert_eq!(from, [None, line(7), line(12), line(3)]);
    assert_eq!(turned, from);
    assert_eq!(to_lib, [line(7), line(12), line(3)]);
    assert_eq!(to_util, [None, line(4)]);
}

/// An edge that the graph does not hold has no line.
///
/// Scenario: the graph of `app.py`, `lib.py` and `util.py` is asked the line of seven edges that it does not hold, each the edge from `app.py` to `lib.py` at import by an import statement with one thing changed: for types only; by a third mechanism, which the graph does not hold; by a mechanism past those that two bytes count; to `app.py` itself; from `lib.py` to `app.py`; from a fourth file; and to a fourth file.
///
/// Expected behavior:
/// - the edge as the graph holds it keeps line 7;
/// - each of the seven has no line.
#[test]
fn an_edge_that_the_graph_does_not_hold_has_no_line() {
    let snapshot = graph(0);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let [app, lib] = ["app.py", "lib.py"].map(|path| graph.file(path).unwrap());
    let held = Edge {
        from: app,
        to: lib,
        mechanism: graph.mechanism(STATEMENT).unwrap(),
        loads: Loads::AtImport,
        certainty: Certainty::Certain,
    };
    let fourth = FileId::new(3);
    let absent = [
        Edge {
            loads: Loads::ForTypes,
            ..held
        },
        Edge {
            mechanism: MechanismId::new(2),
            ..held
        },
        Edge {
            mechanism: MechanismId::new(65_536),
            ..held
        },
        Edge { to: app, ..held },
        Edge {
            from: lib,
            to: app,
            ..held
        },
        Edge {
            from: fourth,
            ..held
        },
        Edge { to: fourth, ..held },
    ];

    let lines = absent.map(|edge| graph.line(edge));

    assert_eq!(graph.line(held), line(7));
    assert_eq!(lines, [None; 7]);
}

/// An edge into an external package and a missing import are each asked their line by their file, their name and their hop word, and what the graph does not hold has none.
///
/// Scenario: in the graph of `app.py`, `lib.py` and `util.py`, the two edges from `app.py` into `httpx` and its two missing imports of `pkg.gone` are asked their lines as the graph gives them. Then each is asked with one thing changed: the edge into `httpx` for types only, by a call, from `lib.py`, from a fourth file and into a second package; and the missing import later, of `lib.py`, of a fourth file and by the name `pkg.lost`.
///
/// Expected behavior:
/// - the edges into `httpx` keep line 2 at import and line 21 later;
/// - the missing imports of `pkg.gone` keep line 5 at import and line 9 for types only;
/// - each of the five changed edges, and each of the four changed missing imports, has no line.
#[test]
fn an_external_edge_and_a_missing_import_are_asked_their_lines_and_what_is_not_held_has_none() {
    let snapshot = graph(0);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let [app, lib] = ["app.py", "lib.py"].map(|path| graph.file(path).unwrap());
    let fourth = FileId::new(3);
    let entering = External {
        from: app,
        package: graph.external("httpx").unwrap(),
        loads: Loads::AtImport,
        means: Means::Statement,
    };
    let written = Missing {
        from: app,
        name: "pkg.gone",
        loads: Loads::AtImport,
    };

    let entered: Vec<_> = graph
        .externals_from(app)
        .map(|edge| graph.external_line(edge))
        .collect();
    let missing: Vec<_> = graph
        .missing_from(app)
        .map(|import| graph.missing_line(import))
        .collect();
    let no_edge = [
        External {
            loads: Loads::ForTypes,
            ..entering
        },
        External {
            means: Means::Call,
            ..entering
        },
        External {
            from: lib,
            ..entering
        },
        External {
            from: fourth,
            ..entering
        },
        External {
            package: ExternalId::new(1),
            ..entering
        },
    ]
    .map(|edge| graph.external_line(edge));
    let no_import = [
        Missing {
            loads: Loads::Later,
            ..written
        },
        Missing {
            from: lib,
            ..written
        },
        Missing {
            from: fourth,
            ..written
        },
        Missing {
            name: "pkg.lost",
            ..written
        },
    ]
    .map(|import| graph.missing_line(import));

    assert_eq!(entered, [line(2), line(21)]);
    assert_eq!(missing, [line(5), line(9)]);
    assert_eq!(no_edge, [None; 5]);
    assert_eq!(no_import, [None; 4]);
}

/// An edge whose statement moves to another line is the same edge, and keeps the other line.
///
/// Scenario: the graph of `app.py`, `lib.py` and `util.py` is frozen twice: as it is, and with each statement 30 lines further down. The edges, the edges into external packages and the missing imports of `app.py` are read from both, and each is asked its line in both.
///
/// Expected behavior:
/// - the two graphs give the same four edges, the same two edges into `httpx` and the same two missing imports, and their bytes differ;
/// - in the first the edges keep none, 7, 12 and 3, the edges into `httpx` 2 and 21, and the missing imports 5 and 9;
/// - in the second each line is 30 more, and the edge with no line still has none.
#[test]
fn an_edge_whose_statement_moves_is_the_same_edge_and_keeps_the_other_line() {
    let (first, second) = (graph(0), graph(30));
    let read = |snapshot: &Snapshot| {
        let graph: Graph<'_, Head> = Graph::of(snapshot);
        let app = graph.file("app.py").unwrap();
        let edges: Vec<_> = graph.edges_from(app).collect();
        let entering: Vec<_> = graph.externals_from(app).collect();
        let missing: Vec<_> = graph
            .missing_from(app)
            .map(|import| (import.name.to_owned(), import.loads))
            .collect();
        let mut lines: Vec<_> = edges.iter().map(|edge| graph.line(*edge)).collect();
        lines.extend(entering.iter().map(|edge| graph.external_line(*edge)));
        lines.extend(
            graph
                .missing_from(app)
                .map(|import| graph.missing_line(import)),
        );
        ((edges, entering, missing), lines)
    };

    let ((held, lines), (moved, further)) = (read(&first), read(&second));

    assert_eq!(held, moved);
    assert_eq!((held.0.len(), held.1.len(), held.2.len()), (4, 2, 2));
    assert_ne!(first.as_bytes(), second.as_bytes());
    let on = |down: u32| {
        [0, 7, 12, 3, 2, 21, 5, 9].map(|number: u32| line(number).and(line(number + down)))
    };
    assert_eq!(lines, on(0));
    assert_eq!(further, on(30));
}

/// An edge into an external package and a missing import are found by the whole of what names them: a package that stands before the one held, and a name that the one held only opens with or only opens, have no line.
///
/// Scenario: `cli.py` is given an edge into `click` at import on line 3; `web.py` one into `requests` at import on line 14, and the missing import `pkg.gone` at import on line 27, where `pkg` gives a package with no file. `web.py` is asked the line of its edge into `requests` and of an edge into `click`, the package before `requests` in the graph's order, which it does not hold; then the line of its missing import `pkg.gone`, and of four names that it does not hold: `pkg.go` and `pkg.`, with which `pkg.gone` opens, the empty name, with which every name opens, and `pkg.gone.deep`, which opens with `pkg.gone`.
///
/// Expected behavior:
/// - the edge into `requests` keeps line 14, and the missing import `pkg.gone` line 27;
/// - the edge from `web.py` into `click` has no line;
/// - each of the four names that `web.py` does not hold has no line.
#[test]
fn a_package_before_the_one_held_and_a_name_that_only_opens_the_one_held_have_no_line() {
    let at_import = Loads::AtImport;
    let mut builder = Builder::default();
    for path in ["cli.py", "web.py"] {
        builder.file(path, Kind::Source);
    }
    builder.package("pkg");
    builder.external("cli.py", "click", at_import, line(3));
    builder.external("web.py", "requests", at_import, line(14));
    builder.missing("web.py", "pkg.gone", at_import, line(27), Fails::default());
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let web = graph.file("web.py").unwrap();
    let into = |root: &str| External {
        from: web,
        package: graph.external(root).unwrap(),
        loads: at_import,
        means: Means::Statement,
    };
    let named = |name| Missing {
        from: web,
        name,
        loads: at_import,
    };

    let held = graph.external_line(into("requests"));
    let before = graph.external_line(into("click"));
    let written = graph.missing_line(named("pkg.gone"));
    let others =
        ["pkg.go", "pkg.", "", "pkg.gone.deep"].map(|name| graph.missing_line(named(name)));

    assert_eq!((held, written), (line(14), line(27)));
    assert_eq!(before, None);
    assert_eq!(others, [None; 4]);
}
