// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of an overlay on graphs made by hand: what a cut takes, what an import and a file added bring, an edge held and added, the labels and target sets that a cut empties, a cut that names no file, and a removal or a name refused.

use super::files::bytes_read;
use crate::line::numbered as line;
use crate::{
    Builder, Certainty, Graph, Head, Kind, Loads, Overlay, OverlayError, PARENT_PACKAGE, Snapshot,
};

/// The label of an import statement.
const STATEMENT: &str = "import statement";

/// The label of a folded string.
const FOLDED: &str = "folded string";

/// Returns every edge of `graph`, from each file in order, as one line:
/// its two paths, its label, its hop word, its certainty, and its line or
/// `-` for none.
fn edges(graph: &Graph<'_, Head>) -> Vec<String> {
    let mut read = Vec::new();
    for file in graph.files() {
        for edge in graph.edges_from(file) {
            let line = graph
                .line(edge)
                .map_or("-".to_owned(), |line| line.to_string());
            read.push(format!(
                "{} > {}: {}, {:?}, {:?}, {line}",
                graph.path(edge.from).unwrap(),
                graph.path(edge.to).unwrap(),
                graph.label(edge.mechanism).unwrap(),
                edge.loads,
                edge.certainty,
            ));
        }
    }
    read
}

/// Returns a graph of `a.py`, `b.py`, `c.py` and `tests/test_a.py`, frozen:
/// `a.py` loads `b.py` and `c.py` at import, certain, by an import statement
/// on line 3, and `b.py` at import, possible, by a folded string on line 5;
/// `b.py` loads `c.py` later, certain, by an import statement with no line;
/// `tests/test_a.py` loads `a.py` at import, certain, by a parent package
/// on line 1. `a.py` is in the unit `core`, and its module name is `a`.
fn graph() -> Snapshot {
    let (certain, possible) = (Certainty::Certain, Certainty::Possible);
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "c.py"] {
        builder.file(path, Kind::Source);
    }
    builder.file("tests/test_a.py", Kind::Test);
    builder.edges(
        "a.py",
        &["b.py", "c.py"],
        certain,
        Loads::AtImport,
        STATEMENT,
        line(3),
    );
    builder.edge("a.py", "b.py", possible, Loads::AtImport, FOLDED, line(5));
    builder.edge("b.py", "c.py", certain, Loads::Later, STATEMENT, None);
    builder.edge(
        "tests/test_a.py",
        "a.py",
        certain,
        Loads::AtImport,
        PARENT_PACKAGE,
        line(1),
    );
    builder.unit("core", &["a.py"]);
    builder.module("a.py", "a");
    builder.freeze().unwrap()
}

/// A cut takes every edge from one file to another, whatever its mechanism, and leaves every other edge with its line.
///
/// Scenario: the graph of four files is overlaid with a cut from `a.py` to `b.py`, which the graph joins by an import statement, certain, and by a folded string, possible; the snapshot written is opened.
///
/// Expected behavior:
/// - the graph overlaid holds three edges: `a.py` to `c.py` at import, certain, by an import statement on line 3; `b.py` to `c.py` later, certain, by an import statement with no line; and `tests/test_a.py` to `a.py` at import, certain, by a parent package on line 1;
/// - it holds no edge known by a folded string, the label of no edge left, and two labels;
/// - it holds no target set, since `a.py`'s edge row of line 3 goes to `c.py` alone;
/// - the snapshot opens as the same bytes.
#[test]
fn a_cut_takes_every_edge_from_one_file_to_another_and_leaves_the_rest() {
    let snapshot = graph();
    let base: Graph<'_, Head> = Graph::of(&snapshot);
    let mut overlay = Overlay::default();
    overlay.cut("a.py", "b.py").unwrap();

    let overlaid = base.overlaid(&overlay).unwrap();
    let graph: Graph<'_, Head> = Graph::of(&overlaid);
    let opened = Snapshot::open(overlaid.as_bytes().to_vec()).unwrap();

    assert_eq!(
        edges(&graph),
        [
            "a.py > c.py: import statement, AtImport, Certain, 3",
            "b.py > c.py: import statement, Later, Certain, -",
            "tests/test_a.py > a.py: parent package, AtImport, Certain, 1",
        ]
    );
    assert_eq!(
        (graph.mechanism(FOLDED), graph.mechanisms().len()),
        (None, 2)
    );
    assert_eq!(graph.target_set_count(), 0);
    assert_eq!(opened, overlaid);
}

