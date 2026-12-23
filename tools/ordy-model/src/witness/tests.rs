// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the witness and of what a question reaches, each against a statement of `docs/spec/graph.md` or `docs/spec/questions.md`, and the witness against a search of every route.

use crate::graph::{Certainty, Edge, External, Followed, Graph, Loads, Means, Point};
use crate::laws::{Hand, Mix, Model, Random, followed, grown, set, tree};
use crate::selector::{Node, Nodes};
use crate::{Implementation, Selector};

use super::{Hop, Way, reached, witness};

mod brute;

use Certainty::{Certain, Possible};
use Loads::{AtImport, ForTypes, Later};

/// Returns the graph of `files` and `edges`, each edge from, to, certainty,
/// hop word and mechanism, and of `outside`, each edge from a file into a
/// package, at import.
fn given(
    files: &[&str],
    edges: &[(&str, &str, Certainty, Loads, &str)],
    outside: &[(&str, &str)],
) -> Graph {
    Graph::new(
        files.iter().map(|&file| file.to_owned()).collect(),
        edges
            .iter()
            .map(|&(from, to, certainty, loads, mechanism)| {
                Edge::known(from, to, certainty, loads, mechanism)
            })
            .collect(),
        Vec::new(),
    )
    .and_then(|graph| {
        graph.with_externals(
            outside
                .iter()
                .map(|&(file, package)| External {
                    file: file.to_owned(),
                    package: package.to_owned(),
                    loads: AtImport,
                    means: Means::Statement,
                })
                .collect(),
        )
    })
    .unwrap()
}

/// Returns the set of the files `files`.
fn files(files: &[&str]) -> Nodes {
    files
        .iter()
        .map(|&file| Node::File(file.to_owned()))
        .collect()
}

/// Returns the route of the witness from `from` to `to` on `graph`, every
/// edge followed and `avoided` avoided, as paths, a package as `ext:` and
/// its name; `None` where there is none.
fn route(graph: &Graph, from: &Nodes, to: &Nodes, avoided: &Nodes) -> Option<Vec<String>> {
    witness(graph, from, to, &Followed::default(), avoided).map(|chain| {
        chain
            .route()
            .into_iter()
            .map(|node| match node {
                Node::File(path) => path,
                Node::External(name) => format!("ext:{name}"),
                Node::Missing(name) => format!("missing:{name}"),
            })
            .collect()
    })
}

/// Of two shortest routes, the witness is the one whose paths come first; of a certain route and a shorter possible one, the certain.
///
/// Scenario: on `a.py` to `d.py`, routes by `c.py` and by `b.py` of two edges each; then a graph where `a.py` reaches `d.py` by one possible edge and by two certain ones.
///
/// Expected behavior:
/// - the first witness passes `b.py`, whose path comes first;
/// - the second is the certain route of two hops, and is certain.
#[test]
fn a_witness_is_the_first_of_the_shortest_on_the_certain_view_first() {
    let tied = given(
        &["a.py", "b.py", "c.py", "d.py"],
        &[
            ("a.py", "c.py", Certain, AtImport, "import statement"),
            ("c.py", "d.py", Certain, AtImport, "import statement"),
            ("a.py", "b.py", Certain, AtImport, "import statement"),
            ("b.py", "d.py", Certain, AtImport, "import statement"),
        ],
        &[],
    );
    let viewed = given(
        &["a.py", "b.py", "d.py"],
        &[
            ("a.py", "d.py", Possible, AtImport, "import statement"),
            ("a.py", "b.py", Certain, AtImport, "import statement"),
            ("b.py", "d.py", Certain, AtImport, "import statement"),
        ],
        &[],
    );
    let (from, to) = (files(&["a.py"]), files(&["d.py"]));

    let first = route(&tied, &from, &to, &Nodes::new());
    let chain = witness(&viewed, &from, &to, &Followed::default(), &Nodes::new()).unwrap();

    assert_eq!(
        first,
        Some(vec![
            "a.py".to_owned(),
            "b.py".to_owned(),
            "d.py".to_owned()
        ])
    );
    assert_eq!(
        (chain.hops.len(), chain.certainty()),
        (2, Certain),
        "{chain:?}"
    );
}

