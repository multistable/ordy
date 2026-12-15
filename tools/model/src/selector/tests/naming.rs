// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the kind atoms and of imports and importers, each against a statement of `docs/spec/selector.md`.

use crate::graph::{
    Certainty, EVERY, Edge, Files, Followed, Graph, IMPORT_STATEMENT, Kind, Loads, Point,
};
use crate::laws::{Implementation, Model};
use crate::rules::{Forbids, Form, Grain, Proof, Rule, Subject, Universe, Verdict};
use crate::selector::{Binding, Reading, Selector, Unbound, evaluate};

use super::set;

/// Returns the set that `selector` names on `graph` on `reading`, with no
/// member in hand.
fn named(graph: &Graph, selector: &Selector, reading: Reading<'_>) -> Files {
    evaluate(selector, graph, reading, None).unwrap()
}

/// Returns the reading of every position on the `certainty` graph, every
/// edge followed where a reach is given nothing of its own.
const fn on(certainty: Certainty) -> Reading<'static> {
    Reading {
        positive: certainty,
        negative: certainty,
        followed: &EVERY,
    }
}

/// A kind names the graph's files of that kind, and none where the graph has none.
///
/// Scenario: the files `a`, `b` and the test file `t`, and a second graph of `a` and `b` alone, are asked `kind:test` and `kind:source`.
///
/// Expected behavior:
/// - on the first graph `kind:test` names `t`, and `kind:source` names `a` and `b`;
/// - on the second `kind:test` names no file.
#[test]
fn a_kind_names_the_graph_s_files_of_that_kind_and_none_where_the_graph_has_none() {
    let files = || ["a", "b", "t"].map(str::to_owned).to_vec();
    let graph = Graph::new(files(), Vec::new(), Vec::new())
        .and_then(|graph| graph.with_tests(vec!["t".to_owned()]))
        .unwrap();
    let sources = Graph::new(files()[..2].to_vec(), Vec::new(), Vec::new()).unwrap();

    let tests = named(&graph, &Selector::kind(Kind::Test), on(Certainty::Possible));
    let source = named(
        &graph,
        &Selector::kind(Kind::Source),
        on(Certainty::Possible),
    );
    let none = named(
        &sources,
        &Selector::kind(Kind::Test),
        on(Certainty::Possible),
    );

    assert_eq!((tests, source), (set(&["t"]), set(&["a", "b"])));
    assert_eq!(none, Files::new());
}

/// Inside a rule that says nothing of tests, `kind:test` and a test file's path name no file, and outside a rule, or in a rule that judges the tests too, they name the test file.
///
/// Scenario: on the files `a` and the test file `t`, a bound with no subject counts `kind:test` united with the path `t`, at most none, saying nothing of tests and then judging the tests too; the same set is asked outside a rule.
///
/// Expected behavior:
/// - the bound that says nothing of tests is kept: its count holds no file;
/// - the bound that judges the tests is broken, its count `t`;
/// - outside a rule the set is `t`.
#[test]
fn inside_a_rule_that_says_nothing_of_tests_no_selector_names_a_test_file() {
    let graph = Graph::new(
        ["a", "t"].map(str::to_owned).to_vec(),
        Vec::new(),
        Vec::new(),
    )
    .and_then(|graph| graph.with_tests(vec!["t".to_owned()]))
    .unwrap();
    let count = Selector::union(Selector::kind(Kind::Test), Selector::paths(&["t"]));
    let bound = |universe| Rule {
        universe,
        ..Rule::bound("rule", None, &count, None, Some(0), &EVERY).remove(0)
    };

    let says_nothing = Model.judge(&graph, &bound(Universe::Sources)).unwrap();
    let with_tests = Model.judge(&graph, &bound(Universe::WithTests)).unwrap();
    let outside = Model.select(&graph, &count).unwrap();

    assert_eq!(
        (says_nothing.verdict, says_nothing.breaches.len()),
        (Verdict::Kept, 0)
    );
    assert_eq!(
        with_tests
            .breaches
            .iter()
            .map(|breach| &breach.proof)
            .collect::<Vec<_>>(),
        [&Proof::Over {
            count: 1,
            counted: vec!["t".to_owned()]
        }]
    );
    assert_eq!(outside, set(&["t"]));
}

