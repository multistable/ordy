// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the selector, each against a statement of `docs/spec/selector.md`.

use crate::graph::{Certainty, EVERY, Edge, Files, Followed, Graph, Loads, Point, Unit};
use crate::laws::{Implementation, Model};

use super::{Binding, Own, Reading, Selector, Unbound, evaluate};

mod atoms;
mod avoiding;
mod grains;
mod missing;
mod naming;
mod outside;

/// Returns the graph of the files `a` to `e`: certain edges from `a` to `b`
/// and from `b` to `c`, a possible edge from `d` to `a`, and the unit `u`
/// holding `a` and `b`.
fn graph() -> Graph {
    let files = ["a", "b", "c", "d", "e"].map(str::to_owned).to_vec();
    let edges = vec![
        Edge::new("a", "b", Certainty::Certain),
        Edge::new("b", "c", Certainty::Certain),
        Edge::new("d", "a", Certainty::Possible),
    ];
    Graph::new(files, edges, vec![Unit::new("u", &["a", "b"])]).unwrap()
}

/// Returns the set of `files`.
fn set(files: &[&str]) -> Files {
    files.iter().map(|&file| file.to_owned()).collect()
}

/// Returns the set that `selector` names on `graph`, every position read on
/// its possible graph, with no member in hand.
fn named(graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
    evaluate(
        selector,
        graph,
        Reading {
            positive: Certainty::Possible,
            negative: Certainty::Possible,
            followed: &EVERY,
        },
        None,
    )
}

/// A path names its file and a unit its files, and each names none that the graph lacks.
///
/// Scenario: on the graph of `graph`, the paths `a`, `c` and `z`, the unit `u` and the unit `w` are asked.
///
/// Expected behavior:
/// - the paths name `a` and `c`, and `z`, which the graph lacks, nothing;
/// - the unit `u` names `a` and `b`;
/// - the unit `w`, which the graph lacks, names no file.
#[test]
fn a_path_names_its_file_and_a_unit_its_files_and_each_names_none_that_the_graph_lacks() {
    let graph = graph();

    let paths = named(&graph, &Selector::paths(&["a", "c", "z"]));
    let unit = named(&graph, &Selector::unit("u"));
    let no_unit = named(&graph, &Selector::unit("w"));

    assert_eq!(paths, Ok(set(&["a", "c"])));
    assert_eq!(unit, Ok(set(&["a", "b"])));
    assert_eq!(no_unit, Ok(Files::new()));
}

/// The union, the intersection and the difference of two sets hold the files that the page gives each.
///
/// Scenario: on the graph of `graph`, the unit `u` (`a`, `b`) and the paths `b` and `c` are combined by each operator.
///
/// Expected behavior:
/// - the union is `a`, `b` and `c`;
/// - the intersection is `b`;
/// - the difference of the unit and the paths is `a`.
#[test]
fn the_union_the_intersection_and_the_difference_hold_the_files_that_the_page_gives() {
    let graph = graph();
    let (unit, paths) = (Selector::unit("u"), Selector::paths(&["b", "c"]));

    let union = named(&graph, &Selector::union(unit.clone(), paths.clone()));
    let intersection = named(&graph, &Selector::intersection(unit.clone(), paths.clone()));
    let difference = named(&graph, &Selector::difference(unit, paths));

    assert_eq!(union, Ok(set(&["a", "b", "c"])));
    assert_eq!(intersection, Ok(set(&["b"])));
    assert_eq!(difference, Ok(set(&["a"])));
}

/// Reach and dependents name the reach and the dependents of the graph page, on the edges that the reading gives a positive position.
///
/// Scenario: on the graph of `graph`, reach and dependents of the path `a` are asked on its possible graph, and dependents of `a` again with the certain graph at positive positions.
///
/// Expected behavior:
/// - the reach of `a` is `a`, `b` and `c`;
/// - its dependents are `a` and `d`, through the possible edge;
/// - with the certain graph at positive positions its dependents are `a` alone.
#[test]
fn reach_and_dependents_name_what_the_graph_page_gives_on_the_reading_s_positive_edges() {
    let graph = graph();

    let reached = named(&graph, &Selector::reach(Selector::paths(&["a"])));
    let depending = named(&graph, &Selector::dependents(Selector::paths(&["a"])));
    let on_certain = evaluate(
        &Selector::dependents(Selector::paths(&["a"])),
        &graph,
        Reading {
            positive: Certainty::Certain,
            negative: Certainty::Possible,
            followed: &EVERY,
        },
        None,
    );

    assert_eq!(reached, Ok(set(&["a", "b", "c"])));
    assert_eq!(depending, Ok(set(&["a", "d"])));
    assert_eq!(on_certain, Ok(set(&["a"])));
}