/// A chain avoiding a set takes no step in it, may start in it and may end in it.
///
/// Scenario: on `a.py` → `b.py` → `d.py` and `a.py` → `c.py` → `d.py`, the witness from `a.py` to `d.py` avoiding `b.py`; avoiding `b.py` and `c.py`; from `b.py` to `d.py` avoiding `b.py`; and from `a.py` to `b.py` avoiding `b.py`.
///
/// Expected behavior:
/// - the first passes `c.py`;
/// - the second is none;
/// - the third starts at `b.py`, the avoided file, and ends at `d.py`;
/// - the fourth ends at `b.py`, the avoided file.
#[test]
fn a_chain_avoiding_a_set_takes_no_step_in_it_and_may_start_or_end_there() {
    let graph = given(
        &["a.py", "b.py", "c.py", "d.py"],
        &[
            ("a.py", "b.py", Certain, AtImport, "import statement"),
            ("b.py", "d.py", Certain, AtImport, "import statement"),
            ("a.py", "c.py", Certain, AtImport, "import statement"),
            ("c.py", "d.py", Certain, AtImport, "import statement"),
        ],
        &[],
    );
    let path = |paths: &[&str]| Some(paths.iter().map(|&path| path.to_owned()).collect());

    let around = route(
        &graph,
        &files(&["a.py"]),
        &files(&["d.py"]),
        &files(&["b.py"]),
    );
    let blocked = route(
        &graph,
        &files(&["a.py"]),
        &files(&["d.py"]),
        &files(&["b.py", "c.py"]),
    );
    let started = route(
        &graph,
        &files(&["b.py"]),
        &files(&["d.py"]),
        &files(&["b.py"]),
    );
    let ended = route(
        &graph,
        &files(&["a.py"]),
        &files(&["b.py"]),
        &files(&["b.py"]),
    );

    assert_eq!(around, path(&["a.py", "c.py", "d.py"]));
    assert_eq!(blocked, None);
    assert_eq!(started, path(&["b.py", "d.py"]));
    assert_eq!(ended, path(&["a.py", "b.py"]));
}

/// A chain ends at an external package by the edge into it, never passes through one, and a file comes before a package where two routes differ.
///
/// Scenario: `a.py` imports `b.py` later and the package `httpx` at import, and `b.py` imports `httpx`; the witness from `a.py` to `ext:httpx`, and from `a.py` to the set of `b.py` and `ext:httpx`, each one hop away.
///
/// Expected behavior:
/// - the first is `a.py` then `ext:httpx`, its one hop certain, at import, by an import statement;
/// - the second ends at `b.py`, a file before the package.
#[test]
fn a_chain_ends_at_a_package_by_the_edge_into_it_and_a_file_comes_first() {
    let graph = given(
        &["a.py", "b.py"],
        &[("a.py", "b.py", Certain, Later, "import statement")],
        &[("a.py", "httpx"), ("b.py", "httpx")],
    );
    let httpx = Nodes::from([Node::External("httpx".to_owned())]);
    let either = Nodes::from([
        Node::File("b.py".to_owned()),
        Node::External("httpx".to_owned()),
    ]);

    let chain = witness(
        &graph,
        &files(&["a.py"]),
        &httpx,
        &Followed::default(),
        &Nodes::new(),
    );
    let first = route(&graph, &files(&["a.py"]), &either, &Nodes::new());

    assert_eq!(
        chain.map(|chain| chain.hops),
        Some(vec![Hop {
            from: "a.py".to_owned(),
            to: Node::External("httpx".to_owned()),
            certainty: Certain,
            loads: AtImport,
            mechanism: "import statement".to_owned(),
        }])
    );
    assert_eq!(first, Some(vec!["a.py".to_owned(), "b.py".to_owned()]));
}

/// A hop shows the first of the edges that join its two files: by hop word, then certain before possible, then by mechanism.
///
/// Scenario: `a.py` reaches `b.py` by four edges: possible at import by an import statement, certain for types only by an import statement, certain later by `parent package`, and certain later by `import statement`; the witness from `a.py` to `b.py`, asked up to `mentioned` and up to `at-import`.
///
/// Expected behavior:
/// - up to `mentioned` the hop shows the certain edge, later, by `import statement`, and the chain's weakest hop word is later;
/// - up to `at-import` the hop shows the possible edge, and the chain is possible.
#[test]
fn a_hop_shows_the_first_of_the_edges_that_join_its_files() {
    let graph = given(
        &["a.py", "b.py"],
        &[
            ("a.py", "b.py", Possible, AtImport, "import statement"),
            ("a.py", "b.py", Certain, ForTypes, "import statement"),
            ("a.py", "b.py", Certain, Later, "parent package"),
            ("a.py", "b.py", Certain, Later, "import statement"),
        ],
        &[],
    );
    let ask = |point: Point| {
        witness(
            &graph,
            &files(&["a.py"]),
            &files(&["b.py"]),
            &Followed::up_to(point),
            &Nodes::new(),
        )
        .unwrap()
    };

    let mentioned = ask(Point::Mentioned);
    let at_import = ask(Point::AtImport);

    assert_eq!(
        mentioned
            .hops
            .first()
            .map(|hop| (hop.certainty, hop.loads, hop.mechanism.as_str())),
        Some((Certain, Later, "import statement"))
    );
    assert_eq!(mentioned.weakest(), Some(Later));
    assert_eq!(
        at_import.hops.first().map(|hop| (hop.certainty, hop.loads)),
        Some((Possible, AtImport))
    );
    assert_eq!(at_import.certainty(), Possible);
}

