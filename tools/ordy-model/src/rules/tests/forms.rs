// SPDX-License-Identifier: MIT OR Apache-2.0
//! The three forms: what breaks each, a breach's identity, and its proof (sections 1 to 3 of `docs/spec/rules.md`).

use crate::graph::Certainty::Certain;
use crate::graph::{Edge, Followed, IMPORT_STATEMENT, Loads, Point};
use crate::rules::{
    Breach, Forbids, Form, Grain, Identity, Judgment, Member, Proof, Route, Rule, Side, Subject,
    Universe, Verdict, judge,
};
use crate::selector::{Node, Selector, Unbound};

use super::given::{files, graph, of_files, of_units};

/// Returns a certain breach of `identity` with `proof`.
fn certain(identity: Identity, proof: Proof) -> Breach {
    Breach {
        identity,
        proof,
        certainty: Certain,
    }
}

/// Returns the identity of a forbid's breach by the rule `rule`.
fn forbidden(member: Member, reached: &str) -> Identity {
    Identity::Forbid {
        rule: "rule".to_owned(),
        member,
        reached: Node::File(reached.to_owned()),
    }
}

/// Returns the rule `rule` of `form`.
fn rule(form: Form) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form,
        followed: Followed::default(),
        universe: Universe::Sources,
    }
}

/// A forbid breaches each pair of a member and a file of its second set that the member reaches, with the chain as its proof.
///
/// Scenario: certain edges `a` to `b`, `b` to `c` and `x` to `c`; a forbid of the members `a` and `x`, at the grain of files, whose second set is `c` and `a`.
///
/// Expected behavior:
/// - the rule is broken by exactly three breaches: `a` with `a`, whose chain is `a` alone; `a` with `c`, by `a`, `b`, `c`; `x` with `c`, by `x`, `c`.
#[test]
fn a_forbid_breaches_each_member_and_file_it_reaches_with_the_chain() {
    let graph = graph(
        &["a", "b", "c", "x"],
        &[
            ("a", "b", Certain),
            ("b", "c", Certain),
            ("x", "c", Certain),
        ],
        &[],
    );
    let forbid = rule(Form::Forbid {
        subject: of_files(&["a", "x"]),
        to: Selector::paths(&["c", "a"]),
        forbids: Forbids::Reaching,
        avoiding: None,
        granted: Vec::new(),
    });

    let judged = judge(&forbid, &graph);

    let file = |name: &str| Member::File(name.to_owned());
    let breaches = vec![
        certain(forbidden(file("a"), "a"), Proof::Chain(files(&["a"]))),
        certain(
            forbidden(file("a"), "c"),
            Proof::Chain(files(&["a", "b", "c"])),
        ),
        certain(forbidden(file("x"), "c"), Proof::Chain(files(&["x", "c"]))),
    ];
    assert_eq!(
        judged,
        Ok(Judgment {
            verdict: Verdict::Broken,
            breaches
        })
    );
}

/// A forbid from each unit to `siblings(self)` breaches each unit that reaches another, a unit holding only the files of the set that are in it.
///
/// Scenario: the units `u1` (`p1`, `q1`), `u2` (`p2`) and `u3` (`p3`), certain edges `q1` to `p2` and `p3` to `p1`; a forbid at the grain of units whose second set is `siblings(self)`, first of the set of all four files, then of `p1`, `p2` and `p3` alone.
///
/// Expected behavior:
/// - of all four files, `u1` breaches with `p2` by `q1`, `p2`, and `u3` with `p1` by `p3`, `p1`;
/// - of the three, `u1` holds `p1` alone and breaches nothing, and `u3` still breaches with `p1`.
#[test]
fn a_forbid_from_each_unit_to_its_siblings_breaches_each_unit_that_reaches_another() {
    let units: [(&str, &[&str]); 3] = [("u1", &["p1", "q1"]), ("u2", &["p2"]), ("u3", &["p3"])];
    let graph = graph(
        &["p1", "p2", "p3", "q1"],
        &[("q1", "p2", Certain), ("p3", "p1", Certain)],
        &units,
    );
    let peers = |paths: &[&str]| {
        rule(Form::Forbid {
            subject: of_units(paths),
            to: Selector::Siblings,
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        })
    };

    let all = judge(&peers(&["p1", "p2", "p3", "q1"]), &graph).unwrap();
    let three = judge(&peers(&["p1", "p2", "p3"]), &graph).unwrap();

    let unit = |name: &str| Member::Unit(name.to_owned());
    let u3 = certain(
        forbidden(unit("u3"), "p1"),
        Proof::Chain(files(&["p3", "p1"])),
    );
    assert_eq!(
        all.breaches,
        [
            certain(
                forbidden(unit("u1"), "p2"),
                Proof::Chain(files(&["q1", "p2"]))
            ),
            u3.clone()
        ]
    );
    assert_eq!(three.breaches, [u3]);
}

