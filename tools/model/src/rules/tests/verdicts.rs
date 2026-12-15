// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two readings, the three verdicts and what the unit graph shows (sections 5 and 6 of `docs/spec/rules.md`).

use crate::graph::Certainty::{Certain, Possible};
use crate::graph::{Followed, Graph, Unit};
use crate::rules::{
    Breach, Forbids, Form, Grain, Identity, Judgment, Member, OnUnits, Proof, Rule, Side, Subject,
    Universe, Verdict, judge, on_units,
};
use crate::selector::{Node, Selector};

use super::given::{files, graph, of_files};

/// Returns the forbid `rule` of the members `from` and the second set `to`.
fn forbid(from: &[&str], to: &[&str]) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: of_files(from),
            to: Selector::paths(to),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    }
}

/// Returns a breach of the forbid `rule` by the file `member` of `reached`.
fn breach(
    member: &str,
    reached: &str,
    chain: &[&str],
    certainty: crate::graph::Certainty,
) -> Breach {
    let identity = Identity::Forbid {
        rule: "rule".to_owned(),
        member: Member::File(member.to_owned()),
        reached: Node::File(reached.to_owned()),
    };
    Breach {
        identity,
        proof: Proof::Chain(files(chain)),
        certainty,
    }
}

/// A rule is broken where its lenient reading finds a breach, possibly broken where its strict reading alone does, and kept where neither does.
///
/// Scenario: a certain edge `a` to `b` and a possible edge `b` to `c`; three forbids of the member `a`, or `c`, are judged: `a` to `b`, `a` to `c`, and `c` to `a`.
///
/// Expected behavior:
/// - `a` to `b` is broken by a certain breach, whose chain is `a`, `b`;
/// - `a` to `c` is possibly broken by a possible breach, whose chain, of the strict reading, is `a`, `b`, `c`;
/// - `c` to `a` is kept, with no breach.
#[test]
fn a_rule_is_broken_possibly_broken_or_kept_by_its_two_readings() {
    let graph = graph(
        &["a", "b", "c"],
        &[("a", "b", Certain), ("b", "c", Possible)],
        &[],
    );

    let judged = [
        forbid(&["a"], &["b"]),
        forbid(&["a"], &["c"]),
        forbid(&["c"], &["a"]),
    ]
    .map(|rule| judge(&rule, &graph).unwrap());

    assert_eq!(
        judged,
        [
            Judgment {
                verdict: Verdict::Broken,
                breaches: vec![breach("a", "b", &["a", "b"], Certain)]
            },
            Judgment {
                verdict: Verdict::PossiblyBroken,
                breaches: vec![breach("a", "c", &["a", "b", "c"], Possible)]
            },
            Judgment {
                verdict: Verdict::Kept,
                breaches: Vec::new()
            },
        ]
    );
}

/// The strict reading reads the certain graph where a reach stands in the second part of a difference, and the lenient reading the possible one.
///
/// Scenario: a possible edge `b` to `a` and a certain edge `a` to `c`; a forbid whose members are the files of `a` less the reach of `b`, and whose second set is `c`.
///
/// Expected behavior:
/// - the rule is possibly broken: on the strict reading the reach of `b` is read on the certain graph and leaves `a` a member, which reaches `c` by `a`, `c`; on the lenient reading it is read on the possible graph, and `a` is no member.
#[test]
fn the_strict_reading_reads_the_certain_graph_in_the_second_part_of_a_difference() {
    let graph = graph(
        &["a", "b", "c"],
        &[("b", "a", Possible), ("a", "c", Certain)],
        &[],
    );
    let members = Selector::difference(
        Selector::paths(&["a"]),
        Selector::reach(Selector::paths(&["b"])),
    );
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: members,
                grain: Grain::Files,
            },
            to: Selector::paths(&["c"]),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };

    let judged = judge(&rule, &graph);

    assert_eq!(
        judged,
        Ok(Judgment {
            verdict: Verdict::PossiblyBroken,
            breaches: vec![breach("a", "c", &["a", "c"], Possible)]
        })
    );
}

