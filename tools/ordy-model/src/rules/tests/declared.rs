// SPDX-License-Identifier: MIT OR Apache-2.0
//! What of a rule's declaration matches nothing, each test against 1.23 to 1.29 and 7.5 of `docs/spec/rules.md`: a pattern, a rule, a rule judged whatever matches nothing, a rule that is an error, and a head against a base.

use crate::graph::{Certainty, EVERY, Graph, Kind};
use crate::laws::{Implementation, Model};
use crate::rules::{
    Declared, Forbids, Form, Grain, Identity, Member, Plain, Rule, Side, Subject, Universe,
    Unmatched, Verdict, declared, judge,
};
use crate::selector::{Node, Selector, Unbound};

use super::given::{files, graph, of_files};

/// Returns the graph of `a.py`, `b.py` and the test file `t.py`, with no
/// edge, the unit `u`, which holds `a.py`, and the unit `empty`, which holds
/// no file.
fn tree() -> Graph {
    graph(
        &["a.py", "b.py", "t.py"],
        &[],
        &[("u", &["a.py"]), ("empty", &[])],
    )
    .with_tests(files(&["t.py"]))
    .unwrap()
}

/// Returns the rule `rule` of `form`, following every edge, of `universe`.
fn rule(form: Form, universe: Universe) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form,
        followed: EVERY.clone(),
        universe,
    }
}

/// Returns a forbid on loads of the subject `subject`, at the grain of
/// files, to `to`.
fn forbid(subject: Selector, to: Selector) -> Form {
    Form::Forbid {
        subject: Subject {
            set: subject,
            grain: Grain::Files,
        },
        to,
        forbids: Forbids::Reaching,
        avoiding: None,
        granted: Vec::new(),
    }
}

/// Returns the lower side, of the limit one, of a bound on `count`, with
/// the subject `subject` where one is given.
fn at_least_one(subject: Option<Subject>, count: Selector) -> Form {
    Form::Bound {
        subject,
        count,
        side: Side::Lower,
        limit: 1,
    }
}

/// Returns the paths `paths` as what matches nothing.
fn gone(paths: &[&str]) -> Declared {
    paths
        .iter()
        .map(|&path| Unmatched::Path(path.to_owned()))
        .collect()
}

/// A path or a unit of any of a rule's sets that names no file of the graph matches nothing, whatever the rule's universe, and a kind never does.
///
/// Scenario: on a graph of `a.py`, `b.py` and the test file `t.py`, with the unit `u` holding `a.py` and the unit `empty` holding no file, a forbid that says nothing of tests has as its subject the paths `a.py`, `gone.py` and `t.py`, and as its second set the union of the units `u`, `empty` and `nowhere` and of `kind:test`. Then the members are four rules, each with the path `gone.py` in one of its sets alone: a forbid's subject, a forbid's second set, a bound's count, and the selector by which a forbid names its universe.
///
/// Expected behavior:
/// - of the first rule, what matches nothing is the path `gone.py` and the units `empty` and `nowhere`: not `t.py`, a file of the graph that the rule does not judge, not `kind:test`, which names no file that the rule judges, and not the rule, whose subject names `a.py`;
/// - of each of the four, it is the path `gone.py` alone.
#[test]
fn a_path_or_a_unit_that_names_no_file_of_the_graph_matches_nothing_whatever_the_universe() {
    let units = ["u", "empty", "nowhere"].map(Selector::unit);
    let [u, empty, nowhere] = units;
    let second = Selector::union(
        Selector::union(u, empty),
        Selector::union(nowhere, Selector::kind(Kind::Test)),
    );
    let first = rule(
        forbid(Selector::paths(&["a.py", "gone.py", "t.py"]), second),
        Universe::Sources,
    );
    let a = || Selector::paths(&["a.py"]);
    let with_gone = || Selector::paths(&["b.py", "gone.py"]);
    let members = [
        rule(
            forbid(Selector::paths(&["a.py", "gone.py"]), a()),
            Universe::Sources,
        ),
        rule(forbid(a(), with_gone()), Universe::Sources),
        rule(at_least_one(None, with_gone()), Universe::Sources),
        rule(
            forbid(a(), Selector::paths(&["b.py"])),
            Universe::Named(Plain::paths(&["a.py", "b.py", "gone.py"])),
        ),
    ];

    let of_first = declared(&first, &tree());
    let of_members = members.each_ref().map(|rule| declared(rule, &tree()));

    let mut expected = gone(&["gone.py"]);
    expected.extend(["empty", "nowhere"].map(|unit| Unmatched::Unit(unit.to_owned())));
    assert_eq!(of_first, Ok(expected));
    assert_eq!(of_members, [(); 4].map(|()| Ok(gone(&["gone.py"]))));
}

