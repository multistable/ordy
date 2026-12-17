// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the graph, each against a statement of `docs/spec/graph.md`.

use super::{
    Certainty, Edge, Files, Followed, Graph, IMPORT_STATEMENT, Loads, Malformed, Point, Unit,
    chain, dependents, reach, unit_graph,
};

use Certainty::{Certain, Possible};

mod components;
mod kinds;

/// Returns the graph of `files`, the edges `edges` and `units`, which the
/// test knows to make one.
fn given(files: &[&str], edges: &[(&str, &str, Certainty)], units: &[(&str, &[&str])]) -> Graph {
    Graph::new(
        files.iter().map(|&file| file.to_owned()).collect(),
        edges
            .iter()
            .map(|&(from, to, certainty)| Edge::new(from, to, certainty))
            .collect(),
        units
            .iter()
            .map(|&(name, files)| Unit::new(name, files))
            .collect(),
    )
    .unwrap()
}

/// Returns the set of `files`.
fn set(files: &[&str]) -> Files {
    files.iter().map(|&file| file.to_owned()).collect()
}

/// Files and units that make no graph are refused, the first fault named; files and units that make one are a graph.
///
/// Scenario: four graphs of the files `a.py` and `b.py` are given: one with an edge to `c.py`, one with a unit that holds `c.py`, one whose units `u` and `v` both hold `a.py`, and one with an edge from `a.py` to `b.py` and the unit `u` holding `a.py` twice.
///
/// Expected behavior:
/// - the edge to `c.py` makes no graph, and `c.py` is named;
/// - the unit `u` holding `c.py` makes no graph, and both are named;
/// - `a.py` in `u` and in `v` makes no graph, and `a.py` and `v` are named;
/// - the last is a graph, which holds the files, the edge and the unit as given.
#[test]
fn files_and_units_that_make_no_graph_are_refused_and_the_rest_are_a_graph() {
    let files = || vec!["a.py".to_owned(), "b.py".to_owned()];
    let edge = |to: &str| vec![Edge::new("a.py", to, Certain)];

    let to_nothing = Graph::new(files(), edge("c.py"), Vec::new());
    let unit_of_nothing = Graph::new(files(), Vec::new(), vec![Unit::new("u", &["c.py"])]);
    let shared = Graph::new(
        files(),
        Vec::new(),
        vec![Unit::new("u", &["a.py"]), Unit::new("v", &["a.py"])],
    );
    let made = Graph::new(
        files(),
        edge("b.py"),
        vec![Unit::new("u", &["a.py", "a.py"])],
    )
    .unwrap();

    assert_eq!(to_nothing, Err(Malformed::Edge("c.py".to_owned())));
    assert_eq!(
        unit_of_nothing,
        Err(Malformed::Unit("u".to_owned(), "c.py".to_owned()))
    );
    assert_eq!(
        shared,
        Err(Malformed::Shared("a.py".to_owned(), "v".to_owned()))
    );
    assert_eq!(
        (made.files(), made.edges(), made.units()),
        (
            &files()[..],
            &edge("b.py")[..],
            &[Unit::new("u", &["a.py", "a.py"])][..]
        )
    );
}

/// An edge given as certain and as possible is certain, the certain graph holds the certain edges and the possible graph every edge.
///
/// Scenario: a graph of `a.py`, `b.py` and `c.py` with a possible edge from `a.py` to `b.py`, the same edge given again as certain, and a possible edge from `b.py` to `c.py`, is read at each certainty.
///
/// Expected behavior:
/// - the certain graph holds the edge from `a.py` to `b.py` alone;
/// - the possible graph holds it and the edge from `b.py` to `c.py`.
#[test]
fn an_edge_given_as_certain_and_as_possible_is_certain_and_each_graph_holds_its_edges() {
    let graph = given(
        &["a.py", "b.py", "c.py"],
        &[
            ("a.py", "b.py", Possible),
            ("a.py", "b.py", Certain),
            ("b.py", "c.py", Possible),
        ],
        &[],
    );

    let certain = graph.view(Certain);
    let possible = graph.view(Possible);

    let pair = |from: &str, to: &str| (from.to_owned(), to.to_owned());
    assert_eq!(
        certain.into_iter().collect::<Vec<_>>(),
        [pair("a.py", "b.py")]
    );
    assert_eq!(
        possible.into_iter().collect::<Vec<_>>(),
        [pair("a.py", "b.py"), pair("b.py", "c.py")]
    );
}

