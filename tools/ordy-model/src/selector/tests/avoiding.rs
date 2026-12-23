// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a set to avoid (3.21 to 3.27 of `docs/spec/selector.md`).

use crate::graph::{Certainty, Edge, External, Files, Followed, Graph, Loads, Means, Point, Unit};
use crate::laws::{Implementation, Model};
use crate::selector::{Own, Reading, Selector, evaluate};

/// Returns the graph of `edges`, each certain, and of the files that they
/// join.
fn graph(edges: &[(&str, &str)]) -> Graph {
    let files: Files = edges
        .iter()
        .flat_map(|(from, to)| [(*from).to_owned(), (*to).to_owned()])
        .collect();
    let edges = edges
        .iter()
        .map(|(from, to)| Edge::new(from, to, Certainty::Certain))
        .collect();
    Graph::new(files.into_iter().collect(), edges, Vec::new()).unwrap()
}

/// Returns the files that `selector` names on `graph`.
fn named(graph: &Graph, selector: &Selector) -> Vec<String> {
    Model.select(graph, selector).unwrap().into_iter().collect()
}

/// Returns the selector of one path.
fn path(path: &str) -> Selector {
    Selector::paths(&[path])
}

/// A route that avoids a set passes no file of it between its two ends, and may start and end at one.
///
/// Scenario: `a.py` imports `door.py`, which imports `b.py`, which imports `c.py`. The reach of `a.py`, of `door.py` and of `b.py`, and the dependents of `c.py`, of `door.py` and of `a.py`, are asked avoiding `door.py`.
///
/// Expected behavior:
/// - the reach of `a.py` holds `a.py` and `door.py`, and of `door.py` the door, `b.py` and `c.py`, as the page's example says;
/// - the reach of `b.py` is unchanged: `b.py` and `c.py`;
/// - the dependents of `c.py` hold `c.py`, `b.py` and `door.py`, and not `a.py`, those of `door.py` the door and `a.py`, and those of `a.py` itself.
#[test]
fn a_route_passes_no_avoided_file_between_its_ends_and_may_start_and_end_at_one() {
    let graph = graph(&[("a.py", "door.py"), ("door.py", "b.py"), ("b.py", "c.py")]);
    let reach = |from: &str| {
        named(
            &graph,
            &Selector::reach_avoiding(path(from), path("door.py")),
        )
    };
    let dependents = |to: &str| {
        named(
            &graph,
            &Selector::dependents_avoiding(path(to), path("door.py")),
        )
    };

    assert_eq!(reach("a.py"), ["a.py", "door.py"]);
    assert_eq!(reach("door.py"), ["b.py", "c.py", "door.py"]);
    assert_eq!(reach("b.py"), ["b.py", "c.py"]);
    assert_eq!(dependents("c.py"), ["b.py", "c.py", "door.py"]);
    assert_eq!(dependents("door.py"), ["a.py", "door.py"]);
    assert_eq!(dependents("a.py"), ["a.py"]);
}

/// A file that a route reaches both through an avoided file and beside it is reached.
///
/// Scenario: `a.py` imports `door.py` and `side.py`, both of which import `b.py`; its reach is asked avoiding `door.py`, then avoiding both.
///
/// Expected behavior:
/// - avoiding the door, all four files are reached;
/// - avoiding both, `b.py` is not.
#[test]
fn a_file_is_reached_by_any_route_that_avoids_the_set() {
    let graph = graph(&[
        ("a.py", "door.py"),
        ("a.py", "side.py"),
        ("door.py", "b.py"),
        ("side.py", "b.py"),
    ]);
    let both = Selector::paths(&["door.py", "side.py"]);

    assert_eq!(
        named(
            &graph,
            &Selector::reach_avoiding(path("a.py"), path("door.py"))
        ),
        ["a.py", "b.py", "door.py", "side.py"]
    );
    assert_eq!(
        named(&graph, &Selector::reach_avoiding(path("a.py"), both)),
        ["a.py", "door.py", "side.py"]
    );
}

/// A reach that avoids a set is not closed.
///
/// Scenario: `a.py` imports `door.py`, which imports `b.py`; the reach of `a.py` avoiding the door is asked, and the reach, avoiding the door, of that set.
///
/// Expected behavior:
/// - the first lacks `b.py`, and the second holds it, since the door is of its argument.
#[test]
fn a_reach_that_avoids_a_set_is_not_closed() {
    let graph = graph(&[("a.py", "door.py"), ("door.py", "b.py")]);
    let once = || Selector::reach_avoiding(path("a.py"), path("door.py"));

    assert_eq!(named(&graph, &once()), ["a.py", "door.py"]);
    assert_eq!(
        named(&graph, &Selector::reach_avoiding(once(), path("door.py"))),
        ["a.py", "b.py", "door.py"]
    );
}

/// A set to avoid that holds nothing avoids nothing, and one that is a set of units avoids its files.
///
/// Scenario: `a.py` imports `door.py`, which imports `b.py`, the door in a unit; the reach of `a.py` is asked avoiding a path that no file has, and avoiding the unit.
///
/// Expected behavior:
/// - the first is the reach of `a.py`, all three files;
/// - the second lacks `b.py`.
#[test]
fn an_empty_set_avoids_nothing_and_a_unit_stands_for_its_files() {
    let graph = Graph::new(
        ["a.py", "b.py", "door.py"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("a.py", "door.py", Certainty::Certain),
            Edge::new("door.py", "b.py", Certainty::Certain),
        ],
        vec![Unit::new("gate", &["door.py"])],
    )
    .unwrap();

    assert_eq!(
        named(
            &graph,
            &Selector::reach_avoiding(path("a.py"), path("no.py"))
        ),
        ["a.py", "b.py", "door.py"]
    );
    assert_eq!(
        named(
            &graph,
            &Selector::reach_avoiding(path("a.py"), Selector::unit("gate"))
        ),
        ["a.py", "door.py"]
    );
}

