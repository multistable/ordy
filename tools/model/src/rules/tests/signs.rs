// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sign of a rule, from where it reads the graph (section 4 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Followed};
use crate::rules::{Forbids, Form, Grain, Holds, Rule, Side, Subject, Universe, holds};
use crate::selector::Selector;

use super::given::{of_files, of_units};

/// Returns the rule `rule` of `form`.
fn rule(form: Form) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form,
        followed: Followed::default(),
        universe: Universe::Sources,
    }
}

/// Returns a bound of each file of `a` on `count`, on `side`.
fn bound(count: Selector, side: Side) -> Rule {
    rule(Form::Bound {
        subject: Some(of_files(&["a"])),
        count,
        side,
        limit: 1,
    })
}

/// Each rule's sign is read from the signs of the places where it reads the graph.
///
/// Scenario: the members are nine rules, each beside the sign that the page gives it: a forbid and an acyclic rule of plain paths; a bound's upper side on the reach of `self`; its lower side on the same; a bound with no subject on plain paths; a forbid whose subject is paths less a reach; a lower side whose count is paths less a reach; a forbid whose subject is a reach at the grain of units and whose second set is paths less `siblings(self)`; and the same with `self` in place of `siblings(self)` and paths for its subject.
///
/// Expected behavior:
/// - the plain forbid and the plain acyclic rule hold on smaller graphs, since each reads the graph where its members reach (4.3);
/// - the upper side on a reach holds on smaller graphs, and the lower side on larger ones (4.2, 4.6);
/// - the bound that reads no graph holds on both;
/// - the forbid of paths less a reach reads the graph at both signs, and neither is known (4.4);
/// - the lower side of paths less a reach reads it at the positive place that the difference's second part takes, and holds on smaller graphs;
/// - the forbid whose second set takes `siblings(self)` from a subject that reaches, in the second part of a difference, reads the graph at both signs;
/// - the forbid whose second set is paths less `self`, of a subject of plain paths, holds on smaller graphs.
#[test]
fn each_rule_s_sign_is_read_from_where_it_reads_the_graph() {
    let paths = || Selector::paths(&["a", "b"]);
    let less_reach = || Selector::difference(paths(), Selector::reach(Selector::paths(&["b"])));
    let reaching = Subject {
        set: Selector::reach(paths()),
        grain: Grain::Units,
    };
    let members: [(Rule, Holds); 9] = [
        (
            rule(Form::Forbid {
                subject: of_files(&["a"]),
                to: paths(),
                forbids: Forbids::Reaching,
                avoiding: None,
                granted: Vec::new(),
            }),
            Holds::OnSmaller,
        ),
        (
            rule(Form::Acyclic {
                subject: of_units(&["a", "b"]),
                avoiding: None,
            }),
            Holds::OnSmaller,
        ),
        (
            bound(Selector::reach(Selector::Member), Side::Upper),
            Holds::OnSmaller,
        ),
        (
            bound(Selector::reach(Selector::Member), Side::Lower),
            Holds::OnLarger,
        ),
        (
            rule(Form::Bound {
                subject: None,
                count: paths(),
                side: Side::Lower,
                limit: 1,
            }),
            Holds::OnBoth,
        ),
        (
            rule(Form::Forbid {
                subject: Subject {
                    set: less_reach(),
                    grain: Grain::Files,
                },
                to: paths(),
                forbids: Forbids::Reaching,
                avoiding: None,
                granted: Vec::new(),
            }),
            Holds::Unknown,
        ),
        (bound(less_reach(), Side::Lower), Holds::OnSmaller),
        (
            rule(Form::Forbid {
                subject: reaching.clone(),
                to: Selector::difference(paths(), Selector::Siblings),
                forbids: Forbids::Reaching,
                avoiding: None,
                granted: Vec::new(),
            }),
            Holds::Unknown,
        ),
        (
            rule(Form::Forbid {
                subject: of_units(&["a"]),
                to: Selector::difference(paths(), Selector::Member),
                forbids: Forbids::Reaching,
                avoiding: None,
                granted: Vec::new(),
            }),
            Holds::OnSmaller,
        ),
    ];

    let signs: Vec<Holds> = members.iter().map(|(rule, _)| holds(rule)).collect();

    for ((rule, expected), sign) in members.iter().zip(&signs) {
        assert_eq!(sign, expected, "{rule:?}");
    }
}