/// Reach and dependents hold their own set and follow every route, a route that passes a file twice among them.
///
/// Scenario: on the edges `a` to `b`, `b` to `c`, `c` to `b` and `d` to `a`, in a graph that also holds `e`, the reach and the dependents of `{a}` and of `{e}` are asked.
///
/// Expected behavior:
/// - the reach of `{a}` is `a`, `b` and `c`;
/// - the dependents of `{a}` are `a` and `d`;
/// - the dependents of `{c}` are `a`, `b`, `c` and `d`, through the cycle of `b` and `c`;
/// - the reach and the dependents of `{e}`, which no edge touches, are `{e}`.
#[test]
fn reach_and_dependents_hold_their_own_set_and_follow_every_route() {
    let graph = given(
        &["a", "b", "c", "d", "e"],
        &[
            ("a", "b", Certain),
            ("b", "c", Certain),
            ("c", "b", Certain),
            ("d", "a", Certain),
        ],
        &[],
    );
    let edges = graph.view(Possible);

    let reach_a = reach(&set(&["a"]), &edges);
    let dependents_a = dependents(&set(&["a"]), &edges);
    let dependents_c = dependents(&set(&["c"]), &edges);

    assert_eq!(reach_a, set(&["a", "b", "c"]));
    assert_eq!(dependents_a, set(&["a", "d"]));
    assert_eq!(dependents_c, set(&["a", "b", "c", "d"]));
    assert_eq!(
        (
            reach(&set(&["e"]), &edges),
            dependents(&set(&["e"]), &edges)
        ),
        (set(&["e"]), set(&["e"]))
    );
}

/// The chain is the shortest route from a file of the first set to a file of the second, and of the shortest the first by its paths.
///
/// Scenario: on the edges `s` to `x`, `s` to `b`, `x` to `t`, `b` to `t`, `s` to `t2` and `t2` to `u` to `t`, chains are asked from `{s}` to `{t}`, from `{s, t}` to `{t}`, from `{x, b}` to `{t}`, and from `{t}` to `{s}`.
///
/// Expected behavior:
/// - from `{s}` to `{t}` the chain is `s`, `b`, `t`: two routes of two edges tie, and `b` comes before `x`; the route through `t2` is longer;
/// - from `{s, t}` to `{t}` it is `t` alone, a route of no edge;
/// - from `{x, b}` to `{t}` it is `b`, `t`, which starts at the first of the two equally near files;
/// - from `{t}` to `{s}` there is none.
#[test]
fn the_chain_is_the_shortest_route_and_of_the_shortest_the_first_by_its_paths() {
    let edges = [
        ("s", "x"),
        ("s", "b"),
        ("x", "t"),
        ("b", "t"),
        ("s", "t2"),
        ("t2", "u"),
        ("u", "t"),
    ];
    let graph = given(
        &["b", "s", "t", "t2", "u", "x"],
        &edges.map(|(from, to)| (from, to, Certain)),
        &[],
    );
    let edges = graph.view(Certain);
    let route = |files: &[&str]| {
        Some(
            files
                .iter()
                .map(|&file| file.to_owned())
                .collect::<Vec<_>>(),
        )
    };

    let from_s = chain(&set(&["s"]), &set(&["t"]), &edges);
    let from_t = chain(&set(&["s", "t"]), &set(&["t"]), &edges);
    let from_two = chain(&set(&["x", "b"]), &set(&["t"]), &edges);
    let back = chain(&set(&["t"]), &set(&["s"]), &edges);

    assert_eq!(from_s, route(&["s", "b", "t"]));
    assert_eq!(from_t, route(&["t"]));
    assert_eq!(from_two, route(&["b", "t"]));
    assert_eq!(back, None);
}

