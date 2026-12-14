// SPDX-License-Identifier: MIT OR Apache-2.0
//! A universe that a rule names, each test against a statement of sections 1 and 4 of `docs/spec/rules.md`: the set that names it, what each form judges in it, a universe of no file, and a wider universe where the page states nothing.

use crate::graph::Certainty::Certain;
use crate::graph::{Edge, Files, Graph, Kind};
use crate::rules::{
    Breach, Forbids, Form, Identity, Judgment, Member, Plain, Proof, Side, Subject, Universe,
    Verdict, judge,
};
use crate::selector::{Node, Selector};

use super::given::{files, naming, of_files, rule};

/// Returns the graph of `files`, the file `t` a test file where it is among
/// them, with the certain `edges`, each loading at import by an import
/// statement.
fn graph(files: &[&str], edges: &[(&str, &str)]) -> Graph {
    let tests = files
        .iter()
        .filter(|&&file| file == "t")
        .map(|&file| file.to_owned())
        .collect();
    Graph::new(
        files.iter().map(|&file| file.to_owned()).collect(),
        edges
            .iter()
            .map(|&(from, to)| Edge::new(from, to, Certain))
            .collect(),
        Vec::new(),
    )
    .and_then(|graph| graph.with_tests(tests))
    .unwrap()
}

/// Returns a certain breach of a forbid by the rule `rule`: the file
/// `member` and the file `reached`, proved by `chain`.
fn forbidden(member: &str, reached: &str, chain: &[&str]) -> Breach {
    Breach {
        identity: Identity::Forbid {
            rule: "rule".to_owned(),
            member: Member::File(member.to_owned()),
            reached: Node::File(reached.to_owned()),
        },
        proof: Proof::Chain(files(chain)),
        certainty: Certain,
    }
}

/// Returns each verdict of `judgments` with how many breaches it lists.
fn verdicts<const N: usize>(judgments: &[Judgment; N]) -> [(Verdict, usize); N] {
    judgments
        .each_ref()
        .map(|judgment| (judgment.verdict, judgment.breaches.len()))
}

/// The selector that names a universe follows no edge: it holds paths, units and kinds and their unions, intersections and differences alone, and names the files that each gives, of either kind.
///
/// Scenario: twelve selectors are read as one that names a universe: a list of paths, a unit, a kind, and a union, an intersection and a difference of such; then a reach, a dependents, an imports and an importers of a path, `self`, and a union that holds `siblings(self)`. On the files `a`, `b` and the test file `t`, the unit `u` holding `a` and `t`, the first six are asked their files.
///
/// Expected behavior:
/// - the first six are each read, and the last six are none: each follows an edge or names a member;
/// - the paths `a`, `t` and `z`, which the graph lacks, name `a` and `t`; the unit `u` names `a` and `t`; `kind:test` names `t`;
/// - the union of `a` and `kind:test` names `a` and `t`, the intersection of the unit `u` and `kind:source` names `a`, and the unit `u` less `kind:test` names `a`.
#[test]
fn the_selector_that_names_a_universe_follows_no_edge_and_names_files_of_either_kind() {
    let a = || Selector::paths(&["a"]);
    let plain = [
        Selector::paths(&["a", "t", "z"]),
        Selector::unit("u"),
        Selector::kind(Kind::Test),
        Selector::union(a(), Selector::kind(Kind::Test)),
        Selector::intersection(Selector::unit("u"), Selector::kind(Kind::Source)),
        Selector::difference(Selector::unit("u"), Selector::kind(Kind::Test)),
    ];
    let reading = [
        Selector::reach(a()),
        Selector::dependents(a()),
        Selector::imports(a()),
        Selector::importers(a()),
        Selector::Member,
        Selector::union(a(), Selector::Siblings),
    ];
    let given = Graph::new(
        files(&["a", "b", "t"]),
        Vec::new(),
        vec![crate::graph::Unit::new("u", &["a", "t"])],
    )
    .and_then(|graph| graph.with_tests(files(&["t"])))
    .unwrap();
    let set = |files: &[&str]| -> Files { files.iter().map(|&file| file.to_owned()).collect() };

    let read = plain.each_ref().map(Plain::of);
    let refused = reading.each_ref().map(Plain::of);
    let named = read
        .each_ref()
        .map(|read| read.as_ref().map(|plain| plain.files(&given)));

    assert!(read.iter().all(Option::is_some), "{read:?}");
    assert_eq!(refused, [None, None, None, None, None, None]);
    assert_eq!(
        named,
        [
            Some(set(&["a", "t"])),
            Some(set(&["a", "t"])),
            Some(set(&["t"])),
            Some(set(&["a", "t"])),
            Some(set(&["a"])),
            Some(set(&["a"])),
        ]
    );
}

