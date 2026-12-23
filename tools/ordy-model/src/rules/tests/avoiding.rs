// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid and an acyclic rule with a set to avoid, against 1.32 to 1.34, 1.23 and 4.2 of `docs/spec/rules.md`.

use crate::graph::Certainty::{Certain, Possible};
use crate::graph::{EVERY, External, Followed, Graph, Loads, Means};
use crate::rules::{
    Breach, Forbids, Form, Holds, Identity, Member, Proof, Route, Rule, Universe, Unmatched,
    Verdict, declared, holds, judge,
};
use crate::selector::{Node, Selector};

use super::given::{files, graph, of_files};

/// Returns the graph of the files `a`, `b`, `c` and `d`: `a` loads `b`
/// and `b` loads `c`, certainly; `a` loads `d` possibly, and `d` loads `c`
/// certainly; and `c` names the package `httpx`.
fn written() -> Graph {
    graph(
        &["a", "b", "c", "d"],
        &[
            ("a", "b", Certain),
            ("b", "c", Certain),
            ("a", "d", Possible),
            ("d", "c", Certain),
        ],
        &[],
    )
    .with_externals(vec![External {
        file: "c".to_owned(),
        package: "httpx".to_owned(),
        loads: Loads::AtImport,
        means: Means::Statement,
    }])
    .unwrap()
}

/// Returns the forbid `pure` of the files `subject` to `to`, saying
/// `forbids`, avoiding `avoiding`.
fn forbid(subject: &[&str], to: Selector, forbids: Forbids, avoiding: Option<Selector>) -> Rule {
    Rule {
        id: "pure".to_owned(),
        form: Form::Forbid {
            subject: of_files(subject),
            to,
            forbids,
            avoiding,
            granted: Vec::new(),
        },
        followed: Followed::up_to(EVERY.up_to),
        universe: Universe::Sources,
    }
}

/// Returns the breach of `pure` by the file `member` of `reached`, proved
/// by `chain`, of `certainty`.
fn breach(
    member: &str,
    reached: Node,
    chain: &[&str],
    certainty: crate::graph::Certainty,
) -> Breach {
    Breach {
        identity: Identity::Forbid {
            rule: "pure".to_owned(),
            member: Member::File(member.to_owned()),
            reached,
        },
        proof: Proof::Chain(files(chain)),
        certainty,
    }
}

/// A forbid with a set to avoid breaches only by a route that takes no step in the set, a step being a file between the route's first and its last.
///
/// Scenario: on the graph written by hand, `a` is forbidden to reach `c` and then `ext:httpx`, avoiding nothing, avoiding `b`, and avoiding `b` and `d`.
///
/// Expected behavior:
/// - avoiding nothing, `c` is reached by `a`, `b` and `c`, certain, and `httpx` by `a`, `b`, `c` and the package, certain;
/// - avoiding `b`, `c` is reached by `a`, `d` and `c` alone, possible as the edge from `a` to `d` is, and `httpx` by `a`, `d`, `c` and the package, possible;
/// - avoiding `b` and `d`, both forbids are kept.
#[test]
fn a_forbid_with_a_set_to_avoid_breaches_by_a_route_that_takes_no_step_in_it() {
    let graph = written();
    let judged = |to: Selector, avoiding: &[&str]| {
        let avoiding = (!avoiding.is_empty()).then(|| Selector::paths(avoiding));
        judge(&forbid(&["a"], to, Forbids::Reaching, avoiding), &graph).unwrap()
    };
    let file = || Selector::paths(&["c"]);
    let package = || Selector::external("httpx");

    let open = [judged(file(), &[]), judged(package(), &[])];
    let round = [judged(file(), &["b"]), judged(package(), &["b"])];
    let shut = [judged(file(), &["b", "d"]), judged(package(), &["b", "d"])];

    assert_eq!(
        open.map(|judged| judged.breaches),
        [
            vec![breach(
                "a",
                Node::File("c".to_owned()),
                &["a", "b", "c"],
                Certain
            )],
            vec![breach(
                "a",
                Node::External("httpx".to_owned()),
                &["a", "b", "c", "httpx"],
                Certain
            )],
        ]
    );
    assert_eq!(
        round.map(|judged| (judged.verdict, judged.breaches)),
        [
            (
                Verdict::PossiblyBroken,
                vec![breach(
                    "a",
                    Node::File("c".to_owned()),
                    &["a", "d", "c"],
                    Possible
                )]
            ),
            (
                Verdict::PossiblyBroken,
                vec![breach(
                    "a",
                    Node::External("httpx".to_owned()),
                    &["a", "d", "c", "httpx"],
                    Possible
                )]
            ),
        ]
    );
    assert_eq!(
        shut.map(|judged| judged.verdict),
        [Verdict::Kept, Verdict::Kept]
    );
}

/// A member's file in the set to avoid still starts a route, and a file of the second set in it still ends one: neither is a step.
///
/// Scenario: on the graph written by hand, `b` is forbidden to reach `c`, avoiding `b` and `c`.
///
/// Expected behavior:
/// - the forbid is broken by `b` with `c`, by `b` and `c`, certain.
#[test]
fn a_route_starts_and_ends_in_the_set_to_avoid() {
    let graph = written();
    let rule = forbid(
        &["b"],
        Selector::paths(&["c"]),
        Forbids::Reaching,
        Some(Selector::paths(&["b", "c"])),
    );

    let judged = judge(&rule, &graph).unwrap();

    assert_eq!(
        (judged.verdict, judged.breaches),
        (
            Verdict::Broken,
            vec![breach(
                "b",
                Node::File("c".to_owned()),
                &["b", "c"],
                Certain
            )]
        )
    );
}