/// The unit graph joins each file to its own unit's files, stands each unit for its files, and keeps each edge's certainty.
///
/// Scenario: the unit `u` holds `a` and `b`, the unit `v` holds `c`, and `d` is in none; the edges are a certain one from `b` to `c` and a possible one from `c` to `d`. The unit graph is read at each certainty.
///
/// Expected behavior:
/// - it holds the same files and units;
/// - its certain graph joins `a` and `b` each to both, and `a` and `b` each to `c`, and holds nothing else;
/// - its possible graph adds `c` to `d`, and holds nothing else;
/// - what `d`'s dependents are on the graph they are on the unit graph too, and more: `a`, `b`, `c` and `d`, where the graph gives `b`, `c` and `d`.
#[test]
fn the_unit_graph_joins_a_unit_s_files_and_stands_each_unit_for_its_files() {
    let graph = given(
        &["a", "b", "c", "d"],
        &[("b", "c", Certain), ("c", "d", Possible)],
        &[("u", &["a", "b"]), ("v", &["c"])],
    );

    let units = unit_graph(&graph);

    let pairs = |pairs: &[(&str, &str)]| {
        pairs
            .iter()
            .map(|&(from, to)| (from.to_owned(), to.to_owned()))
            .collect::<super::Edges>()
    };
    let certain = [
        ("a", "a"),
        ("a", "b"),
        ("a", "c"),
        ("b", "a"),
        ("b", "b"),
        ("b", "c"),
        ("c", "c"),
    ];
    assert_eq!(
        (units.files(), units.units()),
        (graph.files(), graph.units())
    );
    assert_eq!(units.view(Certain), pairs(&certain));
    assert_eq!(
        units.view(Possible),
        pairs(&[&certain[..], &[("c", "d")]].concat())
    );
    assert_eq!(
        (
            dependents(&set(&["d"]), &graph.view(Possible)),
            dependents(&set(&["d"]), &units.view(Possible))
        ),
        (set(&["b", "c", "d"]), set(&["a", "b", "c", "d"]))
    );
}

/// Two units of one name make no graph, so that a unit's name names one set of files.
///
/// Scenario: a graph of `a` and `b` is given two units named `u`, one holding `a` and one `b`; then two units named `u` that both hold `a`.
///
/// Expected behavior:
/// - each is refused, with the name `u`.
#[test]
fn two_units_of_one_name_make_no_graph() {
    let files = || vec!["a".to_owned(), "b".to_owned()];

    let apart = Graph::new(
        files(),
        Vec::new(),
        vec![Unit::new("u", &["a"]), Unit::new("u", &["b"])],
    );
    let sharing = Graph::new(
        files(),
        Vec::new(),
        vec![Unit::new("u", &["a"]), Unit::new("u", &["a"])],
    );

    assert_eq!(
        [apart, sharing],
        [
            Err(Malformed::Named("u".to_owned())),
            Err(Malformed::Named("u".to_owned()))
        ]
    );
}