/// A forbid that names its universe judges the files that the set names, of either kind: a member, the file reached and each file of the chain are of it, and a route through a file outside it is no route.
///
/// Scenario: on the files `a`, `b`, `x` and the test file `t`, `a` loads `x` and `t`, and `x` and `t` each load `b`. A forbid of `a` and `x` to `b` is judged naming as its universe `a`, `b` and `t`; naming `a` and `b` alone; saying nothing of tests; and judging the tests too.
///
/// Expected behavior:
/// - naming `a`, `b` and `t`, it is broken by `a` with `b` alone, by `a`, `t`, `b`: `x` is no member, and the route through `x` is no route;
/// - naming `a` and `b` alone, it is kept: each route from `a` to `b` passes a file outside the universe;
/// - saying nothing of tests, it is broken by `a` with `b`, by `a`, `x`, `b`, and by `x` with `b`;
/// - judging the tests too, it is broken by `a` with `b`, by `a`, `t`, `b`, and by `x` with `b`.
#[test]
fn a_forbid_that_names_its_universe_judges_the_files_that_the_set_names_of_either_kind() {
    let given = graph(
        &["a", "b", "t", "x"],
        &[("a", "x"), ("a", "t"), ("x", "b"), ("t", "b")],
    );
    let form = Form::Forbid {
        subject: of_files(&["a", "x"]),
        to: Selector::paths(&["b"]),
        forbids: Forbids::Reaching,
        avoiding: None,
        granted: Vec::new(),
    };

    let with_the_test = judge(&naming(form.clone(), &["a", "b", "t"]), &given).unwrap();
    let alone = judge(&naming(form.clone(), &["a", "b"]), &given).unwrap();
    let sources = judge(&rule(form.clone(), Universe::Sources), &given).unwrap();
    let every = judge(&rule(form, Universe::WithTests), &given).unwrap();

    assert_eq!(
        with_the_test.breaches,
        [forbidden("a", "b", &["a", "t", "b"])]
    );
    assert_eq!((alone.verdict, alone.breaches.len()), (Verdict::Kept, 0));
    assert_eq!(
        sources.breaches,
        [
            forbidden("a", "b", &["a", "x", "b"]),
            forbidden("x", "b", &["x", "b"])
        ]
    );
    assert_eq!(
        every.breaches,
        [
            forbidden("a", "b", &["a", "t", "b"]),
            forbidden("x", "b", &["x", "b"])
        ]
    );
}

/// Returns the graph of `a`, `b`, `x` and the test file `t` on which `a`
/// names `b`, `x` and `t`, `x` names `b` and `a`, and `b` names `x`, each
/// by an import statement.
fn tangled() -> Graph {
    graph(
        &["a", "b", "t", "x"],
        &[
            ("a", "b"),
            ("a", "x"),
            ("a", "t"),
            ("x", "b"),
            ("b", "x"),
            ("x", "a"),
        ],
    )
}