/// The lower side of a bound whose subject reads the graph holds on neither kind of graph that is known: a larger graph can break it.
///
/// Scenario: a lower side of 2 on the reach of `self`, for each file of the reach of `a`; on the files `a`, `d` and `e` with certain edges `a` to `e` and `e` to `a`, and then with a certain edge `a` to `d` added.
///
/// Expected behavior:
/// - its sign is that neither is known (4.6);
/// - it is kept on the first graph, where `a` and `e` each reach 2 files;
/// - it is broken on the larger graph, where `d` joins the subject and reaches 1 file.
#[test]
fn a_lower_side_whose_subject_reads_the_graph_holds_on_no_graph_that_is_known() {
    let rule = rule(Form::Bound {
        subject: Some(Subject {
            set: Selector::reach(Selector::paths(&["a"])),
            grain: Grain::Files,
        }),
        count: Selector::reach(Selector::Member),
        side: Side::Lower,
        limit: 2,
    });
    let cycle = [
        ("a", "e", Certainty::Certain),
        ("e", "a", Certainty::Certain),
    ];
    let smaller = super::given::graph(&["a", "d", "e"], &cycle, &[]);
    let larger = super::given::graph(
        &["a", "d", "e"],
        &[cycle[0], cycle[1], ("a", "d", Certainty::Certain)],
        &[],
    );

    let sign = holds(&rule);
    let verdicts =
        [&smaller, &larger].map(|graph| crate::rules::judge(&rule, graph).unwrap().verdict);

    assert_eq!(sign, Holds::Unknown);
    assert_eq!(
        verdicts,
        [crate::rules::Verdict::Kept, crate::rules::Verdict::Broken]
    );
}

/// The lower side of a bound whose count reads the graph at both signs holds on no graph that is known, even with no subject: a larger graph can break it.
///
/// Scenario: a lower side of 1, with no subject, on the reach of `a` less the reach of `b`; on the files `a`, `b` and `c` with a certain edge `a` to `c`, and then with certain edges `b` to `a` and `b` to `c` added.
///
/// Expected behavior:
/// - its sign is that neither is known (4.6, its count reading the graph at both signs);
/// - it is kept on the first graph, where the count holds `a` and `c`;
/// - it is broken on the larger graph, where the reach of `b` holds them both and the count is empty.
#[test]
fn a_lower_side_whose_count_reads_the_graph_at_both_signs_holds_on_no_graph_that_is_known() {
    let count = Selector::difference(
        Selector::reach(Selector::paths(&["a"])),
        Selector::reach(Selector::paths(&["b"])),
    );
    let rule = rule(Form::Bound {
        subject: None,
        count,
        side: Side::Lower,
        limit: 1,
    });
    let smaller = super::given::graph(&["a", "b", "c"], &[("a", "c", Certainty::Certain)], &[]);
    let larger = super::given::graph(
        &["a", "b", "c"],
        &[
            ("a", "c", Certainty::Certain),
            ("b", "a", Certainty::Certain),
            ("b", "c", Certainty::Certain),
        ],
        &[],
    );

    let sign = holds(&rule);
    let verdicts =
        [&smaller, &larger].map(|graph| crate::rules::judge(&rule, graph).unwrap().verdict);

    assert_eq!(sign, Holds::Unknown);
    assert_eq!(
        verdicts,
        [crate::rules::Verdict::Kept, crate::rules::Verdict::Broken]
    );
}

/// Imports and importers read the graph at the sign of their place, a kind reads none, and a forbid with `direct = true` reads it where its members name.
///
/// Scenario: the members are five rules, each beside the sign that the page gives it: a bound's upper side on the importers of `self`; its lower side on the imports of `self`; a forbid of `a` and `b` less the imports of `b`; a bound with no subject on `kind:test`; and a forbid with `direct = true` of plain paths.
///
/// Expected behavior:
/// - the upper side on importers holds on smaller graphs, and the lower side on imports on larger ones (4.4);
/// - the forbid of paths less imports reads the graph at both signs, and neither is known;
/// - the bound on a kind reads no graph, and holds on both;
/// - the forbid with `direct = true` holds on smaller graphs, since it reads the graph where its members name (4.3).
#[test]
fn imports_and_importers_read_the_graph_at_the_sign_of_their_place_and_a_kind_reads_none() {
    let paths = || Selector::paths(&["a", "b"]);
    let members: [(Rule, Holds); 5] = [
        (
            bound(Selector::importers(Selector::Member), Side::Upper),
            Holds::OnSmaller,
        ),
        (
            bound(Selector::imports(Selector::Member), Side::Lower),
            Holds::OnLarger,
        ),
        (
            rule(Form::Forbid {
                subject: of_files(&["a"]),
                to: Selector::difference(paths(), Selector::imports(Selector::paths(&["b"]))),
                forbids: Forbids::Reaching,
                avoiding: None,
                granted: Vec::new(),
            }),
            Holds::Unknown,
        ),
        (
            rule(Form::Bound {
                subject: None,
                count: Selector::kind(crate::graph::Kind::Test),
                side: Side::Upper,
                limit: 0,
            }),
            Holds::OnBoth,
        ),
        (
            rule(Form::Forbid {
                subject: of_files(&["a"]),
                to: paths(),
                forbids: Forbids::Naming,
                avoiding: None,
                granted: Vec::new(),
            }),
            Holds::OnSmaller,
        ),
    ];

    let signs: Vec<Holds> = members.iter().map(|(rule, _)| holds(rule)).collect();

    let stated: Vec<Holds> = members.iter().map(|(_, sign)| *sign).collect();
    assert_eq!(signs, stated);
}