/// An import added of a path that the graph does not hold adds the file, of the kind that its path gives, with no unit and no module name, among the files by its path.
///
/// Scenario: the graph of four files is overlaid with an import from `a.py` of `pkg/new.py`, which stands between `c.py` and `tests/test_a.py` by its path, and with the file `tests/test_new.py`; the snapshot written is opened.
///
/// Expected behavior:
/// - the graph overlaid holds six files, in this order: `a.py`, `b.py`, `c.py`, `pkg/new.py`, `tests/test_a.py`, `tests/test_new.py`;
/// - `pkg/new.py` is a source file and `tests/test_new.py` a test file, each in no unit and with no module name, and `tests/test_a.py` is still a test file;
/// - `a.py` is still in the unit `core` with the module name `a`;
/// - `a.py` loads, in the order of its edge rows, `b.py` by a folded string on line 5; `pkg/new.py` at import, certain, by an import statement with no line; then `b.py` and `c.py` by an import statement on line 3; and `tests/test_a.py` still loads `a.py` on line 1;
/// - the snapshot opens as the same bytes.
#[test]
fn an_import_added_of_a_path_that_the_graph_does_not_hold_adds_the_file_at_its_place() {
    let snapshot = graph();
    let base: Graph<'_, Head> = Graph::of(&snapshot);
    let mut overlay = Overlay::default();
    overlay.add("a.py", "pkg/new.py").unwrap();
    overlay.file("tests/test_new.py").unwrap();

    let overlaid = base.overlaid(&overlay).unwrap();
    let graph: Graph<'_, Head> = Graph::of(&overlaid);
    let opened = Snapshot::open(overlaid.as_bytes().to_vec()).unwrap();
    let paths: Vec<_> = graph
        .files()
        .map(|file| graph.path(file).unwrap())
        .collect();
    let said = |path: &str| {
        let file = graph.file(path).unwrap();
        let unit = graph.unit_of(file).and_then(|unit| graph.unit_name(unit));
        (graph.kind(file).unwrap(), unit, graph.module(file))
    };
    let edges = edges(&graph);

    assert_eq!(
        paths,
        [
            "a.py",
            "b.py",
            "c.py",
            "pkg/new.py",
            "tests/test_a.py",
            "tests/test_new.py"
        ]
    );
    assert_eq!(said("pkg/new.py"), (Kind::Source, None, None));
    assert_eq!(said("tests/test_new.py"), (Kind::Test, None, None));
    assert_eq!(said("tests/test_a.py"), (Kind::Test, None, None));
    assert_eq!(said("a.py"), (Kind::Source, Some("core"), Some("a")));
    assert_eq!(
        edges[..4],
        [
            "a.py > b.py: folded string, AtImport, Possible, 5",
            "a.py > pkg/new.py: import statement, AtImport, Certain, -",
            "a.py > b.py: import statement, AtImport, Certain, 3",
            "a.py > c.py: import statement, AtImport, Certain, 3",
        ]
    );
    assert_eq!(
        edges.last().map(String::as_str),
        Some("tests/test_a.py > a.py: parent package, AtImport, Certain, 1")
    );
    assert_eq!(opened, overlaid);
}