/// The unit graph shows kept a rule that it keeps, proves nothing by a breach, and leaves a rule that does not hold on smaller graphs to the graph.
///
/// Scenario: the unit `u` holds `a` and `b`, the unit `v` holds `c`, and a certain edge goes from `a` to `c`; three rules are asked of the unit graph and judged on the graph: a forbid of `b` to `c`, a forbid of `c` to `a`, and a lower side of 2 on the reach of each of `a`.
///
/// Expected behavior:
/// - the forbid of `b` to `c` is not shown kept, since `b` reaches `c` on the unit graph through `a`; it is kept on the graph;
/// - the forbid of `c` to `a` is shown kept, and is kept on the graph;
/// - the lower side holds on larger graphs, and is judged on the graph alone.
#[test]
fn the_unit_graph_shows_kept_what_it_keeps_and_nothing_else() {
    let graph = graph(
        &["a", "b", "c"],
        &[("a", "c", Certain)],
        &[("u", &["a", "b"]), ("v", &["c"])],
    );
    let lower = Rule {
        id: "rule".to_owned(),
        form: Form::Bound {
            subject: Some(of_files(&["a"])),
            count: Selector::reach(Selector::Member),
            side: Side::Lower,
            limit: 2,
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };
    let rules = [forbid(&["b"], &["c"]), forbid(&["c"], &["a"]), lower];

    let shown = rules.clone().map(|rule| on_units(&rule, &graph).unwrap());
    let verdicts = rules.map(|rule| judge(&rule, &graph).unwrap().verdict);

    assert_eq!(
        shown,
        [OnUnits::NotShown, OnUnits::Kept, OnUnits::FilesAlone]
    );
    assert_eq!(&verdicts[..2], [Verdict::Kept, Verdict::Kept]);
}

/// Every breach that the lenient reading of a rule finds, its strict reading finds too.
///
/// Scenario: over the seeds 0 to 399, a rule of `strategy::rule` on a graph of `strategy::graph` with certain and possible edges is read on each of its two readings.
///
/// Expected behavior:
/// - on every case the identities that the lenient reading finds are among those that the strict reading finds, and some case finds a breach on the lenient reading: the run holds, and exits `0`.
#[test]
fn every_breach_of_the_lenient_reading_is_one_of_the_strict_reading() {
    let property = |random: &mut crate::laws::Random| {
        let graph = crate::laws::graph(random, crate::laws::Mix::Mixed);
        let rule = crate::laws::rule(random, &graph);
        let strict = crate::rules::read(&rule, &graph, crate::rules::strict()).unwrap();
        let lenient = crate::rules::read(&rule, &graph, crate::rules::lenient()).unwrap();
        if lenient.keys().all(|identity| strict.contains_key(identity)) {
            Ok(if lenient.is_empty() {
                crate::laws::Case::VACUOUS
            } else {
                crate::laws::Case::TELLING
            })
        } else {
            Err(format!("rules 5.3: {rule:?} on {graph:?}"))
        }
    };

    let outcome = crate::laws::check(0..400, property);

    assert!(
        matches!(outcome, crate::laws::Outcome::Held { met, .. } if met > 0),
        "{outcome:?}"
    );
    assert_eq!(outcome.exit(), 0);
}

/// `self` in the second part of a difference names the member in hand as the other reading gives the subject.
///
/// Scenario: the unit `u` holds `a` and `b`, a possible edge goes from `a` to `b` and a certain one from `b` to `c`; a forbid at the grain of units whose subject is the reach of `a`, and whose second set is `a`, `b` and `c` less `self`.
///
/// Expected behavior:
/// - the rule is possibly broken by two possible breaches, `u` with `b`, by the chain `b`, and `u` with `c`, by `b`, `c`: on the strict reading `u` holds `a` and `b`, and `self`, at a negative place, names `a` alone, as the lenient reading gives the subject.
#[test]
fn self_in_the_second_part_of_a_difference_names_the_member_as_the_other_reading_gives_it() {
    let graph = graph(
        &["a", "b", "c"],
        &[("a", "b", Possible), ("b", "c", Certain)],
        &[("u", &["a", "b"])],
    );
    let subject = Subject {
        set: Selector::reach(Selector::paths(&["a"])),
        grain: Grain::Units,
    };
    let to = Selector::difference(Selector::paths(&["a", "b", "c"]), Selector::Member);
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject,
            to,
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };

    let judged = judge(&rule, &graph);

    let of_u = |reached: &str, chain: &[&str]| Breach {
        identity: Identity::Forbid {
            rule: "rule".to_owned(),
            member: Member::Unit("u".to_owned()),
            reached: Node::File(reached.to_owned()),
        },
        proof: Proof::Chain(files(chain)),
        certainty: Possible,
    };
    assert_eq!(
        judged,
        Ok(Judgment {
            verdict: Verdict::PossiblyBroken,
            breaches: vec![of_u("b", &["b"]), of_u("c", &["b", "c"])]
        })
    );
}