/// The second part of a difference is read on the flipped reading, its member in hand flipped with it.
///
/// Scenario: on the graph of `graph`, the paths `a` and `d` less the dependents of `a` are asked with the possible graph at positive positions and the certain one at negative positions; then `self` less `siblings(self)`, with a member in hand whose files and siblings differ on the two readings.
///
/// Expected behavior:
/// - the difference keeps `d`: its second part reads the certain graph, on which `d` is no dependent of `a`;
/// - `self` names the member's files on the reading, `a` and `b`, and `siblings(self)`, in the second part, the siblings on the flipped reading, `b`: the difference is `a`.
#[test]
fn the_second_part_of_a_difference_is_read_on_the_flipped_reading() {
    let graph = graph();
    let strict = Reading {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &EVERY,
    };
    let (member, siblings, member_flipped, siblings_flipped) =
        (set(&["a", "b"]), set(&["c"]), set(&["a"]), set(&["b"]));
    let binding = Binding {
        member: &member,
        siblings: &siblings,
        member_flipped: &member_flipped,
        siblings_flipped: &siblings_flipped,
    };

    let less_dependents = evaluate(
        &Selector::difference(
            Selector::paths(&["a", "d"]),
            Selector::dependents(Selector::paths(&["a"])),
        ),
        &graph,
        strict,
        None,
    );
    let less_siblings = evaluate(
        &Selector::difference(Selector::Member, Selector::Siblings),
        &graph,
        strict,
        Some(binding),
    );

    assert_eq!(less_dependents, Ok(set(&["d"])));
    assert_eq!(less_siblings, Ok(set(&["a"])));
}

/// `self` and `siblings(self)` name the member in hand's files and the others', and name nothing where no member is in hand.
///
/// Scenario: on the graph of `graph`, `self` and `siblings(self)` are asked with the member in hand holding `a` and its siblings `c`, and then with no member in hand, alone and inside a union.
///
/// Expected behavior:
/// - `self` names `a`, and `siblings(self)` names `c`;
/// - with no member in hand, `self`, `siblings(self)` and a union that holds `self` are each unbound.
#[test]
fn self_and_siblings_name_the_member_in_hand_and_the_others_and_nothing_with_none_in_hand() {
    let graph = graph();
    let reading = Reading {
        positive: Certainty::Possible,
        negative: Certainty::Possible,
        followed: &EVERY,
    };
    let (member, siblings) = (set(&["a"]), set(&["c"]));
    let binding = Binding {
        member: &member,
        siblings: &siblings,
        member_flipped: &member,
        siblings_flipped: &siblings,
    };

    let named_self = evaluate(&Selector::Member, &graph, reading, Some(binding));
    let named_siblings = evaluate(&Selector::Siblings, &graph, reading, Some(binding));
    let unbound = [
        Selector::Member,
        Selector::Siblings,
        Selector::union(Selector::paths(&["a"]), Selector::Member),
    ]
    .map(|selector| named(&graph, &selector));

    assert_eq!(
        (named_self, named_siblings),
        (Ok(set(&["a"])), Ok(set(&["c"])))
    );
    assert_eq!(unbound, [Err(Unbound), Err(Unbound), Err(Unbound)]);
}

/// A reach or a dependents follows the edges up to its own point and of its own mechanisms, each where it is given one, else the rule's, and outside a rule every edge.
///
/// Scenario: on `a`, `b` and `c`, `a` loads `b` at import by an import statement, and `b` loads `c` later by a parent package. The model is asked, outside a rule, the reach of `a` given nothing, and given `at-import`, and the dependents of `c` given nothing, and given `at-import`. Then, on the strict reading of a rule that follows the edges up to `at-import`, the reach of `a` is asked given nothing, given `mentioned` of its own, and the reach of `b` given the parent package alone, with no point.
///
/// Expected behavior:
/// - outside a rule the reach given nothing is `a`, `b` and `c`, and given `at-import` it is `a` and `b`;
/// - outside a rule the dependents of `c` given nothing are `a`, `b` and `c`, and given `at-import` `c` alone;
/// - on the rule's reading the reach given nothing is `a` and `b`, and given `mentioned` `a`, `b` and `c`;
/// - the reach of `b` given the parent package alone follows the rule's point, `at-import`, and not `b`'s edge that loads later: `b` alone.
#[test]
fn a_reach_follows_its_own_point_and_mechanisms_else_the_rule_s_and_outside_a_rule_every_edge() {
    let graph = Graph::new(
        ["a", "b", "c"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("a", "b", Certainty::Certain),
            Edge::known("b", "c", Certainty::Certain, Loads::Later, "parent package"),
        ],
        Vec::new(),
    )
    .unwrap();
    let (from_a, to_c) = (|| Selector::paths(&["a"]), || Selector::paths(&["c"]));
    let at_import = || Followed::up_to(Point::AtImport);
    let rule = at_import();
    let on_the_rule = |selector: &Selector| {
        evaluate(
            selector,
            &graph,
            Reading {
                positive: Certainty::Possible,
                negative: Certainty::Certain,
                followed: &rule,
            },
            None,
        )
    };
    let parent_alone = Own {
        mechanisms: Some(["parent package".to_owned()].into()),
        ..Own::default()
    };

    let reach = [
        Selector::reach(from_a()),
        Selector::reach_following(from_a(), at_import()),
    ]
    .map(|selector| Model.select(&graph, &selector));
    let dependents = [
        Selector::dependents(to_c()),
        Selector::dependents_following(to_c(), at_import()),
    ]
    .map(|selector| Model.select(&graph, &selector));
    let inherited = on_the_rule(&Selector::reach(from_a()));
    let own_on_the_rule = on_the_rule(&Selector::reach_following(
        from_a(),
        Followed::up_to(Point::Mentioned),
    ));
    let mechanisms_alone = on_the_rule(&Selector::Reach(
        Box::new(Selector::paths(&["b"])),
        parent_alone,
    ));

    assert_eq!(reach, [Ok(set(&["a", "b", "c"])), Ok(set(&["a", "b"]))]);
    assert_eq!(dependents, [Ok(set(&["a", "b", "c"])), Ok(set(&["c"]))]);
    assert_eq!(
        (inherited, own_on_the_rule),
        (Ok(set(&["a", "b"])), Ok(set(&["a", "b", "c"])))
    );
    assert_eq!(mechanisms_alone, Ok(set(&["b"])));
}