/// Each point follows the edges whose hop words it includes, each including what the one before it includes, and a rule that names mechanisms follows theirs alone, and every mechanism where it names none.
///
/// Scenario: on `a` to `d`, a certain edge from `a` to `b` at import, one from `a` to `c` later and one from `a` to `d` for types only, each by an import statement, and a possible edge from `b` to `c` at import by a parent package, the graph is read following the edges up to each point, then up to `mentioned` naming the import statement alone, the parent package alone, and a list of no label, then the certain graph up to `at-import`.
///
/// Expected behavior:
/// - up to `at-import` the possible graph holds `a` to `b` and `b` to `c`;
/// - up to `loaded` it holds those and `a` to `c`;
/// - up to `mentioned` it holds every edge, `a` to `d` among them;
/// - each point's edges are among the next point's;
/// - naming the import statement alone, it holds the three edges from `a` and not `b` to `c`;
/// - naming the parent package alone, it holds `b` to `c` alone;
/// - naming a list of no label, it names none, and holds every edge;
/// - the certain graph up to `at-import` holds `a` to `b` alone.
#[test]
fn each_point_follows_the_edges_whose_hop_words_it_includes_and_a_rule_its_mechanisms() {
    let graph = Graph::new(
        ["a", "b", "c", "d"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("a", "b", Certain),
            Edge::known("a", "c", Certain, Loads::Later, IMPORT_STATEMENT),
            Edge::known("a", "d", Certain, Loads::ForTypes, IMPORT_STATEMENT),
            Edge::known("b", "c", Possible, Loads::AtImport, "parent package"),
        ],
        Vec::new(),
    )
    .unwrap();
    let pairs = |pairs: &[(&str, &str)]| {
        pairs
            .iter()
            .map(|&(from, to)| (from.to_owned(), to.to_owned()))
            .collect::<super::Edges>()
    };

    let at = [Point::AtImport, Point::Loaded, Point::Mentioned]
        .map(|point| graph.followed(Possible, &Followed::up_to(point)));
    let named = graph.followed(
        Possible,
        &Followed::naming(Point::Mentioned, &[IMPORT_STATEMENT]),
    );
    let parent = graph.followed(
        Possible,
        &Followed::naming(Point::Mentioned, &["parent package"]),
    );
    let none = [
        Followed::naming(Point::Mentioned, &[]),
        Followed {
            up_to: Point::Mentioned,
            mechanisms: Some(std::collections::BTreeSet::new()),
        },
    ]
    .map(|followed| graph.followed(Possible, &followed));
    let certain = graph.followed(Certain, &Followed::up_to(Point::AtImport));

    assert_eq!(at[0], pairs(&[("a", "b"), ("b", "c")]));
    assert_eq!(at[1], pairs(&[("a", "b"), ("a", "c"), ("b", "c")]));
    assert_eq!(
        at[2],
        pairs(&[("a", "b"), ("a", "c"), ("a", "d"), ("b", "c")])
    );
    assert!(at[0].is_subset(&at[1]) && at[1].is_subset(&at[2]));
    assert_eq!(named, pairs(&[("a", "b"), ("a", "c"), ("a", "d")]));
    assert_eq!(parent, pairs(&[("b", "c")]));
    assert_eq!(none, [at[2].clone(), at[2].clone()]);
    assert_eq!(certain, pairs(&[("a", "b")]));
}

/// Two edges between two files of two hop words are two edges, each followed, and certain, at its own point.
///
/// Scenario: a possible edge from `a` to `b` at import and a certain edge from `a` to `b` later, both by an import statement, are read at each certainty up to `at-import` and up to `loaded`.
///
/// Expected behavior:
/// - up to `at-import` the possible graph joins `a` to `b`, and the certain graph does not;
/// - up to `loaded` both join `a` to `b`, by the certain edge that loads later.
#[test]
fn two_edges_of_two_hop_words_between_two_files_are_each_followed_at_their_own_point() {
    let graph = Graph::new(
        vec!["a".to_owned(), "b".to_owned()],
        vec![
            Edge::new("a", "b", Possible),
            Edge::known("a", "b", Certain, Loads::Later, IMPORT_STATEMENT),
        ],
        Vec::new(),
    )
    .unwrap();
    let joined = || super::Edges::from([("a".to_owned(), "b".to_owned())]);

    let at_import = Followed::up_to(Point::AtImport);
    let loaded = Followed::up_to(Point::Loaded);

    assert_eq!(
        (
            graph.followed(Possible, &at_import),
            graph.followed(Certain, &at_import)
        ),
        (joined(), super::Edges::new())
    );
    assert_eq!(
        (
            graph.followed(Possible, &loaded),
            graph.followed(Certain, &loaded)
        ),
        (joined(), joined())
    );
}