/// A rule matches nothing where it has a subject and no path, unit or kind of its subject's set names a file of its universe, and not where its subject is empty by its operators or holds no path, unit or kind, where its second set or its count can hold no file, or where it has no subject.
///
/// Scenario: on the same graph, the members are five rules that match nothing and six that do not. The five: a forbid of the subject `kind:test` that says nothing of tests; a forbid of the subject `t.py`, the path of a test file, that says nothing of tests; an acyclic rule of the subject the unit `empty`; a forbid of the subject `a.py` that names its universe as `t.py`; and a forbid of the subject `a.py` that names its universe as the unit `empty`, a universe of no file. The six others: the forbid of the subject `t.py` said to judge the tests too; a forbid whose subject is the intersection of `a.py` and `b.py`; a forbid whose subject is `importers(ext:httpx)`, which holds no path, unit or kind; a forbid of `a.py` to `kind:test`, which holds no file that it judges; a bound for each member of `a.py` whose count is `kind:test`; and a bound with no subject whose count is `a.py`, that names its universe as the unit `empty`.
///
/// Expected behavior:
/// - of each of the first five the rule matches nothing: alone for the first, the second and the fourth, whose paths each name a file of the graph, and with the unit `empty` for the third and the fifth;
/// - of the next five, nothing matches nothing;
/// - of the bound with no subject, the unit `empty` matches nothing, and the rule does not.
#[test]
fn a_rule_matches_nothing_where_nothing_of_its_subject_names_a_file_of_its_universe() {
    let a = || Selector::paths(&["a.py"]);
    let t = || Selector::paths(&["t.py"]);
    let b = || Selector::paths(&["b.py"]);
    let tests = || Selector::kind(Kind::Test);
    let empty = || Universe::Named(Plain::Unit("empty".to_owned()));
    let nothing = [
        rule(forbid(tests(), a()), Universe::Sources),
        rule(forbid(t(), a()), Universe::Sources),
        rule(
            Form::Acyclic {
                subject: Subject {
                    set: Selector::unit("empty"),
                    grain: Grain::Files,
                },
                avoiding: None,
            },
            Universe::Sources,
        ),
        rule(forbid(a(), b()), Universe::Named(Plain::paths(&["t.py"]))),
        rule(forbid(a(), b()), empty()),
    ];
    let something = [
        rule(forbid(t(), a()), Universe::WithTests),
        rule(
            forbid(Selector::intersection(a(), b()), b()),
            Universe::Sources,
        ),
        rule(
            forbid(Selector::importers(Selector::external("httpx")), b()),
            Universe::Sources,
        ),
        rule(forbid(a(), tests()), Universe::Sources),
        rule(
            at_least_one(Some(of_files(&["a.py"])), tests()),
            Universe::Sources,
        ),
        rule(at_least_one(None, a()), empty()),
    ];

    let of_nothing = nothing.each_ref().map(|rule| declared(rule, &tree()));
    let of_something = something.each_ref().map(|rule| declared(rule, &tree()));

    let alone = || Declared::from([Unmatched::Rule]);
    let unit = || Unmatched::Unit("empty".to_owned());
    let with_the_unit = || Declared::from([unit(), Unmatched::Rule]);
    assert_eq!(
        of_nothing,
        [alone(), alone(), with_the_unit(), alone(), with_the_unit()].map(Ok)
    );
    let none = Declared::new;
    assert_eq!(
        of_something,
        [
            none(),
            none(),
            none(),
            none(),
            none(),
            Declared::from([unit()])
        ]
        .map(Ok)
    );
}