/// A set to avoid is read at a negative place.
///
/// Scenario: `a.py` imports `door.py`, which imports `b.py`, and `door.py` is perhaps imported by `key.py`. The reach of `a.py`, avoiding the reach of `key.py`, is asked outside a rule; then the same reach as the second part of a difference, taken from `b.py`.
///
/// Expected behavior:
/// - outside a difference the set to avoid is read on the certain graph, which lacks the perhaps, so that `b.py` is reached;
/// - inside the second part of a difference it is read on the possible graph, so that `b.py` is not reached and stays.
#[test]
fn a_set_to_avoid_is_read_at_a_negative_place() {
    let graph = Graph::new(
        ["a.py", "b.py", "door.py", "key.py"]
            .map(str::to_owned)
            .to_vec(),
        vec![
            Edge::new("a.py", "door.py", Certainty::Certain),
            Edge::new("door.py", "b.py", Certainty::Certain),
            Edge::new("key.py", "door.py", Certainty::Possible),
        ],
        Vec::new(),
    )
    .unwrap();
    let past = || Selector::reach_avoiding(path("a.py"), Selector::reach(path("key.py")));

    assert_eq!(named(&graph, &past()), ["a.py", "b.py", "door.py"]);
    assert_eq!(
        named(&graph, &Selector::difference(path("b.py"), past())),
        ["b.py"]
    );
}

/// A reach inside a set to avoid takes nothing of the reach that avoids it.
///
/// Scenario: `a.py` imports `door.py` and `door.py` imports `b.py`, both at import, and `key.py` imports `door.py` inside a function. The reach of `a.py` up to `at-import` avoiding the reach of `key.py` is asked outside a rule, then on a reading whose rule follows up to `at-import`.
///
/// Expected behavior:
/// - outside a rule the reach of `key.py` follows every edge, so it holds the door, and `b.py` is not reached;
/// - under that rule it follows the rule's, so it lacks the door, and `b.py` is reached.
#[test]
fn a_reach_inside_a_set_to_avoid_takes_nothing_of_the_reach_that_avoids_it() {
    let edge =
        |from, to, loads| Edge::known(from, to, Certainty::Certain, loads, "import statement");
    let graph = Graph::new(
        ["a.py", "b.py", "door.py", "key.py"]
            .map(str::to_owned)
            .to_vec(),
        vec![
            edge("a.py", "door.py", Loads::AtImport),
            edge("door.py", "b.py", Loads::AtImport),
            edge("key.py", "door.py", Loads::Later),
        ],
        Vec::new(),
    )
    .unwrap();
    let past = Selector::Reach(
        Box::new(path("a.py")),
        Own {
            when: Some(Point::AtImport),
            ..Own::avoiding(Selector::reach(path("key.py")))
        },
    );
    let rule = Followed::up_to(Point::AtImport);
    let reading = Reading {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &rule,
    };

    let inside = evaluate(&past, &graph, reading, None).unwrap();

    assert_eq!(named(&graph, &past), ["a.py", "door.py"]);
    assert_eq!(
        inside.into_iter().collect::<Vec<_>>(),
        ["a.py", "b.py", "door.py"]
    );
}

/// `self` in a set to avoid names the member as the other reading gives it, and has none in hand outside a rule.
///
/// Scenario: a reach avoiding `self` is asked with no member in hand, and asked whether it names a member, as is one that avoids a path.
///
/// Expected behavior:
/// - the set is refused as unbound;
/// - the first names a member, and the second does not.
#[test]
fn self_in_a_set_to_avoid_is_a_name_of_the_member() {
    let graph = graph(&[("a.py", "b.py")]);
    let past = Selector::reach_avoiding(path("a.py"), Selector::Member);

    assert!(Model.select(&graph, &past).is_err());
    assert!(past.names_a_member());
    assert!(!Selector::reach_avoiding(path("a.py"), path("b.py")).names_a_member());
}

/// An external package is avoided as a file is: no route has one as a step, so avoiding one changes nothing.
///
/// Scenario: `a.py` names `httpx`; its reach and the dependents of `httpx` are asked avoiding `httpx`.
///
/// Expected behavior:
/// - the files of each are those of the set that avoids nothing.
#[test]
fn avoiding_a_package_changes_nothing() {
    let graph = Graph::new(vec!["a.py".to_owned()], Vec::new(), Vec::new())
        .unwrap()
        .with_externals(vec![External {
            file: "a.py".to_owned(),
            package: "httpx".to_owned(),
            loads: Loads::AtImport,
            means: Means::Statement,
        }])
        .unwrap();
    let httpx = || Selector::external("httpx");
    let set = |selector: &Selector| Model.set(&graph, selector).unwrap();

    assert_eq!(
        set(&Selector::reach_avoiding(path("a.py"), httpx())),
        set(&Selector::reach(path("a.py")))
    );
    assert_eq!(
        set(&Selector::dependents_avoiding(httpx(), httpx())),
        set(&Selector::dependents(httpx()))
    );
}