/// A set to avoid that names the member in hand makes the forbid an error, judged on no graph and of which no finding is stated.
///
/// Scenario: on the graph written by hand, `a` is forbidden to reach `c` avoiding `self`, and then avoiding `siblings(self)`.
///
/// Expected behavior:
/// - each judgment is refused as unbound;
/// - so is what of each declaration matches nothing.
#[test]
fn a_set_to_avoid_that_names_the_member_is_an_error() {
    let graph = written();
    let rules = [Selector::Member, Selector::Siblings].map(|named| {
        forbid(
            &["a"],
            Selector::paths(&["c"]),
            Forbids::Reaching,
            Some(named),
        )
    });

    let judged = rules.clone().map(|rule| judge(&rule, &graph).is_err());
    let matched = rules.map(|rule| declared(&rule, &graph).is_err());

    assert_eq!(judged, [true, true]);
    assert_eq!(matched, [true, true]);
}

/// A forbid with `direct = true` finds with a set to avoid what it finds without it: a hop has no step.
///
/// Scenario: on the graph written by hand, `a` is forbidden to name `b`, avoiding nothing, and then avoiding `b`.
///
/// Expected behavior:
/// - both are broken by `a` with `b`, by `a` and `b`, certain, and are equal.
#[test]
fn a_forbid_that_names_finds_the_same_with_a_set_to_avoid() {
    let graph = written();
    let named = |avoiding| {
        judge(
            &forbid(&["a"], Selector::paths(&["b"]), Forbids::Naming, avoiding),
            &graph,
        )
        .unwrap()
    };

    let without = named(None);
    let with = named(Some(Selector::paths(&["b"])));

    assert_eq!(
        without.breaches,
        vec![breach(
            "a",
            Node::File("b".to_owned()),
            &["a", "b"],
            Certain
        )]
    );
    assert_eq!(with, without);
}

/// A set to avoid stands at a negative place, and its paths are patterns of the rule.
///
/// Scenario: a forbid of `a` to `c` avoiding the paths `b`, then avoiding the reach of `b`, then avoiding the path `gone`, which names no file of the graph written by hand.
///
/// Expected behavior:
/// - avoiding a set of paths, the forbid holds on smaller graphs;
/// - avoiding a reach, which reads the graph at a negative place, its sign is not known;
/// - avoiding `gone`, the path `gone` matches nothing, and nothing else does.
#[test]
fn a_set_to_avoid_is_negative_and_its_paths_are_patterns() {
    let graph = written();
    let avoiding = |set| {
        forbid(
            &["a"],
            Selector::paths(&["c"]),
            Forbids::Reaching,
            Some(set),
        )
    };

    let paths = holds(&avoiding(Selector::paths(&["b"])));
    let reach = holds(&avoiding(Selector::reach(Selector::paths(&["b"]))));
    let gone = declared(&avoiding(Selector::paths(&["gone"])), &graph).unwrap();

    assert_eq!(paths, Holds::OnSmaller);
    assert_eq!(reach, Holds::Unknown);
    assert_eq!(
        gone.into_iter().collect::<Vec<_>>(),
        vec![Unmatched::Path("gone".to_owned())]
    );
}

/// An acyclic rule with a set to avoid breaches only where two members reach each other by routes there and back that take no step in the set; a member's own file still starts and ends one.
///
/// Scenario: `a` loads `p`, `p` loads `b` and `b` loads `a`, certainly; the members are `a` and `b`, judged avoiding nothing, avoiding `p`, and avoiding `a` and `b` themselves.
///
/// Expected behavior:
/// - avoiding nothing, `a` and `b` are a breach, there through `p` and back by one hop;
/// - avoiding `p`, they are none: every route from `a` to `b` steps through it;
/// - avoiding the members alone, they are a breach as before, since neither is a step.
#[test]
fn an_acyclic_rule_with_a_set_to_avoid_breaches_by_routes_that_take_no_step_in_it() {
    let graph = graph(
        &["a", "b", "p"],
        &[
            ("a", "p", Certain),
            ("p", "b", Certain),
            ("b", "a", Certain),
        ],
        &[],
    );
    let judged = |avoiding: &[&str]| {
        let rule = Rule {
            id: "pure".to_owned(),
            form: Form::Acyclic {
                subject: of_files(&["a", "b"]),
                avoiding: (!avoiding.is_empty()).then(|| Selector::paths(avoiding)),
            },
            followed: Followed::up_to(EVERY.up_to),
            universe: Universe::Sources,
        };
        judge(&rule, &graph).unwrap().breaches
    };
    let cycle = Breach {
        identity: Identity::Acyclic {
            rule: "pure".to_owned(),
            first: Member::File("a".to_owned()),
            second: Member::File("b".to_owned()),
        },
        proof: Proof::Cycle {
            there: Route::direct(files(&["a", "p", "b"])),
            back: Route::direct(files(&["b", "a"])),
        },
        certainty: Certain,
    };

    let (open, round, own) = (judged(&[]), judged(&["p"]), judged(&["a", "b"]));

    assert_eq!(open, std::slice::from_ref(&cycle));
    assert_eq!(round, []);
    assert_eq!(own, [cycle]);
}