/// A forbid with `direct = true` and an acyclic rule judge in the universe that they name: a name to or from a file outside it is not judged, and a cycle through one is no cycle.
///
/// Scenario: on the graph of `tangled`, naming as their universe `a`, `b` and `t`, a forbid with `direct = true` of `a` and `x` to `b`, `x` and `t`, and an acyclic rule of `a`, `b` and `x`, are judged; then the acyclic rule naming every file.
///
/// Expected behavior:
/// - the forbid with `direct = true` is broken by `a` with `b`, by `a`, `b`, and by `a` with `t`, by `a`, `t`, and by no other: `x` is no member, and no member is judged to name it;
/// - the acyclic rule is kept in the universe, since each way back to `a` passes `x`, and naming every file it is broken by three pairs.
#[test]
fn a_forbid_with_direct_and_an_acyclic_rule_judge_in_the_universe_that_they_name() {
    let given = tangled();
    let universe = ["a", "b", "t"];
    let direct = Form::Forbid {
        subject: of_files(&["a", "x"]),
        to: Selector::paths(&["b", "x", "t"]),
        forbids: Forbids::Naming,
        avoiding: None,
        granted: Vec::new(),
    };
    let acyclic = Form::Acyclic {
        subject: of_files(&["a", "b", "x"]),
        avoiding: None,
    };

    let named = judge(&naming(direct, &universe), &given).unwrap();
    let cycles = judge(&naming(acyclic.clone(), &universe), &given).unwrap();
    let cycles_of_all = judge(&naming(acyclic, &["a", "b", "t", "x"]), &given).unwrap();

    assert_eq!(
        named.breaches,
        [
            forbidden("a", "b", &["a", "b"]),
            forbidden("a", "t", &["a", "t"])
        ]
    );
    assert_eq!(
        verdicts(&[cycles, cycles_of_all]),
        [(Verdict::Kept, 0), (Verdict::Broken, 3)]
    );
}

/// Each side of a bound judges in the universe that it names: a file outside it is no member, and is never counted.
///
/// Scenario: on the graph of `tangled`, naming as their universe `a`, `b` and `t`, three rules are judged: a bound with no subject on the four files, at most two; the same at least four; and a bound for each member of `a` and `x`, at most one file of `self` united with `b` and `x`.
///
/// Expected behavior:
/// - the bound with no subject counts `a`, `b` and `t` alone: its upper side is over by a count of three, and its lower side under by a count of three that lacks one;
/// - the bound for each member is broken by `a` alone, whose count is `a` and `b`.
#[test]
fn each_side_of_a_bound_judges_in_the_universe_that_it_names() {
    let given = tangled();
    let universe = ["a", "b", "t"];
    let all = Selector::paths(&["a", "b", "t", "x"]);
    let bound = |subject: Option<Subject>, count: &Selector, side, limit| {
        let form = Form::Bound {
            subject,
            count: count.clone(),
            side,
            limit,
        };
        judge(&naming(form, &universe), &given).unwrap()
    };
    let each = Selector::union(Selector::Member, Selector::paths(&["b", "x"]));

    let over = bound(None, &all, Side::Upper, 2);
    let under = bound(None, &all, Side::Lower, 4);
    let of_each = bound(Some(of_files(&["a", "x"])), &each, Side::Upper, 1);

    let proofs = |judgment: &Judgment| -> Vec<Proof> {
        judgment
            .breaches
            .iter()
            .map(|breach| breach.proof.clone())
            .collect()
    };
    assert_eq!(
        (proofs(&over), proofs(&under)),
        (
            vec![Proof::Over {
                count: 3,
                counted: files(&["a", "b", "t"])
            }],
            vec![Proof::Under { count: 3, lacks: 1 }]
        )
    );
    assert_eq!(
        of_each.breaches,
        [Breach {
            identity: Identity::Bound {
                rule: "rule".to_owned(),
                side: Side::Upper,
                member: Some(Member::File("a".to_owned())),
            },
            proof: Proof::Over {
                count: 2,
                counted: files(&["a", "b"])
            },
            certainty: Certain,
        }]
    );
}