/// A route is as weak as its weakest hop: a chain with a hop for types only is there at `mentioned` alone, and `at-import` follows a route whose every hop loads at import.
///
/// Scenario: `s` loads `x` at import, `x` loads `t` for types only, `s` loads `y` later, `y` loads `z` and `z` loads `t` at import; the chain from `{s}` to `{t}` and the reach of `{s}` are asked up to each point.
///
/// Expected behavior:
/// - up to `mentioned` the chain is `s`, `x`, `t`, the shorter route;
/// - up to `loaded` it is `s`, `y`, `z`, `t`, since the shorter route has a hop for types only;
/// - up to `at-import` there is none, since the longer route has a hop that loads later;
/// - up to `at-import` the reach of `{s}` is `s` and `x`.
#[test]
fn a_route_is_as_weak_as_its_weakest_hop() {
    let graph = Graph::new(
        ["s", "t", "x", "y", "z"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("s", "x", Certain),
            Edge::known("x", "t", Certain, Loads::ForTypes, IMPORT_STATEMENT),
            Edge::known("s", "y", Certain, Loads::Later, IMPORT_STATEMENT),
            Edge::new("y", "z", Certain),
            Edge::new("z", "t", Certain),
        ],
        Vec::new(),
    )
    .unwrap();
    let up_to = |point| graph.followed(Certain, &Followed::up_to(point));
    let route = |files: &[&str]| {
        Some(
            files
                .iter()
                .map(|&file| file.to_owned())
                .collect::<Vec<_>>(),
        )
    };

    let chains = [Point::Mentioned, Point::Loaded, Point::AtImport]
        .map(|point| chain(&set(&["s"]), &set(&["t"]), &up_to(point)));
    let reached = reach(&set(&["s"]), &up_to(Point::AtImport));

    assert_eq!(
        chains,
        [route(&["s", "x", "t"]), route(&["s", "y", "z", "t"]), None]
    );
    assert_eq!(reached, set(&["s", "x"]));
}

/// The unit graph carries each edge's hop word and mechanism, and joins the files of a unit at every point and with every set of mechanisms.
///
/// Scenario: the unit `u` holds `a` and `b`, and `c` is in none; `b` loads `c` later, by a folded string. The unit graph is read up to `at-import`, up to `loaded` naming the folded string, and up to `mentioned` naming the import statement alone.
///
/// Expected behavior:
/// - up to `at-import` it joins `a` and `b` each to both, and holds nothing else;
/// - up to `loaded`, naming the folded string, it joins `a` and `b` each to `c` too;
/// - up to `mentioned`, naming the import statement alone, it joins `a` and `b` each to both, and holds nothing else.
#[test]
fn the_unit_graph_carries_each_edge_s_hop_word_and_joins_a_unit_at_every_point() {
    let graph = Graph::new(
        ["a", "b", "c"].map(str::to_owned).to_vec(),
        vec![Edge::known(
            "b",
            "c",
            Certain,
            Loads::Later,
            "folded string",
        )],
        vec![Unit::new("u", &["a", "b"])],
    )
    .unwrap();
    let joins = [("a", "a"), ("a", "b"), ("b", "a"), ("b", "b")];
    let pairs = |pairs: &[(&str, &str)]| {
        pairs
            .iter()
            .map(|&(from, to)| (from.to_owned(), to.to_owned()))
            .collect::<super::Edges>()
    };

    let units = unit_graph(&graph);

    assert_eq!(
        units.followed(Possible, &Followed::up_to(Point::AtImport)),
        pairs(&joins)
    );
    assert_eq!(
        units.followed(
            Possible,
            &Followed::naming(Point::Loaded, &["folded string"])
        ),
        pairs(&[&joins[..], &[("a", "c"), ("b", "c")]].concat())
    );
    assert_eq!(
        units.followed(
            Possible,
            &Followed::naming(Point::Mentioned, &[IMPORT_STATEMENT])
        ),
        pairs(&joins)
    );
}
