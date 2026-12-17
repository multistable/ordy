// SPDX-License-Identifier: MIT OR Apache-2.0
//! The law of a wider universe holds each row of the page's table at each form and each sign that the row names, and claims nothing at any other, on rules of which a claim would be false.

use crate::graph::{Certainty, Edge, Graph};
use crate::laws::judged::held_with_both;
use crate::laws::{Case, Model};
use crate::rules::{
    Forbids, Form, Grain, Holds, Plain, Rule, Side, Subject, Universe, Verdict, holds, judge,
};
use crate::selector::Selector;

/// Returns the set of the paths `paths`.
fn paths(paths: &[&str]) -> Selector {
    Selector::paths(paths)
}

/// Returns the reach of the path `path`.
fn reach(path: &str) -> Selector {
    Selector::reach(paths(&[path]))
}

/// Returns the subject of `set`, at the grain of files.
fn of(set: Selector) -> Subject {
    Subject {
        set,
        grain: Grain::Files,
    }
}

/// Returns a forbid of `subject` to `to`, on loads or with `direct = true`.
fn forbid(subject: Selector, to: &str, forbids: Forbids) -> Form {
    Form::Forbid {
        subject: of(subject),
        to: paths(&[to]),
        forbids,
        avoiding: None,
        granted: Vec::new(),
    }
}

/// Returns a side of a bound on `count`, with the subject `subject` or none.
fn bound(subject: Option<Selector>, count: Selector, side: Side, limit: usize) -> Form {
    Form::Bound {
        subject: subject.map(of),
        count,
        side,
        limit,
    }
}

/// What the law's check gives of a rule: the rule's sign, the case, and the
/// rule's verdict with the narrower and with the wider universe.
type Checked = (Holds, Result<Case, String>, [Verdict; 2]);

/// Returns what the law's check gives, on the model, of the rule of `form`
/// on the graph of `a`, `b` and `c` with the certain `edges`, judged with
/// the universe that names `narrower` and then with the one that names
/// `wider`.
fn checked(form: Form, edges: &[(&str, &str)], narrower: &[&str], wider: &[&str]) -> Checked {
    let graph = Graph::new(
        ["a", "b", "c"].map(str::to_owned).to_vec(),
        edges
            .iter()
            .map(|&(from, to)| Edge::new(from, to, Certainty::Certain))
            .collect(),
        Vec::new(),
    )
    .unwrap();
    let rule = Rule {
        id: "rule".to_owned(),
        form,
        followed: crate::graph::EVERY.clone(),
        universe: Universe::Sources,
    };
    let naming = |paths: &[&str]| Universe::Named(Plain::paths(paths));
    let verdicts = [narrower, wider].map(|paths| {
        let rule = Rule {
            universe: naming(paths),
            ..rule.clone()
        };
        judge(&rule, &graph).unwrap().verdict
    });
    let case = held_with_both(&Model, &graph, &rule, (naming(narrower), naming(wider)));
    (holds(&rule), case, verdicts)
}

/// The law of a wider universe holds a rule of each form at each sign that its row of the page's table names: it meets its premise there, and could fail.
///
/// Scenario: on the files `a`, `b` and `c`, the law's check is run on the model with the universes that name `a` and then `a` and `b`, for seven rules: a forbid of `a` to `b`, on loads and with `direct = true`, `a` loading `b`; an acyclic rule of `a` and `b`, each loading the other; an upper side of at most none on the reach of `a`, and one on the paths `a` and `b`; and a lower side of at least two with no subject on the reach of `a`, and one on the paths `a` and `b`.
///
/// Expected behavior:
/// - the two forbids, the acyclic rule and the upper side on a reach each hold on smaller graphs, and the upper side on paths on both: each is a case that met the law's premise and could fail, and each is broken with the wider universe;
/// - the lower side on a reach holds on larger graphs, and the one on paths on both: each is a case that met the law's premise and could fail, broken with the narrower universe and kept with the wider.
#[test]
fn the_law_of_a_wider_universe_holds_each_form_at_each_sign_that_its_row_names() {
    let (ab, both_ways) = ([("a", "b")], [("a", "b"), ("b", "a")]);
    let stricter = [
        (
            forbid(paths(&["a"]), "b", Forbids::Reaching),
            &ab[..],
            Holds::OnSmaller,
        ),
        (
            forbid(paths(&["a"]), "b", Forbids::Naming),
            &ab[..],
            Holds::OnSmaller,
        ),
        (
            Form::Acyclic {
                subject: of(paths(&["a", "b"])),
                avoiding: None,
            },
            &both_ways[..],
            Holds::OnSmaller,
        ),
        (
            bound(None, reach("a"), Side::Upper, 0),
            &ab[..],
            Holds::OnSmaller,
        ),
        (
            bound(None, paths(&["a", "b"]), Side::Upper, 0),
            &ab[..],
            Holds::OnBoth,
        ),
    ];
    let looser = [
        (bound(None, reach("a"), Side::Lower, 2), Holds::OnLarger),
        (
            bound(None, paths(&["a", "b"]), Side::Lower, 2),
            Holds::OnBoth,
        ),
    ];

    let of_stricter = stricter
        .clone()
        .map(|(form, edges, _)| checked(form, edges, &["a"], &["a", "b"]));
    let of_looser = looser
        .clone()
        .map(|(form, _)| checked(form, &ab, &["a"], &["a", "b"]));

    for ((_, _, sign), (held, case, verdicts)) in stricter.iter().zip(&of_stricter) {
        assert_eq!((held, case), (sign, &Ok(Case::TELLING)), "{of_stricter:?}");
        assert_eq!(verdicts[1], Verdict::Broken, "{of_stricter:?}");
    }
    for ((_, sign), (held, case, verdicts)) in looser.iter().zip(&of_looser) {
        assert_eq!((held, case), (sign, &Ok(Case::TELLING)), "{of_looser:?}");
        assert_eq!(*verdicts, [Verdict::Broken, Verdict::Kept], "{of_looser:?}");
    }
}