/// An import added where the graph holds the edge keeps it certain, and with the line that a freeze keeps of an edge given twice.
///
/// Scenario: two graphs of `x.py` and `y.py`, frozen: in the first, `x.py` loads `y.py` at import by an import statement, possible, on line 7; in the second, the same edge is certain. Each is overlaid with an import from `x.py` of `y.py`.
///
/// Expected behavior:
/// - over the first, the edge is certain, with no line: the certain one of the two is kept, and it was added with none;
/// - over the second, the edge is certain on line 7, and the snapshot written is the graph's own bytes.
#[test]
fn an_import_added_where_the_graph_holds_the_edge_keeps_the_edge_that_a_freeze_keeps() {
    let held = |certainty| {
        let mut builder = Builder::default();
        builder.file("x.py", Kind::Source);
        builder.file("y.py", Kind::Source);
        builder.edge(
            "x.py",
            "y.py",
            certainty,
            Loads::AtImport,
            STATEMENT,
            line(7),
        );
        builder.freeze().unwrap()
    };
    let mut overlay = Overlay::default();
    overlay.add("x.py", "y.py").unwrap();
    let (possible, certain) = (held(Certainty::Possible), held(Certainty::Certain));

    let over_possible = Graph::<Head>::of(&possible).overlaid(&overlay).unwrap();
    let over_certain = Graph::<Head>::of(&certain).overlaid(&overlay).unwrap();

    assert_eq!(
        edges(&Graph::of(&over_possible)),
        ["x.py > y.py: import statement, AtImport, Certain, -"]
    );
    assert_eq!(
        edges(&Graph::of(&over_certain)),
        ["x.py > y.py: import statement, AtImport, Certain, 7"]
    );
    assert_eq!(over_certain.as_bytes(), certain.as_bytes());
}

/// An import added to a graph whose edges no import statement gives brings the label of an import statement, among the labels by its text.
///
/// Scenario: a graph of `x.py` and `y.py` whose one edge, from `x.py` to `y.py`, is known by a parent package, is overlaid with an import from `y.py` of `x.py`.
///
/// Expected behavior:
/// - the graph overlaid holds two labels, an import statement's and then a parent package's;
/// - `x.py` loads `y.py` by a parent package, and `y.py` loads `x.py` by an import statement.
#[test]
fn an_import_added_brings_the_label_of_an_import_statement_at_its_place() {
    let mut builder = Builder::default();
    builder.file("x.py", Kind::Source);
    builder.file("y.py", Kind::Source);
    builder.edge(
        "x.py",
        "y.py",
        Certainty::Certain,
        Loads::AtImport,
        PARENT_PACKAGE,
        None,
    );
    let snapshot = builder.freeze().unwrap();
    let mut overlay = Overlay::default();
    overlay.add("y.py", "x.py").unwrap();

    let overlaid = Graph::<Head>::of(&snapshot).overlaid(&overlay).unwrap();
    let graph: Graph<'_, Head> = Graph::of(&overlaid);
    let labels: Vec<_> = graph
        .mechanisms()
        .map(|label| graph.label(label).unwrap())
        .collect();

    assert_eq!(labels, [STATEMENT, PARENT_PACKAGE]);
    assert_eq!(
        edges(&graph),
        [
            "x.py > y.py: parent package, AtImport, Certain, -",
            "y.py > x.py: import statement, AtImport, Certain, -",
        ]
    );
}

/// A cut that names a path at which the graph holds no file is refused with that path, the first of the cuts in their order.
///
/// Scenario: the graph of four files is overlaid three ways: with a cut from `a.py` to `gone.py`; with a cut from `0.py` to `gone.py`, which names two paths of no file; and with the cut from `a.py` to `gone.py` beside a cut from `a.py` to `b.py`, which names two files, and an import added of `gone.py`.
///
/// Expected behavior:
/// - the first is refused as a cut that names `gone.py`;
/// - the second as one that names `0.py`, the path that it goes from;
/// - the third as one that names `gone.py`: a path that an import adds is no file that a cut may name.
#[test]
fn a_cut_that_names_no_file_of_the_graph_is_refused_with_its_path() {
    let snapshot = graph();
    let base: Graph<'_, Head> = Graph::of(&snapshot);
    let refused = |cuts: &[(&str, &str)], adds: &[(&str, &str)]| {
        let mut overlay = Overlay::default();
        for (from, to) in cuts {
            overlay.cut(from, to).unwrap();
        }
        for (from, to) in adds {
            overlay.add(from, to).unwrap();
        }
        base.overlaid(&overlay).unwrap_err()
    };
    let no_file = |path: &str| OverlayError::NoFile {
        path: path.to_owned(),
    };

    assert_eq!(refused(&[("a.py", "gone.py")], &[]), no_file("gone.py"));
    assert_eq!(refused(&[("0.py", "gone.py")], &[]), no_file("0.py"));
    assert_eq!(
        refused(
            &[("a.py", "gone.py"), ("a.py", "b.py")],
            &[("a.py", "gone.py")]
        ),
        no_file("gone.py")
    );
}

