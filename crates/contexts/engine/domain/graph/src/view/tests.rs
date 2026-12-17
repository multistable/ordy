// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the view: what each point includes, the edges that a view follows, and the components of a view with their order; `closure.rs` its components numbered sinks first and its closure; `cut.rs` a view given a second cut; `joined.rs` a view whose sets of files are joined.

use crate::{Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Snapshot};

mod closure;
mod cut;
mod joined;

/// The first label that these tests give their edges, in the labels' order.
const STATEMENT: &str = "import statement";

/// The second.
const PACKAGE: &str = "parent package";

/// Returns the paths of each component of `graph` read at `certainty` and
/// following `followed`, as the view lists them.
fn components(
    graph: &Graph<'_, Head>,
    certainty: Certainty,
    followed: &Followed,
) -> Vec<Vec<String>> {
    let found = graph.view(certainty, followed).components();
    let path = |file: &_| graph.path(*file).unwrap().to_owned();
    found
        .iter()
        .map(|files| files.iter().map(path).collect())
        .collect()
}

/// Returns `components` written as text: the files of each joined by a
/// space, and the components by ` | `.
fn written(components: &[Vec<String>]) -> String {
    let joined: Vec<String> = components.iter().map(|files| files.join(" ")).collect();
    joined.join(" | ")
}

/// A point includes the hop words up to it, and no other.
///
/// Scenario: the members are the nine pairs of a point and a hop word, each asked whether the point includes the hop word.
///
/// Expected behavior:
/// - `at-import` includes at import, and neither later nor for types only;
/// - `loaded` includes at import and later, and not for types only;
/// - `mentioned` includes all three.
#[test]
fn a_point_includes_the_hop_words_up_to_it_and_no_other() {
    let hop_words = [Loads::AtImport, Loads::Later, Loads::ForTypes];

    let included = |point: Point| hop_words.map(|loads| point.includes(loads));

    assert_eq!(included(Point::AtImport), [true, false, false]);
    assert_eq!(included(Point::Loaded), [true, true, false]);
    assert_eq!(included(Point::Mentioned), [true, true, true]);
}

/// Returns a graph of one source file, `a.py`, with an edge to each of six
/// files, frozen: to `b.py` certain at import by an import statement; to
/// `c.py` possible at import by an import statement; to `d.py` certain
/// later by an import statement; to `e.py` certain for types only by an
/// import statement; to `f.py` certain at import by a parent package; and
/// to `t.py`, a test file, certain at import by an import statement.
fn star() -> Snapshot {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "c.py", "d.py", "e.py", "f.py"] {
        builder.file(path, Kind::Source);
    }
    builder.file("t.py", Kind::Test);
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Certain,
        Loads::AtImport,
        STATEMENT,
        None,
    );
    builder.edge(
        "a.py",
        "c.py",
        Certainty::Possible,
        Loads::AtImport,
        STATEMENT,
        None,
    );
    builder.edge(
        "a.py",
        "d.py",
        Certainty::Certain,
        Loads::Later,
        STATEMENT,
        None,
    );
    builder.edge(
        "a.py",
        "e.py",
        Certainty::Certain,
        Loads::ForTypes,
        STATEMENT,
        None,
    );
    builder.edge(
        "a.py",
        "f.py",
        Certainty::Certain,
        Loads::AtImport,
        PACKAGE,
        None,
    );
    builder.edge(
        "a.py",
        "t.py",
        Certainty::Certain,
        Loads::AtImport,
        STATEMENT,
        None,
    );
    builder.freeze().unwrap()
}