/// What matches nothing is read on the head alone, whatever a base holds, and of a rule that is an error no finding is stated.
///
/// Scenario: a forbid of the subject `a.py` and `gone.py` to `b.py`, saying nothing of tests, is asked of the model as an implementation three times: on the graph of the tests above as the head, alone; on that head against a base that holds `b.py` alone; and on a head that holds `b.py` alone against that graph as its base. Then two rules that are errors are asked on the graph: an acyclic rule whose subject is `self`, and a bound with no subject whose count is `siblings(self)`; and a forbid of `a.py` to `self`, which is none.
///
/// Expected behavior:
/// - on the head alone, and against the base that lacks `a.py`, the path `gone.py` matches nothing, and nothing else: what the base lacks is not raised;
/// - on the head that holds `b.py` alone, the paths `a.py` and `gone.py` and the rule match nothing, though the base holds `a.py`;
/// - each of the two rules that are errors is refused, as it is judged on no graph, and the forbid to `self` has nothing that matches nothing.
#[test]
fn what_matches_nothing_is_the_head_s_alone_and_a_rule_that_is_an_error_has_no_finding() {
    let whole = tree();
    let lacking = graph(&["b.py"], &[], &[]);
    let judged = rule(
        forbid(
            Selector::paths(&["a.py", "gone.py"]),
            Selector::paths(&["b.py"]),
        ),
        Universe::Sources,
    );
    let errors = [
        rule(
            Form::Acyclic {
                subject: Subject {
                    set: Selector::Member,
                    grain: Grain::Files,
                },
                avoiding: None,
            },
            Universe::Sources,
        ),
        rule(at_least_one(None, Selector::Siblings), Universe::Sources),
    ];
    let to_itself = rule(
        forbid(Selector::paths(&["a.py"]), Selector::Member),
        Universe::Sources,
    );

    let alone = Model.declared(&judged, None, &whole);
    let against = Model.declared(&judged, Some(&lacking), &whole);
    let reversed = Model.declared(&judged, Some(&whole), &lacking);
    let refused = errors.each_ref().map(|rule| declared(rule, &whole));
    let bound = declared(&to_itself, &whole);

    assert_eq!([alone, against], [(); 2].map(|()| Ok(gone(&["gone.py"]))));
    let mut all = gone(&["a.py", "gone.py"]);
    all.insert(Unmatched::Rule);
    assert_eq!(reversed, Ok(all));
    assert_eq!(refused, [Err(Unbound), Err(Unbound)]);
    assert_eq!(bound, Ok(Declared::new()));
}

/// Every rule is judged whatever of its declaration matches nothing: a rule of which a pattern alone matches nothing by what its other patterns name, and a rule that matches nothing as kept, with no breach.
///
/// Scenario: on a graph of `a.py`, `b.py` and the test file `t.py`, where `a.py` loads `b.py` by a certain edge, two forbids that say nothing of tests are asked what matches nothing, and are judged: one of the subject `a.py` and `gone.py` to `b.py`, and one of the subject `kind:test` to `b.py`.
///
/// Expected behavior:
/// - of the first, the path `gone.py` matches nothing, and the rule is broken, by the one breach of `a.py` reaching `b.py`;
/// - of the second, the rule matches nothing, and it is kept, with no breach.
#[test]
fn a_rule_is_judged_whatever_of_its_declaration_matches_nothing() {
    let loaded = graph(
        &["a.py", "b.py", "t.py"],
        &[("a.py", "b.py", Certainty::Certain)],
        &[],
    )
    .with_tests(files(&["t.py"]))
    .unwrap();
    let b = || Selector::paths(&["b.py"]);
    let partly = rule(
        forbid(Selector::paths(&["a.py", "gone.py"]), b()),
        Universe::Sources,
    );
    let wholly = rule(forbid(Selector::kind(Kind::Test), b()), Universe::Sources);

    let found = [&partly, &wholly].map(|rule| declared(rule, &loaded));
    let [broken, kept] = [&partly, &wholly].map(|rule| judge(rule, &loaded).unwrap());

    assert_eq!(
        found,
        [
            Ok(gone(&["gone.py"])),
            Ok(Declared::from([Unmatched::Rule]))
        ]
    );
    let reaching = Identity::Forbid {
        rule: "rule".to_owned(),
        member: Member::File("a.py".to_owned()),
        reached: Node::File("b.py".to_owned()),
    };
    let identities: Vec<&Identity> = broken
        .breaches
        .iter()
        .map(|breach| &breach.identity)
        .collect();
    assert_eq!(
        (broken.verdict, identities),
        (Verdict::Broken, vec![&reaching])
    );
    assert_eq!((kept.verdict, kept.breaches.len()), (Verdict::Kept, 0));
}