/// A file removed that the graph does not hold, or that the overlay names besides, is refused where the overlay is written, and a name that is no dotted name as it is said.
///
/// Scenario: the graph of four files is overlaid three ways: removing `gone.py`, which it does not hold; removing `b.py` and cutting from `a.py` to it; and removing `c.py` and giving the name `a` the file `c.py`. Then a module name and a name's giving are said with each of four texts that are no dotted names: the empty text, `.a`, `a.` and `a..b`.
///
/// Expected behavior:
/// - the first is refused as a removal that names no file, `gone.py`;
/// - the second and the third as a path removed and named besides, `b.py` and `c.py`;
/// - each of the eight texts is refused as no name as it is said, and the overlay assumes nothing after them.
#[test]
fn a_file_removed_that_the_graph_lacks_or_that_the_overlay_names_besides_is_refused() {
    let snapshot = graph();
    let base: Graph<'_, Head> = Graph::of(&snapshot);
    let mut lacking = Overlay::default();
    lacking.remove("gone.py").unwrap();
    let mut cut = Overlay::default();
    cut.remove("b.py").unwrap();
    cut.cut("a.py", "b.py").unwrap();
    let mut given = Overlay::default();
    given.remove("c.py").unwrap();
    let files = std::collections::BTreeSet::from(["c.py".to_owned()]);
    given.gives("a", crate::Gives::Files(files)).unwrap();
    let mut said = Overlay::default();

    let refusals = [&lacking, &cut, &given].map(|overlay| base.overlaid(overlay).unwrap_err());
    let no_names: Vec<_> = ["", ".a", "a.", "a..b"]
        .into_iter()
        .flat_map(|text| {
            [
                said.module("a.py", Some(text)),
                said.gives(text, crate::Gives::Package),
            ]
        })
        .collect();

    let removed = |path: &str| OverlayError::Removed {
        path: path.to_owned(),
    };
    let expected = [
        OverlayError::NoFile {
            path: "gone.py".to_owned(),
        },
        removed("b.py"),
        removed("c.py"),
    ];
    assert_eq!(refusals, expected);
    let no_name = |name: &str| {
        Err(OverlayError::NoName {
            name: name.to_owned(),
        })
    };
    let names = ["", "", ".a", ".a", "a.", "a.", "a..b", "a..b"];
    assert_eq!(no_names, names.map(no_name).to_vec());
    assert!(said.is_empty());
}

/// A path that is no path of a file of a codebase is refused as it is said, with the path, and the overlay is left as it was.
///
/// Scenario: an overlay is asked to cut from `a.py`, to add an import from `a.py`, and to add a file, each with one of seven texts that name no file: the empty text, `/abs.py`, `../up.py`, `a//b.py`, `a/./b.py`, `pkg/`, and `a` with the byte 0 and `.py`.
///
/// Expected behavior:
/// - each of the 21 is refused as no path, naming the text as it was said;
/// - the overlay assumes nothing after them.
#[test]
fn a_path_that_is_no_path_of_a_file_is_refused_as_it_is_said() {
    let texts = [
        "", "/abs.py", "../up.py", "a//b.py", "a/./b.py", "pkg/", "a\0.py",
    ];
    let mut overlay = Overlay::default();
    let no_path = |path: &str| {
        Err(OverlayError::NoPath {
            path: path.to_owned(),
        })
    };

    for text in texts {
        assert_eq!(overlay.cut("a.py", text), no_path(text), "{text:?}");
        assert_eq!(overlay.add("a.py", text), no_path(text), "{text:?}");
        assert_eq!(overlay.file(text), no_path(text), "{text:?}");
    }
    assert!(overlay.is_empty());
}

