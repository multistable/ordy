// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a head pays of its base's breaches, the cause of each new breach, and the external packages of the two paired (7.6 to 7.10 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Edge, External, Followed, Graph, Loads, Point};
use crate::rules::{
    Compared, Forbids, Form, Identity, Moves, Rule, State, Step, Universe, compared, joined, judge,
    moved, paired,
};
use crate::selector::{Node, Selector};
use Certainty::{Certain, Possible};

use super::super::given::{graph, of_files, of_units};

/// Returns a forbid of the files `from` to the paths `to`.
fn forbid(from: &[&str], to: Selector) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: of_files(from),
            to,
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    }
}

/// For each breach of a head, what it reaches, its certainty and its
/// state; and for each paid breach, what it reaches and its certainty.
type Told = (Vec<(String, Certainty, State)>, Vec<(String, Certainty)>);

/// Returns, for each breach of `compared`'s head, what it reaches, its
/// certainty and its state; and for each paid breach, what it reaches and
/// its certainty.
fn told(compared: &Compared) -> Told {
    let reached = |identity: &Identity| match identity {
        Identity::Forbid {
            reached: Node::File(name) | Node::External(name) | Node::Missing(name),
            ..
        } => name.clone(),
        Identity::Acyclic { .. } | Identity::Bound { .. } => String::new(),
    };
    (
        compared
            .head
            .iter()
            .map(|stated| {
                (
                    reached(&stated.breach.identity),
                    stated.breach.certainty,
                    stated.state,
                )
            })
            .collect(),
        compared
            .paid
            .iter()
            .map(|breach| (reached(&breach.identity), breach.certainty))
            .collect(),
    )
}

/// Returns the step from `from` to the file `to`.
fn step(from: &str, to: &str) -> Step {
    Step {
        from: from.to_owned(),
        to: Node::File(to.to_owned()),
    }
}

/// A base's breach is paid by the head's breaches on the same reading: a certain one where the head has no certain breach of its identity, a possible one where the head has none at all.
///
/// Scenario: a forbid of `a` to `c`, `d` and `e`. The base has certain edges `a` to `b`, `b` to `c` and `b` to `d`, and a possible edge `b` to `e`: it owes `a` with `c` and `d` for certain and with `e` possibly. The head drops `b` to `c`, makes `b` to `d` possible, and drops `b` to `e`.
///
/// Expected behavior:
/// - the head has one breach, `a` with `d`, possible and owed, since the base has a breach of its identity;
/// - the base's `a` with `c` is paid as certain, `a` with `d` is paid as certain though the head owes it as possible, and `a` with `e` is paid as possible;
/// - the head's certain breaches, none, are the base's two less the two certain ones paid, plus no new certain one (7.7).
#[test]
fn a_base_s_breach_is_paid_where_the_head_has_none_of_its_identity_on_the_same_reading() {
    let files = ["a", "b", "c", "d", "e"];
    let base = graph(
        &files,
        &[
            ("a", "b", Certain),
            ("b", "c", Certain),
            ("b", "d", Certain),
            ("b", "e", Possible),
        ],
        &[],
    );
    let head = graph(&files, &[("a", "b", Certain), ("b", "d", Possible)], &[]);
    let rule = forbid(&["a"], Selector::paths(&["c", "d", "e"]));

    let (stated, paid) = told(&compared(&rule, &base, &head, &Moves::default()).unwrap());

    assert_eq!(stated, [("d".to_owned(), Possible, State::Owed)]);
    assert_eq!(
        paid,
        [
            ("c".to_owned(), Certain),
            ("d".to_owned(), Certain),
            ("e".to_owned(), Possible)
        ]
    );
    let on_base = judge(&rule, &base).unwrap().breaches;
    let certain_on_base = on_base
        .iter()
        .filter(|breach| breach.certainty == Certain)
        .count();
    let certain_paid = paid
        .iter()
        .filter(|(_, certainty)| *certainty == Certain)
        .count();
    let certain_new = stated
        .iter()
        .filter(|(_, certainty, state)| *certainty == Certain && *state == State::New)
        .count();
    let certain_on_head = stated
        .iter()
        .filter(|(_, certainty, _)| *certainty == Certain)
        .count();
    assert_eq!(
        (certain_on_head, certain_on_base, certain_paid, certain_new),
        (0, 2, 2, 0)
    );
    assert_eq!(
        certain_on_head + certain_paid,
        certain_on_base + certain_new
    );
}