/// A universe that names no file of the graph leaves the rule no file to judge: a rule that has a subject is kept, on nothing, and a bound with no subject counts once, a count of no file.
///
/// Scenario: on the files `a` and `b`, `a` loading `b` and `b` loading `a`, five rules name as their universe the path `z`, which the graph lacks: a forbid of `a` to `b`; an acyclic rule of `a` and `b`; a lower side of at least five, for each member of `a` and `b`, counting `a`; an upper side of at most none, with no subject, counting `a` and `b`; and a lower side of at least one, with no subject, counting them.
///
/// Expected behavior:
/// - the forbid, the acyclic rule and the bound for each member are each kept, and list no breach;
/// - the upper side with no subject is kept, its count holding no file;
/// - the lower side with no subject is broken by its one breach, a count of no file that lacks one.
#[test]
fn a_universe_that_names_no_file_leaves_a_rule_nothing_to_judge() {
    let given = graph(&["a", "b"], &[("a", "b"), ("b", "a")]);
    let both = Selector::paths(&["a", "b"]);
    let bound = |subject, count: &Selector, side, limit| Form::Bound {
        subject,
        count: count.clone(),
        side,
        limit,
    };
    let forms = [
        Form::Forbid {
            subject: of_files(&["a"]),
            to: Selector::paths(&["b"]),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        Form::Acyclic {
            subject: of_files(&["a", "b"]),
            avoiding: None,
        },
        bound(
            Some(of_files(&["a", "b"])),
            &Selector::paths(&["a"]),
            Side::Lower,
            5,
        ),
        bound(None, &both, Side::Upper, 0),
        bound(None, &both, Side::Lower, 1),
    ];

    let [forbid, acyclic, each, upper, lower] =
        forms.map(|form| judge(&naming(form, &["z"]), &given).unwrap());

    assert_eq!(
        verdicts(&[forbid, acyclic, each, upper]),
        [(Verdict::Kept, 0); 4]
    );
    assert_eq!(
        lower
            .breaches
            .iter()
            .map(|breach| &breach.proof)
            .collect::<Vec<_>>(),
        [&Proof::Under { count: 0, lacks: 1 }]
    );
}

/// Of a wider universe nothing is stated for a lower side that has a subject, for a forbid that reads the graph at a negative place, and for a lower side with no subject that reads it at a positive one: each turns twice as its universe widens, kept, broken and kept again, or broken, kept and broken again.
///
/// Scenario: on the files `a`, `b`, `c` and `x`, `b` loads `a`, three rules are each judged naming three universes, each holding the one before. A lower side of at least one, for each member of `a` and `c`, counting `x` united with what of `self` is `a`, names `a`; `a` and `c`; and `a`, `c` and `x`. A forbid of `a` less the reach of `b`, to `a`, names no file; `a`; and `a` and `b`. A lower side of at least one, with no subject, counting `a` less the reach of `b`, names the same three.
///
/// Expected behavior:
/// - the lower side for each member is kept, then broken by the new member `c`, then kept by the count's new file `x`;
/// - the forbid is kept on no file, broken by `a` with itself, and kept once the reach of `b` holds `a`;
/// - the lower side with no subject is broken on no file, kept counting `a`, and broken once the reach of `b` holds `a`.
#[test]
fn a_rule_of_which_the_page_states_nothing_turns_twice_as_its_universe_widens() {
    let given = graph(&["a", "b", "c", "x"], &[("b", "a")]);
    let less_the_reach_of_b = Selector::difference(
        Selector::paths(&["a"]),
        Selector::reach(Selector::paths(&["b"])),
    );
    let for_each = Form::Bound {
        subject: Some(of_files(&["a", "c"])),
        count: Selector::union(
            Selector::paths(&["x"]),
            Selector::intersection(Selector::Member, Selector::paths(&["a"])),
        ),
        side: Side::Lower,
        limit: 1,
    };
    let forbid = Form::Forbid {
        subject: Subject {
            set: less_the_reach_of_b.clone(),
            grain: crate::rules::Grain::Files,
        },
        to: Selector::paths(&["a"]),
        forbids: Forbids::Reaching,
        avoiding: None,
        granted: Vec::new(),
    };
    let once = Form::Bound {
        subject: None,
        count: less_the_reach_of_b,
        side: Side::Lower,
        limit: 1,
    };
    let growing = |form: &Form, universes: [&[&str]; 3]| {
        universes.map(|paths| judge(&naming(form.clone(), paths), &given).unwrap().verdict)
    };

    let for_each = growing(&for_each, [&["a"], &["a", "c"], &["a", "c", "x"]]);
    let forbid = growing(&forbid, [&[], &["a"], &["a", "b"]]);
    let once = growing(&once, [&[], &["a"], &["a", "b"]]);

    assert_eq!(for_each, [Verdict::Kept, Verdict::Broken, Verdict::Kept]);
    assert_eq!(forbid, [Verdict::Kept, Verdict::Broken, Verdict::Kept]);
    assert_eq!(once, [Verdict::Broken, Verdict::Kept, Verdict::Broken]);
}

/// A rule that names `kind:source` as its universe is judged as one that says nothing of tests, and one that names both kinds as one that judges the tests too.
///
/// Scenario: on the files `a`, `b` and the test file `t`, `a` loads `t` and `t` loads `b`, a forbid of `a` and `t` to `b` is judged naming `kind:source`, saying nothing of tests, naming the union of `kind:source` and `kind:test`, and judging the tests too.
///
/// Expected behavior:
/// - naming `kind:source` it is judged as saying nothing of tests: kept;
/// - naming the two kinds it is judged as judging the tests too: broken by `a` with `b`, by `a`, `t`, `b`, and by `t` with `b`.
#[test]
fn a_universe_named_by_kind_is_judged_as_the_universe_of_that_kind() {
    let given = graph(&["a", "b", "t"], &[("a", "t"), ("t", "b")]);
    let of = |universe| {
        let form = Form::Forbid {
            subject: of_files(&["a", "t"]),
            to: Selector::paths(&["b"]),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        };
        judge(&rule(form, universe), &given).unwrap()
    };
    let kind = |kind| Plain::Kind(kind);

    let named_sources = of(Universe::Named(kind(Kind::Source)));
    let sources = of(Universe::Sources);
    let named_both = of(Universe::Named(Plain::Union(
        Box::new(kind(Kind::Source)),
        Box::new(kind(Kind::Test)),
    )));
    let both = of(Universe::WithTests);

    assert_eq!(named_sources, sources);
    assert_eq!(
        (sources.verdict, sources.breaches.len()),
        (Verdict::Kept, 0)
    );
    assert_eq!(named_both, both);
    assert_eq!(
        both.breaches,
        [
            forbidden("a", "b", &["a", "t", "b"]),
            forbidden("t", "b", &["t", "b"])
        ]
    );
}

/// A rule is judged on a base that holds none of its universe's files: a forbid is kept there, on nothing, and its breach of the head is new, and a lower side with no subject is broken there, and its breach of the head is owed.
///
/// Scenario: a forbid of `a` to `b`, and a lower side of at least three with no subject counting `a` and `b`, each name as their universe the unit `u`. The base holds `a` and `b`, `a` loading `b`, and no unit; the head holds the same, with the unit `u` of the two files. The forbid is judged on the base, and each rule's head is compared with the base.
///
/// Expected behavior:
/// - on the base, where the universe names no file, the forbid is judged and kept, with no breach, though `a` loads `b` there;
/// - the forbid's one breach of the head, `a` with `b`, is new;
/// - the lower side's one breach of the head, a count of two that lacks one, is owed: the base, a count of no file, breaks it too.
#[test]
fn a_rule_is_judged_on_a_base_that_holds_none_of_its_universe_s_files() {
    let with = |units: Vec<crate::graph::Unit>| {
        Graph::new(
            files(&["a", "b"]),
            vec![Edge::new("a", "b", Certain)],
            units,
        )
        .unwrap()
    };
    let (base, head) = (
        with(Vec::new()),
        with(vec![crate::graph::Unit::new("u", &["a", "b"])]),
    );
    let in_u = |form| rule(form, Universe::Named(Plain::Unit("u".to_owned())));
    let forbid = in_u(Form::Forbid {
        subject: of_files(&["a"]),
        to: Selector::paths(&["b"]),
        forbids: Forbids::Reaching,
        avoiding: None,
        granted: Vec::new(),
    });
    let lower = in_u(Form::Bound {
        subject: None,
        count: Selector::paths(&["a", "b"]),
        side: Side::Lower,
        limit: 3,
    });

    let on_base = judge(&forbid, &base).unwrap();
    let compared = crate::rules::compare(&forbid, &base, &head).unwrap();
    let counted = crate::rules::compare(&lower, &base, &head).unwrap();

    assert_eq!(
        (on_base.verdict, on_base.breaches.len()),
        (Verdict::Kept, 0)
    );
    assert_eq!(
        compared,
        [(forbidden("a", "b", &["a", "b"]), crate::rules::State::New)]
    );
    let states: Vec<_> = counted
        .iter()
        .map(|(breach, state)| (&breach.proof, *state))
        .collect();
    assert_eq!(
        states,
        [(
            &Proof::Under { count: 2, lacks: 1 },
            crate::rules::State::Owed
        )]
    );
}