/// An acyclic rule breaches each pair of members that reach each other, with the chain there and the chain back as its proof.
///
/// Scenario: certain edges `a` to `b`, `b` to `a` and `b` to `c`; an acyclic rule of `a`, `b` and `c` at the grain of files, and one at the grain of units where `u` holds `a` and `v` holds `b` and `c`.
///
/// Expected behavior:
/// - at the grain of files the one breach is `a` with `b`, there by `a`, `b` and back by `b`, `a`; `c` reaches no member;
/// - at the grain of units the one breach is `u` with `v`, by the same two chains.
#[test]
fn an_acyclic_rule_breaches_each_pair_of_members_that_reach_each_other_with_the_cycle() {
    let graph = graph(
        &["a", "b", "c"],
        &[
            ("a", "b", Certain),
            ("b", "a", Certain),
            ("b", "c", Certain),
        ],
        &[("u", &["a"]), ("v", &["b", "c"])],
    );
    let of = |subject| {
        rule(Form::Acyclic {
            subject,
            avoiding: None,
        })
    };

    let on_files = judge(&of(of_files(&["a", "b", "c"])), &graph).unwrap();
    let on_units = judge(&of(of_units(&["a", "b", "c"])), &graph).unwrap();

    let cycle = || Proof::Cycle {
        there: Route::direct(files(&["a", "b"])),
        back: Route::direct(files(&["b", "a"])),
    };
    let pair = |first: Member, second: Member| Identity::Acyclic {
        rule: "rule".to_owned(),
        first,
        second,
    };
    let (file, unit) = (
        |name: &str| Member::File(name.to_owned()),
        |name: &str| Member::Unit(name.to_owned()),
    );
    assert_eq!(
        on_files.breaches,
        [certain(pair(file("a"), file("b")), cycle())]
    );
    assert_eq!(
        on_units.breaches,
        [certain(pair(unit("u"), unit("v")), cycle())]
    );
}

/// A bound's upper side breaches each member whose count holds more files than the limit, and its lower side each whose count holds fewer.
///
/// Scenario: certain edges `a` to `b` and `b` to `c`; for each of `a`, `b` and `c`, an upper side of 2 on the reach of `self`, and a lower side of 2 on the dependents of `self`.
///
/// Expected behavior:
/// - the upper side's one breach is `a`, whose reach holds 3 files, `a`, `b` and `c`; `b`'s holds 2, the limit, and is kept;
/// - the lower side's one breach is `a`, whose dependents hold 1 file and lack 1; `b`'s hold 2, the limit, and are kept.
#[test]
fn a_bound_breaches_each_member_whose_count_is_over_or_under_its_limit() {
    let graph = graph(
        &["a", "b", "c"],
        &[("a", "b", Certain), ("b", "c", Certain)],
        &[],
    );
    let bound = |count, side| {
        rule(Form::Bound {
            subject: Some(of_files(&["a", "b", "c"])),
            count,
            side,
            limit: 2,
        })
    };

    let upper = judge(
        &bound(Selector::reach(Selector::Member), Side::Upper),
        &graph,
    )
    .unwrap();
    let lower = judge(
        &bound(Selector::dependents(Selector::Member), Side::Lower),
        &graph,
    )
    .unwrap();

    let side = |side| Identity::Bound {
        rule: "rule".to_owned(),
        side,
        member: Some(Member::File("a".to_owned())),
    };
    assert_eq!(
        upper.breaches,
        [certain(
            side(Side::Upper),
            Proof::Over {
                count: 3,
                counted: files(&["a", "b", "c"])
            }
        )]
    );
    assert_eq!(
        lower.breaches,
        [certain(
            side(Side::Lower),
            Proof::Under { count: 1, lacks: 1 }
        )]
    );
}