/// The imports of a set are what its files name by one hop, and its importers what names them, neither holding its argument where nothing names it.
///
/// Scenario: `a` names `b` and `b` names `c`, each by an import statement; `a` loads `d` by a parent package, and `e` loads `a` by a folded string. The imports of `a`, of `a` and `b`, and the importers of `b` and of `a` are asked.
///
/// Expected behavior:
/// - the imports of `a` are `b` alone: not `a`, not `c`, two hops away, and not `d`, a parent package;
/// - the imports of `a` and `b` are `b` and `c`, `b` there because `a` names it;
/// - the importers of `b` are `a`, and those of `a` none, since a folded string names nothing.
#[test]
fn imports_name_what_a_set_s_files_name_by_one_hop_and_importers_what_names_them() {
    let graph = Graph::new(
        ["a", "b", "c", "d", "e"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("a", "b", Certainty::Certain),
            Edge::new("b", "c", Certainty::Certain),
            Edge::known(
                "a",
                "d",
                Certainty::Certain,
                Loads::AtImport,
                "parent package",
            ),
            Edge::known(
                "e",
                "a",
                Certainty::Certain,
                Loads::AtImport,
                "folded string",
            ),
        ],
        Vec::new(),
    )
    .unwrap();
    let ask = |selector: Selector| named(&graph, &selector, on(Certainty::Possible));

    let of_a = ask(Selector::imports(Selector::paths(&["a"])));
    let of_both = ask(Selector::imports(Selector::paths(&["a", "b"])));
    let naming_b = ask(Selector::importers(Selector::paths(&["b"])));
    let naming_a = ask(Selector::importers(Selector::paths(&["a"])));

    assert_eq!(of_a, set(&["b"]));
    assert_eq!(of_both, set(&["b", "c"]));
    assert_eq!((naming_b, naming_a), (set(&["a"]), Files::new()));
}

/// Imports follow their own point, else the rule's, and `mentioned` outside a rule, no mechanism of a rule, and the reading's graph at a positive place.
///
/// Scenario: `a` names `b` later, certainly, `c` for types only, certainly, and `d` at import, possibly, each by an import statement. On a reading that follows the edges up to `at-import` naming the parent package alone, the imports of `a` given no point, up to `loaded` and up to `mentioned`, and its reach, are asked on the possible graph; its imports up to `mentioned` on the certain graph; and its imports given no point outside a rule.
///
/// Expected behavior:
/// - given no point, its imports are `d`, at import, though the reading follows no edge by an import statement, and its reach is `a` alone;
/// - up to `loaded` they are `b` and `d`, and up to `mentioned` `b`, `c` and `d`;
/// - up to `mentioned` on the certain graph they are `b` and `c`;
/// - outside a rule, given no point, they are `b`, `c` and `d`.
#[test]
fn imports_follow_their_point_or_the_rule_s_and_no_mechanism_and_read_the_reading_s_graph() {
    let graph = Graph::new(
        ["a", "b", "c", "d"].map(str::to_owned).to_vec(),
        vec![
            Edge::known("a", "b", Certainty::Certain, Loads::Later, IMPORT_STATEMENT),
            Edge::known(
                "a",
                "c",
                Certainty::Certain,
                Loads::ForTypes,
                IMPORT_STATEMENT,
            ),
            Edge::known(
                "a",
                "d",
                Certainty::Possible,
                Loads::AtImport,
                IMPORT_STATEMENT,
            ),
        ],
        Vec::new(),
    )
    .unwrap();
    let rule = Followed::naming(Point::AtImport, &["parent package"]);
    let reading = |certainty| Reading {
        followed: &rule,
        ..on(certainty)
    };
    let a = Selector::paths(&["a"]);

    let on_possible = |selector: Selector| named(&graph, &selector, reading(Certainty::Possible));
    let rule_s = on_possible(Selector::imports(a.clone()));
    let reached = on_possible(Selector::reach(a.clone()));
    let loaded = on_possible(Selector::imports_up_to(a.clone(), Point::Loaded));
    let mentioned = on_possible(Selector::imports_up_to(a.clone(), Point::Mentioned));
    let certain = named(
        &graph,
        &Selector::imports_up_to(a.clone(), Point::Mentioned),
        reading(Certainty::Certain),
    );
    let outside = Model.select(&graph, &Selector::imports(a)).unwrap();

    assert_eq!((rule_s, reached), (set(&["d"]), set(&["a"])));
    assert_eq!(
        (loaded, mentioned),
        (set(&["b", "d"]), set(&["b", "c", "d"]))
    );
    assert_eq!(certain, set(&["b", "c"]));
    assert_eq!(outside, set(&["b", "c", "d"]));
}