/// The cause of a new breach is each hop of its proof that the base does not hold on the reading that found it, an edge possible on the base and certain on the head among them; a head compared with itself has none.
///
/// Scenario: a forbid of `a` to `d`. The base has certain edges `a` to `b`, a possible edge `b` to `c`, and no edge from `c`. The head makes `b` to `c` certain and adds a certain edge `c` to `d`. The head is compared with the base, and with itself.
///
/// Expected behavior:
/// - the head's one breach, `a` with `d`, is certain and new, its chain `a`, `b`, `c`, `d`;
/// - its cause is `b` to `c`, which the base holds as possible alone, then `c` to `d`; `a` to `b` is not in it;
/// - the head compared with itself owes the breach, with no cause, and pays nothing.
#[test]
fn the_cause_of_a_new_breach_is_each_hop_that_the_base_does_not_hold_on_its_reading() {
    let files = ["a", "b", "c", "d"];
    let base = graph(&files, &[("a", "b", Certain), ("b", "c", Possible)], &[]);
    let head = graph(
        &files,
        &[
            ("a", "b", Certain),
            ("b", "c", Certain),
            ("c", "d", Certain),
        ],
        &[],
    );
    let rule = forbid(&["a"], Selector::paths(&["d"]));

    let against_base = compared(&rule, &base, &head, &Moves::default()).unwrap();
    let with_itself = compared(&rule, &head, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&against_base).0,
        [("d".to_owned(), Certain, State::New)]
    );
    assert_eq!(
        against_base.head.first().map(|stated| stated.cause.clone()),
        Some(vec![step("b", "c"), step("c", "d")])
    );
    assert_eq!(
        told(&with_itself).0,
        [("d".to_owned(), Certain, State::Owed)]
    );
    assert!(
        with_itself
            .head
            .iter()
            .all(|stated| stated.cause.is_empty())
    );
    assert_eq!(with_itself.paid, []);
}

/// A forbid with `direct = true` holds a hop on the base only by an edge by which the first file names the second up to its point, so an edge known by its parent package holds none.
///
/// Scenario: a forbid with `direct = true` of `m.py` to `r.py`, following every edge. The base's certain edge `m.py` to `r.py` is known by a parent package; the head's is known by an import statement.
///
/// Expected behavior:
/// - the base has no breach, since `m.py` does not name `r.py`;
/// - the head's one breach, `m.py` with `r.py`, is certain and new;
/// - its cause is `m.py` to `r.py`: the base's edge, which the rule follows but by which `m.py` names nothing, does not hold it.
#[test]
fn a_hop_of_a_direct_forbid_is_held_only_by_an_edge_by_which_the_file_names_the_other() {
    let files = vec!["m.py".to_owned(), "r.py".to_owned()];
    let by = |mechanism: &str| {
        let edge = Edge::known("m.py", "r.py", Certain, Loads::AtImport, mechanism);
        Graph::new(files.clone(), vec![edge], Vec::new()).unwrap()
    };
    let (base, head) = (by("parent package"), by("import statement"));
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: of_files(&["m.py"]),
            to: Selector::paths(&["r.py"]),
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };

    let on_base = judge(&rule, &base).unwrap();
    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(on_base.breaches, []);
    assert_eq!(told(&against).0, [("r.py".to_owned(), Certain, State::New)]);
    assert_eq!(
        against.head.first().map(|stated| stated.cause.clone()),
        Some(vec![step("m.py", "r.py")])
    );
}