/// A bound declared with both sides is two rules of the bound's id, the lower side first, each judged and breached on its own.
///
/// Scenario: a bound `rule` with no subject on the paths `a`, `b` and `c`, at least 1 and at most 2, is declared and each of its rules judged; then one with neither limit is declared.
///
/// Expected behavior:
/// - it is two rules, `rule` on its lower side with the limit 1 and `rule` on its upper side with the limit 2;
/// - the lower side is kept, and the upper side is broken by the count itself, with no member, holding 3 files;
/// - a bound with neither limit is no rule.
#[test]
fn a_bound_with_both_sides_is_two_rules_each_judged_on_its_own() {
    let graph = graph(&["a", "b", "c"], &[], &[]);
    let count = Selector::paths(&["a", "b", "c"]);

    let rules = Rule::bound("rule", None, &count, Some(1), Some(2), &Followed::default());
    let judged: Vec<Judgment> = rules
        .iter()
        .map(|rule| judge(rule, &graph).unwrap())
        .collect();

    let side = |side, limit| {
        rule(Form::Bound {
            subject: None,
            count: count.clone(),
            side,
            limit,
        })
    };
    assert_eq!(rules, [side(Side::Lower, 1), side(Side::Upper, 2)]);
    let over = certain(
        Identity::Bound {
            rule: "rule".to_owned(),
            side: Side::Upper,
            member: None,
        },
        Proof::Over {
            count: 3,
            counted: files(&["a", "b", "c"]),
        },
    );
    assert_eq!(
        judged,
        [
            Judgment {
                verdict: Verdict::Kept,
                breaches: Vec::new()
            },
            Judgment {
                verdict: Verdict::Broken,
                breaches: vec![over]
            }
        ]
    );
    assert_eq!(
        Rule::bound("rule", None, &count, None, None, &Followed::default()),
        []
    );
}

/// A rule that holds `self` or `siblings(self)` where no member is in hand is an error, judged on no graph; in a forbid's second set it is no error.
///
/// Scenario: on a graph of `a` alone, four rules are judged: a forbid whose subject is `self`, an acyclic rule whose subject holds `self` in a union, a bound with no subject that counts `siblings(self)`, and a forbid of `a` whose second set is `self`.
///
/// Expected behavior:
/// - the first three are each unbound;
/// - the last is broken by `a` with `a`, by the chain `a`.
#[test]
fn a_rule_that_names_a_member_where_none_is_in_hand_is_an_error() {
    let graph = graph(&["a"], &[], &[]);
    let in_subject = rule(Form::Forbid {
        subject: Subject {
            set: Selector::Member,
            grain: Grain::Files,
        },
        to: Selector::paths(&["a"]),
        forbids: Forbids::Reaching,
        avoiding: None,
        granted: Vec::new(),
    });
    let in_acyclic = rule(Form::Acyclic {
        subject: Subject {
            set: Selector::union(Selector::paths(&["a"]), Selector::Member),
            grain: Grain::Files,
        },
        avoiding: None,
    });
    let in_bound = rule(Form::Bound {
        subject: None,
        count: Selector::Siblings,
        side: Side::Upper,
        limit: 0,
    });
    let in_second_set = rule(Form::Forbid {
        subject: of_files(&["a"]),
        to: Selector::Member,
        forbids: Forbids::Reaching,
        avoiding: None,
        granted: Vec::new(),
    });

    let unbound = [&in_subject, &in_acyclic, &in_bound].map(|rule| judge(rule, &graph));
    let bound = judge(&in_second_set, &graph).unwrap();

    assert_eq!(unbound, [Err(Unbound), Err(Unbound), Err(Unbound)]);
    assert_eq!(bound.verdict, Verdict::Broken);
    assert_eq!(
        bound.breaches,
        [certain(
            forbidden(Member::File("a".to_owned()), "a"),
            Proof::Chain(files(&["a"]))
        )]
    );
}

/// Returns the graph of `a`, `b` and `c` that the tests of what a rule follows are given: `a` loads `b` at import and `b` loads `a` for types only, each by an import statement, and `b` loads `c` later, by a parent package.
fn followed_graph() -> crate::graph::Graph {
    crate::graph::Graph::new(
        files(&["a", "b", "c"]),
        vec![
            Edge::new("a", "b", Certain),
            Edge::known("b", "c", Certain, Loads::Later, "parent package"),
            Edge::known("b", "a", Certain, Loads::ForTypes, IMPORT_STATEMENT),
        ],
        Vec::new(),
    )
    .unwrap()
}