/// A selector asked outside a rule reads the possible graph at a positive place and the certain graph at a negative one.
///
/// Scenario: on the graph of `graph`, whose edge from `d` to `a` is possible, the model is asked, outside a rule, the dependents of `a`, and the paths `a` and `d` less the dependents of `a`.
///
/// Expected behavior:
/// - the dependents of `a` hold `d`, by the possible edge;
/// - the difference keeps `d`, since its second part reads the certain graph, on which `d` is no dependent of `a`.
#[test]
fn a_selector_asked_outside_a_rule_is_read_as_a_rule_s_strict_reading() {
    let graph = graph();

    let dependents = Model.select(&graph, &Selector::dependents(Selector::paths(&["a"])));
    let less = Model.select(
        &graph,
        &Selector::difference(
            Selector::paths(&["a", "d"]),
            Selector::dependents(Selector::paths(&["a"])),
        ),
    );

    assert_eq!(dependents, Ok(set(&["a", "d"])));
    assert_eq!(less, Ok(set(&["d"])));
}

/// A reach or a dependents given mechanisms of its own follows them, and one given a set of none follows the mechanisms of the rule that holds it.
///
/// Scenario: on `a`, `b` and `c`, `a` loads `b` at import by an import statement, and `b` loads `c` later by a parent package. The model is asked, outside a rule, the reach of `a` given the parent package up to `mentioned`, and the dependents of `c` given the import statement up to `mentioned`. Then, on the strict reading of a rule that follows the parent package alone up to `mentioned`, the reach of `a` is asked given a set of no mechanism and no point.
///
/// Expected behavior:
/// - the reach of `a` given the parent package is `a` alone, since `a` loads `b` by an import statement;
/// - the dependents of `c` given the import statement are `c` alone, since `b` loads `c` by a parent package;
/// - the reach given a set of none follows the rule's parent package, and is `a` alone, not the `a`, `b` and `c` of every mechanism.
#[test]
fn a_reach_given_mechanisms_follows_them_and_one_given_none_follows_the_rule_s() {
    let graph = Graph::new(
        ["a", "b", "c"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("a", "b", Certainty::Certain),
            Edge::known("b", "c", Certainty::Certain, Loads::Later, "parent package"),
        ],
        Vec::new(),
    )
    .unwrap();
    let rule = Followed::naming(Point::Mentioned, &["parent package"]);
    let none = Own {
        mechanisms: Some(std::collections::BTreeSet::new()),
        ..Own::default()
    };

    let reach = Model.select(
        &graph,
        &Selector::reach_following(
            Selector::paths(&["a"]),
            Followed::naming(Point::Mentioned, &["parent package"]),
        ),
    );
    let dependents = Model.select(
        &graph,
        &Selector::dependents_following(
            Selector::paths(&["c"]),
            Followed::naming(Point::Mentioned, &["import statement"]),
        ),
    );
    let inherited = evaluate(
        &Selector::Reach(Box::new(Selector::paths(&["a"])), none),
        &graph,
        Reading {
            positive: Certainty::Possible,
            negative: Certainty::Certain,
            followed: &rule,
        },
        None,
    );

    assert_eq!(reach, Ok(set(&["a"])));
    assert_eq!(dependents, Ok(set(&["c"])));
    assert_eq!(inherited, Ok(set(&["a"])));
}