/// A forbid with `direct = true` holds a hop on the base only by an edge by which the first file names the second within the rule's point, so a naming edge past the point holds none, and neither does an edge at import known by a parent package (tree G).
///
/// Scenario: a forbid with `direct = true` of `m.py` to `r.py`, following the edges at import. The base has two certain edges from `m.py` to `r.py`: one known by an import statement whose target loads later, past the rule's point, and one at import known by a parent package. The head's certain edge from `m.py` to `r.py` is known by an import statement at import.
///
/// Expected behavior:
/// - the base has no breach;
/// - the head's one breach, `m.py` with `r.py`, is certain and new;
/// - its cause is `m.py` to `r.py`: neither base edge holds it, the one past the point and the one by which `m.py` names nothing.
#[test]
fn a_hop_of_a_direct_forbid_is_held_only_by_a_naming_edge_within_the_rule_s_point() {
    let files = vec!["m.py".to_owned(), "r.py".to_owned()];
    let base = Graph::new(
        files.clone(),
        vec![
            Edge::known("m.py", "r.py", Certain, Loads::Later, "import statement"),
            Edge::known("m.py", "r.py", Certain, Loads::AtImport, "parent package"),
        ],
        Vec::new(),
    )
    .unwrap();
    let statement = Edge::known("m.py", "r.py", Certain, Loads::AtImport, "import statement");
    let head = Graph::new(files, vec![statement], Vec::new()).unwrap();
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: of_files(&["m.py"]),
            to: Selector::paths(&["r.py"]),
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed {
            up_to: Point::AtImport,
            mechanisms: None,
        },
        universe: Universe::Sources,
    };

    let on_base = judge(&rule, &base).unwrap();
    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(on_base.breaches, []);
    assert_eq!(told(&against).0, [("r.py".to_owned(), Certain, State::New)]);
    assert_eq!(
        against.head.first().map(|stated| stated.cause.clone()),
        Some(vec![step("m.py", "r.py")])
    );
}

/// A new breach whose member and what it reaches are on the base as on the head joined nothing of the rule's sets, and its cause holds a hop.
///
/// Scenario: a forbid of `a` to `c`. Both graphs have the files `a`, `b` and `c` and a certain edge `a` to `b`; the head adds a certain edge `b` to `c`.
///
/// Expected behavior:
/// - the head's one breach, `a` with `c`, is certain and new, its cause `b` to `c`;
/// - it joined none of the rule's sets: `a` is the same member on the base, whose second set holds `c`.
#[test]
fn a_new_breach_of_a_member_and_a_file_that_the_base_holds_joined_nothing() {
    let files = ["a", "b", "c"];
    let base = graph(&files, &[("a", "b", Certain)], &[]);
    let head = graph(&files, &[("a", "b", Certain), ("b", "c", Certain)], &[]);
    let rule = forbid(&["a"], Selector::paths(&["c"]));

    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();

    let new = against.head.first().unwrap();
    assert_eq!(told(&against).0, [("c".to_owned(), Certain, State::New)]);
    assert_eq!(new.cause, [step("b", "c")]);
    assert!(
        !joined(
            &rule,
            (&base, &head),
            &new.breach,
            (
                &paired(&base, &head),
                &moved(&base, &head, &Moves::default())
            )
        )
        .unwrap()
    );
}

/// A new breach whose proof the base holds whole has an empty cause, and its member joined the rule's sets.
///
/// Scenario: a forbid at the grain of units, of the units that hold `a` or `b`, to `c`. Both graphs have a certain edge `a` to `c`; the base's unit `u` holds `b` alone, and the head's holds `a` and `b`.
///
/// Expected behavior:
/// - the head's one breach, `u` with `c`, is certain and new, its chain `a`, `c`;
/// - its cause is empty, since the base holds `a` to `c` in the rule's universe;
/// - its member joined the rule's sets: `u` holds other files on the base.
#[test]
fn a_new_breach_with_an_empty_cause_is_one_whose_member_joined_the_rule_s_sets() {
    let files = ["a", "b", "c"];
    let base = graph(&files, &[("a", "c", Certain)], &[("u", &["b"])]);
    let head = graph(&files, &[("a", "c", Certain)], &[("u", &["a", "b"])]);
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: of_units(&["a", "b"]),
            to: Selector::paths(&["c"]),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };

    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();

    let new = against.head.first().unwrap();
    assert_eq!(against.head.len(), 1);
    assert_eq!((new.breach.certainty, new.state), (Certain, State::New));
    assert_eq!(
        new.breach.proof,
        crate::rules::Proof::Chain(vec!["a".to_owned(), "c".to_owned()])
    );
    assert_eq!(new.cause, Vec::<Step>::new());
    assert!(
        joined(
            &rule,
            (&base, &head),
            &new.breach,
            (
                &paired(&base, &head),
                &moved(&base, &head, &Moves::default())
            )
        )
        .unwrap()
    );
}