/// A hop of a possible chain shows the edge that loads first, a possible edge at import before a certain one for types only.
///
/// Scenario: `w.py` imports `pkg/u.py` perhaps at import; `pkg/u.py` imports `a/b/c.py` perhaps at import and surely for types only; the witness from `w.py` to `a/b/c.py`, every edge followed.
///
/// Expected behavior:
/// - the witness is possible, by `pkg/u.py`;
/// - its second hop shows the possible edge at import, and its weakest hop word is at import.
#[test]
fn a_hop_of_a_possible_chain_shows_the_edge_that_loads_first() {
    let graph = given(
        &["w.py", "pkg/u.py", "a/b/c.py"],
        &[
            ("w.py", "pkg/u.py", Possible, AtImport, "import statement"),
            (
                "pkg/u.py",
                "a/b/c.py",
                Possible,
                AtImport,
                "import statement",
            ),
            (
                "pkg/u.py",
                "a/b/c.py",
                Certain,
                ForTypes,
                "import statement",
            ),
        ],
        &[],
    );

    let found = witness(
        &graph,
        &files(&["w.py"]),
        &files(&["a/b/c.py"]),
        &Followed::default(),
        &Nodes::new(),
    )
    .unwrap();

    assert_eq!(found.certainty(), Possible);
    assert_eq!(
        found.route(),
        [
            Node::File("w.py".to_owned()),
            Node::File("pkg/u.py".to_owned()),
            Node::File("a/b/c.py".to_owned())
        ]
    );
    assert_eq!(
        found.hops.get(1).map(|hop| (hop.certainty, hop.loads)),
        Some((Possible, AtImport))
    );
    assert_eq!(found.weakest(), Some(AtImport));
}

/// A question's reach holds every node of the possible graph, each certain where certain edges alone reach it.
///
/// Scenario: `a.py` imports `b.py` surely and `c.py` perhaps, and `c.py` imports the package `httpx`; the reach of `a.py`, and the dependents of `ext:httpx`.
///
/// Expected behavior:
/// - the reach holds `a.py` and `b.py` certain, and `c.py` and `ext:httpx` possible;
/// - the dependents hold `ext:httpx` and `c.py` certain, and `a.py` possible.
#[test]
fn a_question_reaches_the_possible_graph_each_member_with_its_certainty() {
    let graph = given(
        &["a.py", "b.py", "c.py"],
        &[
            ("a.py", "b.py", Certain, AtImport, "import statement"),
            ("a.py", "c.py", Possible, AtImport, "import statement"),
        ],
        &[("c.py", "httpx")],
    );
    let httpx = Node::External("httpx".to_owned());
    let file = |path: &str| Node::File(path.to_owned());

    let reach = reached(
        &graph,
        &files(&["a.py"]),
        &Followed::default(),
        &Nodes::new(),
        Way::Reach,
    );
    let dependents = reached(
        &graph,
        &Nodes::from([httpx.clone()]),
        &Followed::default(),
        &Nodes::new(),
        Way::Dependents,
    );

    assert_eq!(
        reach.into_iter().collect::<Vec<_>>(),
        vec![
            (file("a.py"), Certain),
            (file("b.py"), Certain),
            (file("c.py"), Possible),
            (httpx.clone(), Possible),
        ]
    );
    assert_eq!(
        dependents.into_iter().collect::<Vec<_>>(),
        vec![
            (file("a.py"), Possible),
            (file("c.py"), Certain),
            (httpx, Certain),
        ]
    );
}

/// The model's witness is the route that a search of every route finds, and each hop the first edge, on drawn graphs.
///
/// Scenario: over the seeds 0 to 499, a tree of possible edges grown by certain ones, two sets and a set to avoid drawn as selectors and the edges followed drawn; the model's witness against every route that passes no node twice, on the certain view and then the possible one, each hop's edge the least of those that join its nodes by hop word, certainty and mechanism.
///
/// Expected behavior:
/// - on each seed the two give the same route and the same hops;
/// - more than one in ten of the seeds gives a witness of a hop or more.
#[test]
fn the_witness_is_the_first_shortest_route_that_a_search_of_every_route_finds() {
    let mut found = 0;
    for seed in 0..500 {
        let random = &mut Random::new(seed);
        let drawn = tree(random, Mix::Mixed);
        let graph = grown(random, &drawn);
        let of = |random: &mut Random| {
            let selector: Selector = set(random, &graph, 1, Hand::Nothing);
            Model.set(&graph, &selector).unwrap().nodes(&graph)
        };
        let from = of(random);
        let to = of(random);
        let avoided = of(random);
        let followed = followed(random);

        let model = witness(&graph, &from, &to, &followed, &avoided);
        let searched = brute::witness(&graph, &from, &to, &followed, &avoided);

        assert_eq!(
            model
                .as_ref()
                .map(|chain| (chain.route(), chain.hops.clone())),
            searched,
            "{seed}"
        );
        found += usize::from(model.is_some_and(|chain| !chain.hops.is_empty()));
    }
    assert!(found > 50, "{found}");
}