/// A path added and a file of the graph overlaid that stand one inside the other are refused where the overlay is written, with both paths.
///
/// Scenario: the graph of four files, `tests/test_a.py` among them, is overlaid four ways: with the file `tests`, a folder that holds `tests/test_a.py`; with an import from `b.py` of `a.py/x.py`, under the file `a.py`; with the files `new` and `new/x.py`, which both stand added; and with the files `a\tb` and `a\tb/x.py`, a tab in their first name.
///
/// Expected behavior:
/// - the first is refused as `tests` beside `tests/test_a.py`;
/// - the second as `a.py/x.py` beside `a.py`;
/// - the third as `new` beside `new/x.py`;
/// - the fourth with a message that gives both paths escaped, `a\\tb` and `a\\tb/x.py`.
#[test]
fn a_file_and_a_folder_at_one_path_are_refused_where_the_overlay_is_written() {
    let snapshot = graph();
    let base: Graph<'_, Head> = Graph::of(&snapshot);
    let refused = |files: &[&str], adds: &[(&str, &str)]| {
        let mut overlay = Overlay::default();
        for path in files {
            overlay.file(path).unwrap();
        }
        for (from, to) in adds {
            overlay.add(from, to).unwrap();
        }
        base.overlaid(&overlay).unwrap_err()
    };
    let nested = |path: &str, other: &str| OverlayError::Nested {
        path: path.to_owned(),
        other: other.to_owned(),
    };

    assert_eq!(refused(&["tests"], &[]), nested("tests", "tests/test_a.py"));
    assert_eq!(
        refused(&[], &[("b.py", "a.py/x.py")]),
        nested("a.py/x.py", "a.py")
    );
    assert_eq!(
        refused(&["new", "new/x.py"], &[]),
        nested("new", "new/x.py")
    );
    let message = refused(&["a\tb", "a\tb/x.py"], &[]).to_string();
    assert!(message.contains("`a\\tb`"), "{message}");
    assert!(message.contains("`a\\tb/x.py`"), "{message}");
}

/// The search for nested paths reads the bytes of the paths a number of times that grows with the logarithm of the files, and never with the files or with a path's depth.
///
/// Scenario: the graph of four files is overlaid twice, the count of bytes read by the search started afresh each time: with 4,096 files added side by side, `q/00000.py` to `q/04095.py`; and with one file added at the depth of 20,000 folders, `x/x/…/x/y.py`.
///
/// Expected behavior:
/// - each overlay is written;
/// - for each, the bytes read are at most the bytes of the paths of the graph overlaid, each with one byte for its end, times twice the sum of 2 and the base-2 logarithm of its files: a search that compared each path added with every other, or each folder above a path with the whole path to it, reads thousands of times more.
#[test]
fn the_search_for_nested_paths_reads_each_path_a_logarithmic_number_of_times() {
    let snapshot = graph();
    let base: Graph<'_, Head> = Graph::of(&snapshot);
    let held = ["a.py", "b.py", "c.py", "tests/test_a.py"];
    let side_by_side: Vec<String> = (0..4096).map(|file| format!("q/{file:05}.py")).collect();
    let deep = vec![format!("{}y.py", "x/".repeat(20_000))];

    for added in [side_by_side, deep] {
        let mut overlay = Overlay::default();
        for path in &added {
            overlay.file(path).unwrap();
        }
        let _ = bytes_read();
        base.overlaid(&overlay).unwrap();
        let read = bytes_read();

        let paths = held.iter().copied().chain(added.iter().map(String::as_str));
        let bytes: usize = paths.map(|path| path.len() + 1).sum();
        let files = held.len() + added.len();
        let bound = bytes * 2 * (files.ilog2() as usize + 2);
        assert!(read <= bound, "{read} bytes read, at most {bound}");
    }
}