/// A selector names a member in hand wherever `self` or `siblings(self)` stands, through imports and importers as through reach, and a kind names none.
///
/// Scenario: the members are six selectors: the imports of `self`, the importers of `siblings(self)`, the imports of a reach of `self` up to `loaded`, the union of a kind and the imports of a path, the reach of `self`, and `kind:test`.
///
/// Expected behavior:
/// - the first three and the reach of `self` name a member in hand;
/// - the union of a kind and the imports of a path, and `kind:test`, name none.
#[test]
fn a_selector_names_a_member_through_imports_and_importers_and_a_kind_names_none() {
    let members = [
        (Selector::imports(Selector::Member), true),
        (Selector::importers(Selector::Siblings), true),
        (
            Selector::imports_up_to(Selector::reach(Selector::Member), Point::Loaded),
            true,
        ),
        (
            Selector::union(
                Selector::kind(Kind::Source),
                Selector::imports(Selector::paths(&["a"])),
            ),
            false,
        ),
        (Selector::reach(Selector::Member), true),
        (Selector::kind(Kind::Test), false),
    ];

    let named: Vec<bool> = members
        .iter()
        .map(|(selector, _)| selector.names_a_member())
        .collect();

    let stated: Vec<bool> = members.iter().map(|(_, stated)| *stated).collect();
    assert_eq!(named, stated);
}

/// The imports and the importers of `self` name a set only where a member is in hand, and a rule that holds them where none is in hand is an error.
///
/// Scenario: on the files `a` and `b`, `a` naming `b` by an import statement, the imports of `self` and the importers of `self` are asked with no member in hand, and then with the member `a` in hand. Then three rules are judged: a forbid whose subject is the imports of `self`, a bound with no subject that counts the importers of `siblings(self)`, and a forbid of `a` whose second set is the imports of `self`.
///
/// Expected behavior:
/// - with no member in hand, the imports of `self` and the importers of `self` are each unbound;
/// - with `a` in hand, the imports of `self` are `b`, and its importers no file;
/// - the forbid whose subject is the imports of `self`, and the bound with no subject, are each unbound, judged on no graph;
/// - the forbid of `a` to the imports of `self` is judged, and broken by `a`, `b`.
#[test]
fn the_imports_and_the_importers_of_self_are_unbound_where_no_member_is_in_hand() {
    let graph = Graph::new(
        ["a", "b"].map(str::to_owned).to_vec(),
        vec![Edge::new("a", "b", Certainty::Certain)],
        Vec::new(),
    )
    .unwrap();
    let of_self = [
        Selector::imports(Selector::Member),
        Selector::importers(Selector::Member),
    ];
    let (member, siblings) = (set(&["a"]), Files::new());
    let binding = Binding {
        member: &member,
        siblings: &siblings,
        member_flipped: &member,
        siblings_flipped: &siblings,
    };
    let rule = |form| Rule {
        id: "rule".to_owned(),
        form,
        followed: EVERY.clone(),
        universe: Universe::Sources,
    };
    let forbid = |subject, to| {
        rule(Form::Forbid {
            subject: Subject {
                set: subject,
                grain: Grain::Files,
            },
            to,
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        })
    };
    let in_subject = forbid(Selector::imports(Selector::Member), Selector::paths(&["b"]));
    let in_count = Rule::bound(
        "rule",
        None,
        &Selector::importers(Selector::Siblings),
        None,
        Some(0),
        &EVERY,
    )
    .remove(0);
    let in_second_set = forbid(Selector::paths(&["a"]), Selector::imports(Selector::Member));

    let unbound = of_self
        .each_ref()
        .map(|selector| evaluate(selector, &graph, on(Certainty::Possible), None));
    let bound = of_self
        .each_ref()
        .map(|selector| evaluate(selector, &graph, on(Certainty::Possible), Some(binding)));
    let errors = [&in_subject, &in_count].map(|rule| Model.judge(&graph, rule));
    let judged = Model.judge(&graph, &in_second_set).unwrap();

    assert_eq!(unbound, [Err(Unbound), Err(Unbound)]);
    assert_eq!(bound, [Ok(set(&["b"])), Ok(Files::new())]);
    assert_eq!(errors, [Err(Unbound), Err(Unbound)]);
    assert_eq!(judged.verdict, Verdict::Broken);
    assert_eq!(
        judged
            .breaches
            .iter()
            .map(|breach| &breach.proof)
            .collect::<Vec<_>>(),
        [&Proof::Chain(vec!["a".to_owned(), "b".to_owned()])]
    );
}