/// Returns the difference of `set` and the reach of the path `reached`.
fn less(set: Selector, reached: &str) -> Selector {
    Selector::difference(set, reach(reached))
}

/// The law of a wider universe claims nothing of a forbid, an acyclic rule or an upper side at a sign that their row does not name, and of three of the four rules shown the claim that it is stricter is false.
///
/// Scenario: on the files `a`, `b` and `c`, the law's check is run on the model for four rules, each with a narrower and a wider universe: a forbid of `a` less the reach of `b`, to `a`, and an acyclic rule of `a` and `b` less the reach of `c`, of neither of which the sign is known; an upper side of at most none on `a`, `b` and `c` less the reach of `a`, which holds on larger graphs alone; and an upper side on the reach of `a` less the reach of `b`, of unknown sign.
///
/// Expected behavior:
/// - the four have the signs said: unknown, unknown, on larger graphs, unknown;
/// - each is a case that met no premise of the law;
/// - the forbid, the acyclic rule and the upper side that holds on larger graphs are each broken with the narrower universe and kept with the wider, so that none is stricter.
#[test]
fn the_law_claims_nothing_of_the_first_row_s_forms_at_a_sign_that_the_row_does_not_name() {
    let (ab, ba) = ([("a", "b")], [("b", "a")]);
    let cycle = [("a", "b"), ("b", "a"), ("c", "a")];
    let acyclic = Form::Acyclic {
        subject: of(less(paths(&["a", "b"]), "c")),
        avoiding: None,
    };
    let on_larger = bound(None, less(paths(&["a", "b", "c"]), "a"), Side::Upper, 0);

    let rows = [
        checked(
            forbid(less(paths(&["a"]), "b"), "a", Forbids::Reaching),
            &ba,
            &["a"],
            &["a", "b"],
        ),
        checked(acyclic, &cycle, &["a", "b"], &["a", "b", "c"]),
        checked(on_larger, &ab, &["b"], &["a", "b"]),
        checked(
            bound(None, less(reach("a"), "b"), Side::Upper, 0),
            &ba,
            &["a"],
            &["a", "b"],
        ),
    ];

    assert_eq!(
        rows.each_ref().map(|(sign, _, _)| *sign),
        [
            Holds::Unknown,
            Holds::Unknown,
            Holds::OnLarger,
            Holds::Unknown
        ]
    );
    assert_eq!(
        rows.each_ref().map(|(_, case, _)| case.clone()),
        [const { Ok(Case::VACUOUS) }; 4]
    );
    let [forbidden, cyclic, upper, _] = rows.map(|(_, _, verdicts)| verdicts);
    assert_eq!(
        [forbidden, cyclic, upper],
        [[Verdict::Broken, Verdict::Kept]; 3]
    );
}

/// The law of a wider universe claims nothing of a lower side with no subject at a sign that its row does not name, nor of a lower side that has a subject at any sign, and of three of the four rules shown the claim that it is looser is false.
///
/// Scenario: on the files `a`, `b` and `c`, `b` loading `a`, the law's check is run on the model with the universes that name `a` and then `a` and `b`, for four rules: a lower side of at least one with no subject on `a` less the reach of `b`, which holds on smaller graphs alone, and one on the reach of `a` less the reach of `b`, of unknown sign; and two lower sides for each member of `a` and `b`, one on what of `self` is `a`, which holds on both, and one on the reach of `self`, which holds on larger graphs.
///
/// Expected behavior:
/// - the four have the signs said: on smaller graphs, unknown, on both, on larger graphs;
/// - each is a case that met no premise of the law;
/// - the two lower sides with no subject, and the lower side for each member on what of `self` is `a`, are each kept with the narrower universe and broken with the wider, so that none is looser.
#[test]
fn the_law_claims_nothing_of_a_lower_side_at_a_sign_that_its_row_does_not_name_or_with_a_subject() {
    let ba = [("b", "a")];
    let members = || Some(paths(&["a", "b"]));
    let own = Selector::intersection(Selector::Member, paths(&["a"]));
    let lower = |subject, count| {
        checked(
            bound(subject, count, Side::Lower, 1),
            &ba,
            &["a"],
            &["a", "b"],
        )
    };

    let rows = [
        lower(None, less(paths(&["a"]), "b")),
        lower(None, less(reach("a"), "b")),
        lower(members(), own),
        lower(members(), Selector::reach(Selector::Member)),
    ];

    assert_eq!(
        rows.each_ref().map(|(sign, _, _)| *sign),
        [
            Holds::OnSmaller,
            Holds::Unknown,
            Holds::OnBoth,
            Holds::OnLarger
        ]
    );
    assert_eq!(
        rows.each_ref().map(|(_, case, _)| case.clone()),
        [const { Ok(Case::VACUOUS) }; 4]
    );
    let [smaller, unknown, own_file, _] = rows.map(|(_, _, verdicts)| verdicts);
    assert_eq!(
        [smaller, unknown, own_file],
        [[Verdict::Kept, Verdict::Broken]; 3]
    );
}