/// A new breach whose proof the base holds whole, but steps through the base's set to avoid, has an empty cause, and the set to avoid is what changed.
///
/// Scenario: a forbid of `a` to `c` avoiding the unit `v`. Both graphs have certain edges `a` to `b` and `b` to `c`; the base's `v` holds `b`, and the head's holds `c` alone.
///
/// Expected behavior:
/// - the base has no breach: its one route steps through `b`, which it avoids;
/// - the head's one breach, `a` with `c`, is certain and new, its chain `a`, `b`, `c`, and its cause empty;
/// - it joined the rule's sets: the base's set to avoid holds `b`, a step of its proof.
#[test]
fn a_new_breach_whose_step_the_base_avoids_has_an_empty_cause_and_joined_the_rule_s_sets() {
    let files = ["a", "b", "c"];
    let edges = [("a", "b", Certain), ("b", "c", Certain)];
    let base = graph(&files, &edges, &[("v", &["b"])]);
    let head = graph(&files, &edges, &[("v", &["c"])]);
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: of_files(&["a"]),
            to: Selector::paths(&["c"]),
            forbids: Forbids::Reaching,
            avoiding: Some(Selector::unit("v")),
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };

    let on_base = judge(&rule, &base).unwrap();
    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();

    let new = against.head.first().unwrap();
    assert_eq!(on_base.breaches, []);
    assert_eq!(against.head.len(), 1);
    assert_eq!((new.breach.certainty, new.state), (Certain, State::New));
    assert_eq!(
        new.breach.proof,
        crate::rules::Proof::Chain(vec!["a".to_owned(), "b".to_owned(), "c".to_owned()])
    );
    assert_eq!(new.cause, Vec::<Step>::new());
    assert!(
        joined(
            &rule,
            (&base, &head),
            &new.breach,
            (
                &paired(&base, &head),
                &moved(&base, &head, &Moves::default())
            )
        )
        .unwrap()
    );
}

/// Returns `graph` with each of `externals`, a file and a package, named at import.
fn naming(graph: Graph, externals: &[(&str, &str)]) -> Graph {
    graph
        .with_externals(
            externals
                .iter()
                .map(|&(file, package)| External {
                    file: file.to_owned(),
                    package: package.to_owned(),
                    loads: Loads::AtImport,
                })
                .collect(),
        )
        .unwrap()
}

/// External packages pair by the same name, or where one graph names by a longer dotted name what the other names by a shorter one and neither names the other's, so that a forbid's breach of a package keeps its identity across the two.
///
/// Scenario: a forbid of `a` to `ext:google`. The base's `a` names `google` and `googleapis`; the head's `a` names `google.cloud` and `google.auth` and `googleapis`, as a head whose codebase gains the namespace package `google`. A second head names `google` and `google.cloud` both.
///
/// Expected behavior:
/// - against the first head, `google` is paired with `google.auth` and `google.cloud`, `googleapis` with itself, and the pairing is not one to one;
/// - the head's two breaches are owed, and nothing is paid;
/// - against the second head, `google` is paired with `google` alone, since that head names both names.
#[test]
fn external_packages_pair_by_name_or_by_a_name_that_one_graph_extends() {
    let files = ["a"];
    let base = naming(
        graph(&files, &[], &[]),
        &[("a", "google"), ("a", "googleapis")],
    );
    let head = naming(
        graph(&files, &[], &[]),
        &[
            ("a", "google.cloud"),
            ("a", "google.auth"),
            ("a", "googleapis"),
        ],
    );
    let both = naming(
        graph(&files, &[], &[]),
        &[("a", "google"), ("a", "google.cloud")],
    );
    let rule = forbid(&["a"], Selector::External("google".to_owned()));

    let packages = paired(&base, &head);
    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(packages.heads("google"), ["google.auth", "google.cloud"]);
    assert_eq!(packages.heads("googleapis"), ["googleapis"]);
    assert!(!packages.one_to_one());
    assert_eq!(
        told(&against),
        (
            vec![
                ("google.auth".to_owned(), Certain, State::Owed),
                ("google.cloud".to_owned(), Certain, State::Owed)
            ],
            Vec::new()
        )
    );
    assert_eq!(paired(&base, &both).heads("google"), ["google"]);
}