/// A view follows an edge by its certainty, its hop word and its mechanism.
///
/// Scenario: in the graph of `a.py` with an edge to each of six files, each edge differing from the first in one thing, the edges that go from `a.py` are read on nine views: the certain graph and the possible one up to `mentioned`; the certain graph up to `at-import` and up to `loaded`; the certain graph up to `mentioned` naming `import statement`, naming `parent package`, naming both, naming `folded string`, which no edge of the graph is known by, and naming it with `parent package`; and the edges that go to `c.py` on the first two.
///
/// Expected behavior:
/// - the certain graph follows the edges to `b.py`, `d.py`, `e.py`, `f.py` and `t.py`, and the possible graph the one to `c.py` too;
/// - up to `at-import` the certain graph follows those to `b.py`, `f.py` and `t.py`, and up to `loaded` the one to `d.py` too;
/// - naming `import statement` leaves out the edge to `f.py`, naming `parent package` follows it alone, and naming both follows all five;
/// - naming a label that no edge is known by follows no edge, and naming it with `parent package` follows the edge to `f.py` alone;
/// - the edge to `c.py` is followed to it on the possible graph, and not on the certain graph.
#[test]
fn a_view_follows_an_edge_by_its_certainty_its_hop_word_and_its_mechanism() {
    let snapshot = star();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let a = graph.file("a.py").unwrap();
    let c = graph.file("c.py").unwrap();
    let targets = |certainty, followed: &Followed| -> String {
        let view = graph.view(certainty, followed);
        let mut paths: Vec<_> = view
            .edges_from(a)
            .map(|edge| graph.path(edge.to).unwrap())
            .collect();
        paths.sort_unstable();
        paths.join(" ")
    };
    let certain = |followed: &Followed| targets(Certainty::Certain, followed);
    let every = Followed::up_to(Point::Mentioned);
    let naming = |labels: &[&str]| Followed::naming(Point::Mentioned, labels);

    let sources = |certainty| graph.view(certainty, &every).edges_to(c).count();

    assert_eq!(certain(&every), "b.py d.py e.py f.py t.py");
    assert_eq!(
        targets(Certainty::Possible, &every),
        "b.py c.py d.py e.py f.py t.py"
    );
    assert_eq!(certain(&Followed::up_to(Point::AtImport)), "b.py f.py t.py");
    assert_eq!(
        certain(&Followed::up_to(Point::Loaded)),
        "b.py d.py f.py t.py"
    );
    assert_eq!(certain(&naming(&[STATEMENT])), "b.py d.py e.py t.py");
    assert_eq!(certain(&naming(&[PACKAGE])), "f.py");
    assert_eq!(
        certain(&naming(&[PACKAGE, STATEMENT])),
        "b.py d.py e.py f.py t.py"
    );
    assert_eq!(certain(&naming(&["folded string"])), "");
    assert_eq!(certain(&naming(&["folded string", PACKAGE])), "f.py");
    assert_eq!(sources(Certainty::Possible), 1);
    assert_eq!(sources(Certainty::Certain), 0);
}

/// A view of the source files follows no edge that goes to a test file or from one.
///
/// Scenario: a source file `a.py` and a test file `t.py` each load the other, certainly and at import; the edges at each are read on the certain graph up to `mentioned`, and on the same view of the source files alone.
///
/// Expected behavior:
/// - the view follows one edge from `a.py` and one to it;
/// - the view of the source files follows none from `a.py`, none to it, and none from `t.py`;
/// - the view's components are the two files together, and those of the view of the source files are each file alone.
#[test]
fn a_view_of_the_source_files_follows_no_edge_that_goes_to_a_test_file_or_from_one() {
    let mut builder = Builder::default();
    builder.file("a.py", Kind::Source);
    builder.file("t.py", Kind::Test);
    builder.edge(
        "a.py",
        "t.py",
        Certainty::Certain,
        Loads::AtImport,
        STATEMENT,
        None,
    );
    builder.edge(
        "t.py",
        "a.py",
        Certainty::Certain,
        Loads::AtImport,
        STATEMENT,
        None,
    );
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let [a, t] = ["a.py", "t.py"].map(|path| graph.file(path).unwrap());

    let whole = graph.view(Certainty::Certain, &Followed::up_to(Point::Mentioned));
    let sources = whole.clone().sources();

    assert_eq!(
        (whole.edges_from(a).count(), whole.edges_to(a).count()),
        (1, 1)
    );
    assert_eq!(
        (sources.edges_from(a).count(), sources.edges_to(a).count()),
        (0, 0)
    );
    assert_eq!(sources.edges_from(t).count(), 0);
    let paths = |files: &[_]| -> Vec<_> {
        files
            .iter()
            .map(|file| graph.path(*file).unwrap())
            .collect()
    };
    let listed = |view: &crate::View<'_, Head>| -> Vec<Vec<&str>> {
        view.components().iter().map(paths).collect()
    };
    assert_eq!(listed(&whole), [vec!["a.py", "t.py"]]);
    assert_eq!(listed(&sources), [vec!["a.py"], vec!["t.py"]]);
}