/// A lower side whose count reads the graph in the second part of a difference holds on smaller graphs, and the unit graph is asked of it.
///
/// Scenario: a lower side of 1, with no subject, on the paths `a` and `b` less the reach of `b`; the unit `u` holds `a` and `b`, and no edge is given.
///
/// Expected behavior:
/// - its sign is that it holds on smaller graphs, the reach standing at a positive place after the lower side's flip and the difference's;
/// - the unit graph does not show it kept: there `b` reaches `a`, and the count is empty;
/// - it is kept on the graph, where the count holds `a`.
#[test]
fn a_lower_side_whose_count_reads_the_graph_in_a_difference_is_asked_of_the_unit_graph() {
    let count = Selector::difference(
        Selector::paths(&["a", "b"]),
        Selector::reach(Selector::paths(&["b"])),
    );
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Bound {
            subject: None,
            count,
            side: Side::Lower,
            limit: 1,
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };
    let graph = graph(&["a", "b"], &[], &[("u", &["a", "b"])]);

    let (sign, shown, verdict) = (
        crate::rules::holds(&rule),
        on_units(&rule, &graph).unwrap(),
        judge(&rule, &graph).unwrap().verdict,
    );

    assert_eq!(sign, crate::rules::Holds::OnSmaller);
    assert_eq!(shown, OnUnits::NotShown);
    assert_eq!(verdict, Verdict::Kept);
}

/// The unit graph is followed at the rule's point, as the graph is: a rule up to `at-import` is shown kept on it where only an edge that loads later would reach.
///
/// Scenario: the unit `u` holds `a` and `b`, and `c` is in none; `b` loads `c` later, by an import statement. A forbid from `a` to `c`, at the grain of files, following the edges up to `at-import`, is judged, and the unit graph is asked of it; then the same forbid following every edge.
///
/// Expected behavior:
/// - up to `at-import` the unit graph shows it kept, and it is kept on the graph;
/// - following every edge the unit graph shows nothing, since `a` reaches `c` there through `b`'s unit.
#[test]
fn the_unit_graph_is_followed_at_the_rule_s_point() {
    let given = crate::graph::Graph::new(
        files(&["a", "b", "c"]),
        vec![crate::graph::Edge::known(
            "b",
            "c",
            Certain,
            crate::graph::Loads::Later,
            crate::graph::IMPORT_STATEMENT,
        )],
        vec![crate::graph::Unit::new("u", &["a", "b"])],
    )
    .unwrap();
    let at_import = Rule {
        followed: Followed::up_to(crate::graph::Point::AtImport),
        ..forbid(&["a"], &["c"])
    };
    let every = forbid(&["a"], &["c"]);

    let shown = on_units(&at_import, &given).unwrap();
    let verdict = judge(&at_import, &given).unwrap().verdict;
    let shown_every = on_units(&every, &given).unwrap();

    assert_eq!((shown, verdict), (OnUnits::Kept, Verdict::Kept));
    assert_eq!(shown_every, OnUnits::NotShown);
}

