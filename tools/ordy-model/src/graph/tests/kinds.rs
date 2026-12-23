// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a file's kind and of what a file names, each against a statement of `docs/spec/graph.md`.

use crate::graph::{
    Certainty, Edge, Edges, External, Files, Graph, IMPORT_STATEMENT, Kind, Loads, Malformed,
    Means, Point, Unit, unit_graph,
};

use Certainty::{Certain, Possible};

use super::set;

/// Returns the pairs `pairs` as a set of edges.
fn pairs(pairs: &[(&str, &str)]) -> Edges {
    pairs
        .iter()
        .map(|&(from, to)| (from.to_owned(), to.to_owned()))
        .collect()
}

/// A file is a source file unless the graph gives it as a test file, and a test file that is no file of the graph makes no graph.
///
/// Scenario: the graph of `a` and `b` is asked the kind of each, then given `b` as a test file and asked again, and its files of each kind; then given `c`, which it lacks, as a test file.
///
/// Expected behavior:
/// - with no test file given, `a` and `b` are source files and no file is a test file;
/// - with `b` given, `a` is a source file and `b` a test file, the source files `a` alone and the test files `b` alone;
/// - `c` given as a test file makes no graph, and `c` is named.
#[test]
fn a_file_is_a_source_file_unless_the_graph_gives_it_as_a_test_file() {
    let graph = Graph::new(
        ["a", "b"].map(str::to_owned).to_vec(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap();

    let tested = graph.clone().with_tests(vec!["b".to_owned()]).unwrap();
    let stray = graph.clone().with_tests(vec!["c".to_owned()]);

    assert_eq!(
        (graph.kind("a"), graph.kind("b")),
        (Kind::Source, Kind::Source)
    );
    assert_eq!(graph.files_of(Kind::Test), Files::new());
    assert_eq!(
        (tested.kind("a"), tested.kind("b")),
        (Kind::Source, Kind::Test)
    );
    assert_eq!(
        (tested.files_of(Kind::Source), tested.files_of(Kind::Test)),
        (set(&["a"]), set(&["b"]))
    );
    assert_eq!(stray, Err(Malformed::Test("c".to_owned())));
}

/// The graph of a graph's source files holds no test file and no edge from or to one, and each unit keeps its source files.
///
/// Scenario: the files `a`, `b` and the test file `t`, the edges `a` to `t`, `t` to `b` and `a` to `b`, and the unit `u` holding `a` and `t`, are read as their source files alone.
///
/// Expected behavior:
/// - its files are `a` and `b`, and none is a test file;
/// - its one edge is `a` to `b`;
/// - its unit `u` holds `a` alone.
#[test]
fn the_graph_of_its_source_files_holds_no_test_file_and_no_edge_of_one() {
    let graph = Graph::new(
        ["a", "b", "t"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("a", "t", Certain),
            Edge::new("t", "b", Certain),
            Edge::new("a", "b", Certain),
        ],
        vec![Unit::new("u", &["a", "t"])],
    )
    .and_then(|graph| graph.with_tests(vec!["t".to_owned()]))
    .unwrap();

    let sources = graph.sources();

    assert_eq!(
        (sources.files(), sources.tests()),
        (&["a".to_owned(), "b".to_owned()][..], &[][..])
    );
    assert_eq!(sources.view(Possible), pairs(&[("a", "b")]));
    assert_eq!(sources.units(), [Unit::new("u", &["a"])]);
}

/// The graph of some of a graph's files holds those files alone, each of its kind, the edges between them, the edges into external packages from them, and each unit with its files among them.
///
/// Scenario: the files `a`, `b`, `c` and the test file `t`, the edges `a` to `t`, `t` to `b`, `a` to `c` and `c` to `b`, the edges into the external packages `requests` from `a` and `yaml` from `c`, and the unit `u` holding `a`, `c` and `t`, are read as the files `a`, `b`, `t` and `z`, which the graph lacks, alone.
///
/// Expected behavior:
/// - its files are `a`, `b` and `t`, in the order given, and `t` is its one test file;
/// - its edges are `a` to `t` and `t` to `b`: neither edge of `c` is kept;
/// - its one edge into an external package is `a`'s into `requests`: `c`'s into `yaml` is not kept;
/// - its unit `u` holds `a` and `t`.
#[test]
fn the_graph_of_some_of_its_files_holds_them_alone_each_of_its_kind() {
    let graph = Graph::new(
        ["a", "b", "c", "t"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("a", "t", Certain),
            Edge::new("t", "b", Certain),
            Edge::new("a", "c", Certain),
            Edge::new("c", "b", Certain),
        ],
        vec![Unit::new("u", &["a", "c", "t"])],
    )
    .and_then(|graph| graph.with_tests(vec!["t".to_owned()]))
    .and_then(|graph| graph.with_externals(vec![outward("a", "requests"), outward("c", "yaml")]))
    .unwrap();
    let some = ["a", "b", "t", "z"]
        .map(str::to_owned)
        .into_iter()
        .collect();

    let within = graph.within(&some);

    assert_eq!(
        (within.files(), within.tests()),
        (
            &["a".to_owned(), "b".to_owned(), "t".to_owned()][..],
            &["t".to_owned()][..]
        )
    );
    assert_eq!(within.view(Possible), pairs(&[("a", "t"), ("t", "b")]));
    assert_eq!(within.externals(), [outward("a", "requests")]);
    assert_eq!(within.units(), [Unit::new("u", &["a", "t"])]);
}

/// Returns the edge into the external package `package` from `file`, at
/// import.
fn outward(file: &str, package: &str) -> External {
    External {
        file: file.to_owned(),
        package: package.to_owned(),
        loads: Loads::AtImport,
        means: Means::Statement,
    }
}

/// A file names by its edges by an import statement whose hop word the point includes, of their certainty, and never by a parent package or another mechanism.
///
/// Scenario: `a` loads `b` at import, certainly, `c` later, possibly, and names `d` for types only, each by an import statement; it loads `e` by a parent package and `f` by a folded string. What the graph's files name is read up to `mentioned` on the possible and on the certain graph, and on the possible graph up to `loaded` and up to `at-import`.
///
/// Expected behavior:
/// - up to `mentioned`, on the possible graph `a` names `b`, `c` and `d`, and neither `e` nor `f`;
/// - up to `mentioned`, on the certain graph it names `b` and `d`;
/// - up to `loaded` it names `b` and `c`, and up to `at-import` `b` alone.
#[test]
fn a_file_names_by_its_edges_by_an_import_statement_of_every_hop_word() {
    let graph = Graph::new(
        ["a", "b", "c", "d", "e", "f"].map(str::to_owned).to_vec(),
        vec![
            Edge::known("a", "b", Certain, Loads::AtImport, IMPORT_STATEMENT),
            Edge::known("a", "c", Possible, Loads::Later, IMPORT_STATEMENT),
            Edge::known("a", "d", Certain, Loads::ForTypes, IMPORT_STATEMENT),
            Edge::known("a", "e", Certain, Loads::AtImport, "parent package"),
            Edge::known("a", "f", Certain, Loads::AtImport, "folded string"),
        ],
        Vec::new(),
    )
    .unwrap();

    let possible = graph.named(Possible, Point::Mentioned);
    let certain = graph.named(Certain, Point::Mentioned);
    let loaded = graph.named(Possible, Point::Loaded);
    let at_import = graph.named(Possible, Point::AtImport);

    assert_eq!(possible, pairs(&[("a", "b"), ("a", "c"), ("a", "d")]));
    assert_eq!(certain, pairs(&[("a", "b"), ("a", "d")]));
    assert_eq!(
        (loaded, at_import),
        (pairs(&[("a", "b"), ("a", "c")]), pairs(&[("a", "b")]))
    );
}

/// What a file names on the graph, it names on the unit graph, an import inside a unit making each of its files name each, and a join that stands for no import names nothing.
///
/// Scenario: the unit `u` holds `a` and `b`, and `c` is in none; `b` names `c` by an import statement and `a` loads `c` by a parent package. What the files of its unit graph name is read on the possible graph up to `mentioned`; then the unit `v` of `a`, `b` and `c` is given, `a` naming `b`.
///
/// Expected behavior:
/// - on the first unit graph `a` and `b` each name `c`, by `b`'s import statement, and no file names a file of its own unit;
/// - on the second, every file of `v` names every file of it, the nine pairs, by `a`'s one import.
#[test]
fn what_a_file_names_it_names_on_the_unit_graph_and_a_unit_s_joins_name_nothing() {
    let graph = Graph::new(
        ["a", "b", "c"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("b", "c", Certain),
            Edge::known("a", "c", Certain, Loads::AtImport, "parent package"),
        ],
        vec![Unit::new("u", &["a", "b"])],
    )
    .unwrap();

    let inside = Graph::new(
        ["a", "b", "c"].map(str::to_owned).to_vec(),
        vec![Edge::new("a", "b", Certain)],
        vec![Unit::new("v", &["a", "b", "c"])],
    )
    .unwrap();

    let units = unit_graph(&graph);
    let all = unit_graph(&inside);

    assert_eq!(
        units.named(Possible, Point::Mentioned),
        pairs(&[("a", "c"), ("b", "c")])
    );
    let files = ["a", "b", "c"];
    let every: Vec<(&str, &str)> = files
        .iter()
        .flat_map(|from| files.iter().map(move |to| (*from, *to)))
        .collect();
    assert_eq!(all.named(Possible, Point::Mentioned), pairs(&every));
}