/// A rule follows the edges up to its point: a forbid's and an acyclic rule's routes follow them, and so does each reach of a bound for what it is not given itself.
///
/// Scenario: on the graph of `followed_graph`, a forbid from `a` to `c`, an acyclic rule of `a` and `b`, and the upper side of a bound with no subject on the reach of `a`, at most 1, are judged following the edges up to `at-import`, `loaded` or `mentioned`; and the bound up to `at-import` with its reach given `mentioned` of its own.
///
/// Expected behavior:
/// - the forbid is kept up to `at-import`, and broken up to `loaded` by the chain `a`, `b`, `c`;
/// - the acyclic rule is kept up to `loaded`, and broken up to `mentioned` by the pair `a` and `b`;
/// - the bound up to `at-import` counts `a` and `b`, 2 files;
/// - its reach given `mentioned` of its own counts `a`, `b` and `c`, 3 files, though the rule follows the edges up to `at-import`.
#[test]
fn a_rule_follows_the_edges_up_to_its_point() {
    let given = followed_graph();
    let following = |form: Form, point| Rule {
        followed: Followed::up_to(point),
        ..rule(form)
    };
    let forbid = Form::Forbid {
        subject: of_files(&["a"]),
        to: Selector::paths(&["c"]),
        forbids: Forbids::Reaching,
        avoiding: None,
        granted: Vec::new(),
    };
    let acyclic = Form::Acyclic {
        subject: of_files(&["a", "b"]),
        avoiding: None,
    };
    let bound = |count| Form::Bound {
        subject: None,
        count,
        side: Side::Upper,
        limit: 1,
    };
    let counted = |judgment: Judgment| match judgment.breaches.as_slice() {
        [breach] => match &breach.proof {
            Proof::Over { counted, .. } => counted.clone(),
            Proof::Chain(_) | Proof::Cycle { .. } | Proof::Under { .. } => Vec::new(),
        },
        _ => Vec::new(),
    };
    let judged = |form: &Form, point| judge(&following(form.clone(), point), &given).unwrap();

    let forbids = [Point::AtImport, Point::Loaded].map(|point| judged(&forbid, point));
    let cycles = [Point::Loaded, Point::Mentioned].map(|point| judged(&acyclic, point));
    let inherited = judged(
        &bound(Selector::reach(Selector::paths(&["a"]))),
        Point::AtImport,
    );
    let own = judged(
        &bound(Selector::reach_following(
            Selector::paths(&["a"]),
            Followed::up_to(Point::Mentioned),
        )),
        Point::AtImport,
    );

    assert_eq!(forbids[0].verdict, Verdict::Kept);
    assert_eq!(
        forbids[1].breaches,
        [certain(
            forbidden(Member::File("a".to_owned()), "c"),
            Proof::Chain(files(&["a", "b", "c"]))
        )]
    );
    assert_eq!(cycles[0].verdict, Verdict::Kept);
    assert_eq!(
        cycles[1]
            .breaches
            .iter()
            .map(|breach| breach.identity.clone())
            .collect::<Vec<_>>(),
        [Identity::Acyclic {
            rule: "rule".to_owned(),
            first: Member::File("a".to_owned()),
            second: Member::File("b".to_owned()),
        }]
    );
    assert_eq!(counted(inherited), files(&["a", "b"]));
    assert_eq!(counted(own), files(&["a", "b", "c"]));
}

/// A rule follows the edges of the mechanisms that it names alone, and a bound declared with them gives each of its rules those mechanisms.
///
/// Scenario: on the graph of `followed_graph`, a forbid from `a` to `c` is judged following the edges up to `loaded`, naming the import statement alone and then naming none; and a bound of both sides on the paths `a` is declared following the parent package alone up to `at-import`.
///
/// Expected behavior:
/// - naming the import statement alone, the forbid is kept, since `b` loads `c` by a parent package;
/// - naming none, it is broken;
/// - the bound declared is two rules, each following the parent package alone up to `at-import`.
#[test]
fn a_rule_follows_the_mechanisms_that_it_names_and_a_bound_declared_with_them_gives_them_to_each_side()
 {
    let given = followed_graph();
    let forbid = |followed| Rule {
        followed,
        ..rule(Form::Forbid {
            subject: of_files(&["a"]),
            to: Selector::paths(&["c"]),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        })
    };
    let parent_alone = Followed::naming(Point::AtImport, &["parent package"]);

    let named = judge(
        &forbid(Followed::naming(Point::Loaded, &[IMPORT_STATEMENT])),
        &given,
    )
    .unwrap();
    let none = judge(&forbid(Followed::up_to(Point::Loaded)), &given).unwrap();
    let declared = Rule::bound(
        "rule",
        None,
        &Selector::paths(&["a"]),
        Some(1),
        Some(2),
        &parent_alone,
    );

    assert_eq!(named.verdict, Verdict::Kept);
    assert_eq!(none.verdict, Verdict::Broken);
    assert!(
        declared.len() == 2 && declared.iter().all(|rule| rule.followed == parent_alone),
        "{declared:?}"
    );
}