/// Returns a graph of eight files given out of their order, frozen, each
/// edge certain, at import and by an import statement: `b.py`, `e.py` and
/// `g.py` load one another in a ring, `b.py` to `g.py` to `e.py` to
/// `b.py`; `c.py` and `d.py` load each other; `a.py` loads `b.py`; `e.py`
/// loads `c.py`; `f.py` loads itself; and `h.py` has no edge.
fn rings() -> Snapshot {
    let mut builder = Builder::default();
    for path in [
        "h.py", "c.py", "g.py", "a.py", "e.py", "b.py", "f.py", "d.py",
    ] {
        builder.file(path, Kind::Source);
    }
    for (from, to) in [
        ("g.py", "e.py"),
        ("d.py", "c.py"),
        ("f.py", "f.py"),
        ("e.py", "c.py"),
        ("b.py", "g.py"),
        ("a.py", "b.py"),
        ("c.py", "d.py"),
        ("e.py", "b.py"),
    ] {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            STATEMENT,
            None,
        );
    }
    builder.freeze().unwrap()
}

/// The components of a view stand by their first paths, each with its files in the order of their paths.
///
/// Scenario: in the graph of eight files, a ring of three, a pair that load each other, a file that loads into the ring, a file that loads itself and a file with no edge, the components are read on the certain graph up to `mentioned`; then the component of each of four files is asked, and of a file of a larger graph.
///
/// Expected behavior:
/// - the components are 5, and are not empty: `a.py` alone; `b.py`, `e.py` and `g.py`; `c.py` and `d.py`; `f.py` alone, though it loads itself; and `h.py` alone;
/// - the component of `g.py` is `b.py`, `e.py` and `g.py`, that of `d.py` is `c.py` and `d.py`, and those of `a.py` and `h.py` are each the file alone;
/// - a file that the graph does not hold has no component.
#[test]
fn the_components_of_a_view_stand_by_their_first_paths_each_in_the_order_of_its_paths() {
    let snapshot = rings();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let every = Followed::up_to(Point::Mentioned);

    let found = graph.view(Certainty::Certain, &every).components();

    assert_eq!((found.len(), found.is_empty()), (5, false));
    assert_eq!(
        written(&components(&graph, Certainty::Certain, &every)),
        "a.py | b.py e.py g.py | c.py d.py | f.py | h.py"
    );
    let of = |path| -> Vec<_> {
        let files = found.of(graph.file(path).unwrap()).unwrap();
        files
            .iter()
            .map(|file| graph.path(*file).unwrap())
            .collect()
    };
    assert_eq!(of("g.py"), ["b.py", "e.py", "g.py"]);
    assert_eq!(of("d.py"), ["c.py", "d.py"]);
    assert_eq!((of("a.py"), of("h.py")), (vec!["a.py"], vec!["h.py"]));
    let larger = star();
    let stranger = Graph::<Head>::of(&larger).files().last().unwrap();
    let mut smaller = Builder::default();
    smaller.file("a.py", Kind::Source);
    let smaller = smaller.freeze().unwrap();
    let alone = Graph::<Head>::of(&smaller)
        .view(Certainty::Certain, &every)
        .components();
    assert_eq!(alone.of(stranger), None);
}

/// Two files are in one component only where the view follows a route each way.
///
/// Scenario: `a.py` loads `b.py` certainly, at import, by an import statement; `b.py` loads `a.py` back by three edges in three graphs: later, in the first; possibly, in the second; by a parent package, in the third. The components of each graph are read on the view that does not follow the edge back, and on the view that does.
///
/// Expected behavior:
/// - with the edge back later, the two files are apart up to `at-import`, and together up to `loaded`;
/// - with the edge back possible, they are apart on the certain graph, and together on the possible graph;
/// - with the edge back by a parent package, they are apart naming `import statement`, and together naming none.
#[test]
fn two_files_are_in_one_component_only_where_the_view_follows_a_route_each_way() {
    let back = |certainty, loads, label| {
        let mut builder = Builder::default();
        builder.file("a.py", Kind::Source);
        builder.file("b.py", Kind::Source);
        builder.edge(
            "a.py",
            "b.py",
            Certainty::Certain,
            Loads::AtImport,
            STATEMENT,
            None,
        );
        builder.edge("b.py", "a.py", certainty, loads, label, None);
        builder.freeze().unwrap()
    };
    let read = |snapshot: &Snapshot, certainty, followed: &Followed| {
        written(&components(&Graph::of(snapshot), certainty, followed))
    };
    let (apart, together) = ("a.py | b.py", "a.py b.py");
    let at_import = Followed::up_to(Point::AtImport);

    let later = back(Certainty::Certain, Loads::Later, STATEMENT);
    let possible = back(Certainty::Possible, Loads::AtImport, STATEMENT);
    let package = back(Certainty::Certain, Loads::AtImport, PACKAGE);

    assert_eq!(read(&later, Certainty::Certain, &at_import), apart);
    assert_eq!(
        read(&later, Certainty::Certain, &Followed::up_to(Point::Loaded)),
        together
    );
    assert_eq!(read(&possible, Certainty::Certain, &at_import), apart);
    assert_eq!(read(&possible, Certainty::Possible, &at_import), together);
    let statements = Followed::naming(Point::AtImport, &[STATEMENT]);
    assert_eq!(read(&package, Certainty::Certain, &statements), apart);
    assert_eq!(read(&package, Certainty::Certain, &at_import), together);
}