/// A rule's unit graph is made from the graph of its universe, and on it a forbid with `direct = true` judges what files name, a unit's joins naming nothing.
///
/// Scenario: the unit `u` holds `a` and the test file `t`, the unit `v` holds `b`, and `t` names `b` by an import statement. A forbid of `a` to `b` is asked of the unit graph saying nothing of tests and judging the tests too; then a forbid with `direct = true` of `a` to `t`, judging the tests too, and the same forbid on loads.
///
/// Expected behavior:
/// - saying nothing of tests, the unit graph of the source files keeps the forbid of `a` to `b`;
/// - judging the tests too, the unit graph, which joins `a` to `b` by `t`'s edge, does not show it kept;
/// - the forbid with `direct = true` of `a` to `t` is kept on the unit graph, since a unit's joins name nothing, and the same forbid on loads is not shown.
#[test]
fn a_rule_s_unit_graph_is_that_of_its_universe_and_a_unit_s_joins_name_nothing() {
    let given = Graph::new(
        files(&["a", "b", "t"]),
        vec![crate::graph::Edge::new("t", "b", Certain)],
        vec![Unit::new("u", &["a", "t"]), Unit::new("v", &["b"])],
    )
    .and_then(|graph| graph.with_tests(files(&["t"])))
    .unwrap();
    let forbid = |to: &[&str], forbids, universe| Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: of_files(&["a"]),
            to: Selector::paths(to),
            forbids,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe,
    };

    let sources = on_units(
        &forbid(&["b"], Forbids::Reaching, Universe::Sources),
        &given,
    );
    let every = on_units(
        &forbid(&["b"], Forbids::Reaching, Universe::WithTests),
        &given,
    );
    let named = on_units(
        &forbid(&["t"], Forbids::Naming, Universe::WithTests),
        &given,
    );
    let loaded = on_units(
        &forbid(&["t"], Forbids::Reaching, Universe::WithTests),
        &given,
    );

    assert_eq!(sources, Ok(OnUnits::Kept));
    assert_eq!(every, Ok(OnUnits::NotShown));
    assert_eq!((named, loaded), (Ok(OnUnits::Kept), Ok(OnUnits::NotShown)));
}

/// An import between two files of one unit makes every file of the unit name every file of it on the unit graph, so that the unit graph shows kept no forbid with `direct = true` that the graph breaks, nor one of a file of the unit that the import does not name.
///
/// Scenario: the unit `v` holds `a`, `b` and `c`, and `a` names `b` by an import statement. Forbids with `direct = true` of `a` to `b` and of `a` to `c` are judged on the graph and asked of the unit graph: read as the join alone, the import would name nothing there, and read as given, `a` would name `b` alone.
///
/// Expected behavior:
/// - the graph breaks the forbid of `a` to `b`, and the unit graph does not show it kept;
/// - the graph keeps the forbid of `a` to `c`, and the unit graph does not show it kept, since there `a` names `c`.
#[test]
fn an_import_inside_a_unit_makes_each_of_its_files_name_each_on_the_unit_graph() {
    let given = Graph::new(
        files(&["a", "b", "c"]),
        vec![crate::graph::Edge::new("a", "b", Certain)],
        vec![Unit::new("v", &["a", "b", "c"])],
    )
    .unwrap();
    let rule = |to: &[&str]| Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: of_files(&["a"]),
            to: Selector::paths(to),
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };
    let asked = |to: &[&str]| {
        (
            judge(&rule(to), &given).map(|judgment| judgment.verdict),
            on_units(&rule(to), &given),
        )
    };

    let to_b = asked(&["b"]);
    let to_c = asked(&["c"]);

    assert_eq!(to_b, (Ok(Verdict::Broken), Ok(OnUnits::NotShown)));
    assert_eq!(to_c, (Ok(Verdict::Kept), Ok(OnUnits::NotShown)));
}
