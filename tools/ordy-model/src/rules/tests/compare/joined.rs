// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a new breach joined of its rule's sets, where its cause is empty: a member new to them, a member that a route of its proof passes and that is new to them, or a step that the base's set to avoid holds (7.9 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Followed, Graph};
use crate::rules::{
    Breach, Forbids, Form, Identity, Member, Moves, Proof, Route, Rule, State, Step, Universe,
    compared, joined, judge, moved, paired,
};
use crate::selector::Selector;
use Certainty::Certain;

use super::super::given::{graph, of_files, of_units};
use super::paid::{forbid, step, told};

/// Returns whether `breach`, new on `head` against `base`, joined the sets
/// of `rule`, its files paired by their paths.
fn joined_of(rule: &Rule, (base, head): (&Graph, &Graph), breach: &Breach) -> bool {
    let files = moved(base, head, &Moves::default());
    joined(rule, (base, head), breach, (&paired(base, head), &files)).unwrap()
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
    assert!(!joined_of(&rule, (&base, &head), &new.breach));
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
        Proof::Chain(vec!["a".to_owned(), "c".to_owned()])
    );
    assert_eq!(new.cause, Vec::<Step>::new());
    assert!(joined_of(&rule, (&base, &head), &new.breach));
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
        Proof::Chain(vec!["a".to_owned(), "b".to_owned(), "c".to_owned()])
    );
    assert_eq!(new.cause, Vec::<Step>::new());
    assert!(joined_of(&rule, (&base, &head), &new.breach));
}

/// A new breach of an acyclic rule whose route there passes a member that gained a file has an empty cause, and the member passed is what changed.
///
/// Scenario: an acyclic rule of the units of `a`, `b`, `c1` and `c2`. Both graphs have certain edges `a` to `c1`, `c2` to `b` and `b` to `a`; the base's unit `c` holds `c1` alone and its unit `d` holds `c2`, and the head's `c` holds both.
///
/// Expected behavior:
/// - the base has no breach: no route from `a` goes on from `c1`;
/// - on the head `a` reaches `b` by passing `c`, coming to it at `c1` and going on from `c2`, and its breach with `b` is new with an empty cause, since the base holds every hop of its proof;
/// - `a` and `b` are on the base as on the head, and the breach joined the rule's sets by `c`, the member passed, which gained a file.
#[test]
fn a_new_breach_whose_route_passes_a_member_that_gained_a_file_joined_the_rule_s_sets() {
    let files = ["a", "b", "c1", "c2"];
    let edges = [
        ("a", "c1", Certain),
        ("c2", "b", Certain),
        ("b", "a", Certain),
    ];
    let (a, b) = (&["a"][..], &["b"][..]);
    let base = graph(
        &files,
        &edges,
        &[("a", a), ("b", b), ("c", &["c1"]), ("d", &["c2"])],
    );
    let head = graph(&files, &edges, &[("a", a), ("b", b), ("c", &["c1", "c2"])]);
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Acyclic {
            subject: of_units(&files),
            avoiding: None,
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };
    let unit = |name: &str| Member::Unit(name.to_owned());

    let on_base = judge(&rule, &base).unwrap();
    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();

    let found = against.head.iter().find(|stated| {
        matches!(&stated.breach.identity, Identity::Acyclic { first, second, .. } if (first, second) == (&unit("a"), &unit("b")))
    });
    let new = found.unwrap();
    let there = Route {
        chain: vec!["a".to_owned(), "c1".to_owned()],
        passed: vec![(unit("c"), vec!["c2".to_owned(), "b".to_owned()])],
    };
    assert_eq!(on_base.breaches, []);
    assert_eq!((new.breach.certainty, new.state), (Certain, State::New));
    assert_eq!(
        new.breach.proof,
        Proof::Cycle {
            there,
            back: Route::direct(vec!["b".to_owned(), "a".to_owned()])
        }
    );
    assert_eq!(new.cause, Vec::<Step>::new());
    assert!(joined_of(&rule, (&base, &head), &new.breach));
}