/// A graph of no file has no component.
///
/// Scenario: a builder that was given nothing is frozen, and the components of its graph are read.
///
/// Expected behavior:
/// - there is no component: the count is 0, the list is empty, and it says that it is empty.
#[test]
fn a_graph_of_no_file_has_no_component() {
    let snapshot = Builder::default().freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let found = graph
        .view(Certainty::Possible, &Followed::up_to(Point::Mentioned))
        .components();

    assert_eq!(
        (found.len(), found.iter().count(), found.is_empty()),
        (0, 0, true)
    );
}

/// A long line of files that each load the next is as many components, and closed into a ring it is one.
///
/// Scenario: 20,000 files each load the next, in a line too long for a walk that calls itself once for each file; the components are read, then read again with one edge more, from the last file back to the first.
///
/// Expected behavior:
/// - the line is 20,000 components, each of one file;
/// - the ring is one component of 20,000 files, in the order of their paths.
#[test]
fn a_long_line_of_files_is_as_many_components_and_closed_into_a_ring_it_is_one() {
    let paths: Vec<String> = (0..20_000).map(|file| format!("f{file:05}.py")).collect();
    let chained = |closed: bool| {
        let mut builder = Builder::default();
        for path in &paths {
            builder.file(path, Kind::Source);
        }
        for pair in paths.windows(2) {
            builder.edge(
                &pair[0],
                &pair[1],
                Certainty::Certain,
                Loads::AtImport,
                STATEMENT,
                None,
            );
        }
        if closed {
            builder.edge(
                &paths[19_999],
                &paths[0],
                Certainty::Certain,
                Loads::AtImport,
                STATEMENT,
                None,
            );
        }
        builder.freeze().unwrap()
    };
    let every = Followed::up_to(Point::Mentioned);

    let line = components(&Graph::of(&chained(false)), Certainty::Certain, &every);
    let ring = components(&Graph::of(&chained(true)), Certainty::Certain, &every);

    assert_eq!(line.len(), 20_000);
    assert!(line.iter().all(|files| files.len() == 1));
    assert_eq!(ring, [paths]);
}

/// A file with many edges, each to a file that loads it back, is one component with them all.
///
/// Scenario: one file loads each of 50,000 others, and each of them loads it back. The first walk comes back to the one file 50,000 times; a walk that read its edges again from their start on each return would take a number of steps that grows with the square of 50,000, and would not end inside a test's time.
///
/// Expected behavior:
/// - the components are 1, of 50,001 files.
#[test]
fn a_file_with_many_edges_each_to_a_file_that_loads_it_back_is_one_component_with_them_all() {
    let mut builder = Builder::default();
    builder.file("hub.py", Kind::Source);
    for leaf in 0..50_000 {
        let leaf = format!("leaf{leaf:05}.py");
        builder.file(&leaf, Kind::Source);
        builder.edge(
            "hub.py",
            &leaf,
            Certainty::Certain,
            Loads::AtImport,
            STATEMENT,
            None,
        );
        builder.edge(
            &leaf,
            "hub.py",
            Certainty::Certain,
            Loads::AtImport,
            STATEMENT,
            None,
        );
    }
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let found = graph
        .view(Certainty::Certain, &Followed::up_to(Point::Mentioned))
        .components();

    let sizes: Vec<usize> = found.iter().map(<[_]>::len).collect();
    assert_eq!(sizes, [50_001]);
}
