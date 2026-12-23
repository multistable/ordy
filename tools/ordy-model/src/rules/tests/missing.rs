// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid with `direct = true` into missing names, an ignored missing import among them, and a rule that holds them anywhere else, against 1.37, 1.38, 6.7 and 7.8 of `docs/spec/rules.md`, 1.16, 1.18 and 1.19 of `docs/spec/selector.md` and 2.68 of `docs/spec/graph.md`.

use crate::graph::Certainty::{Certain, Possible};
use crate::graph::{Declared, Followed, Graph, Kind, Loads, Missing, Point};
use crate::rules::{
    Breach, Forbids, Form, Identity, Member, Misplaced, Moves, OnUnits, Plain, Proof, Rule, Side,
    State, Step, Subject, Universe, Verdict, compared, declared, judge, on_units,
};
use crate::selector::{Node, Selector};

use super::given::{files, of_files, of_units};

/// Returns the missing import of `name` from `file`, whose statements stand
/// where `loads` says, not caught, looked up in no module and installed by
/// no file on its way.
fn import(file: &str, name: &str, loads: Loads) -> Missing {
    Missing {
        file: file.to_owned(),
        name: name.to_owned(),
        loads,
        caught: false,
        in_a_module: false,
        installed: false,
        declared: Declared::Nothing,
        certainty: Certain,
    }
}

/// Returns the graph of the files `a`, `b` and `c`, each with a module name
/// and in the unit `u`: `a` writes `pkg.gone` at import, and `b` writes
/// `pkg.types` for types only, a missing import that only `mentioned`
/// reaches; `c` writes none.
fn written() -> Graph {
    Graph::new(
        files(&["a", "b", "c"]),
        Vec::new(),
        vec![crate::graph::Unit::new("u", &["a", "b", "c"])],
    )
    .and_then(|graph| {
        graph.with_missing(
            vec![
                import("a", "pkg.gone", Loads::AtImport),
                import("b", "pkg.types", Loads::ForTypes),
            ],
            files(&["a", "b", "c"]).into_iter().collect(),
        )
    })
    .unwrap()
}

/// Returns the forbid of the source files into `to`, saying `forbids` and
/// following every edge up to `up_to`.
fn forbid(to: Selector, forbids: Forbids, up_to: Point) -> Rule {
    Rule {
        id: "written".to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: Selector::kind(Kind::Source),
                grain: crate::rules::Grain::Files,
            },
            to,
            forbids,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::up_to(up_to),
        universe: Universe::Sources,
    }
}

/// Returns the breach of the forbid `written` by the file `member` of the
/// missing name `name`, proved by the file and the name.
fn of_name(member: &str, name: &str) -> Breach {
    Breach {
        identity: Identity::Forbid {
            rule: "written".to_owned(),
            member: Member::File(member.to_owned()),
            reached: Node::Missing(name.to_owned()),
        },
        proof: Proof::Chain(files(&[member, name])),
        certainty: Certain,
    }
}

/// A forbid with `direct = true` into `missing:` breaches where a member's file writes a missing name up to the rule's point, and a name written for types only is caught at `mentioned` alone.
///
/// Scenario: on the graph written by hand, the source files are forbidden, with `direct = true`, to write `missing:` up to `mentioned`, `loaded` and `at-import`, and `missing:pkg.types` up to `mentioned`.
///
/// Expected behavior:
/// - up to `mentioned`, it is broken by `a` with `pkg.gone` and by `b` with `pkg.types`, each proved by the file and the name, certain;
/// - up to `loaded` and `at-import`, by `a` with `pkg.gone` alone;
/// - `missing:pkg.types` is broken by `b` alone.
#[test]
fn a_direct_forbid_breaches_where_a_member_writes_a_missing_name_up_to_its_point() {
    let graph = written();
    let judged = |to: Option<&str>, up_to| {
        judge(
            &forbid(Selector::missing(to), Forbids::Naming, up_to),
            &graph,
        )
        .unwrap()
    };

    let mentioned = judged(None, Point::Mentioned);
    let loaded = judged(None, Point::Loaded);
    let at_import = judged(None, Point::AtImport);
    let typing = judged(Some("pkg.types"), Point::Mentioned);

    assert_eq!(
        (mentioned.verdict, mentioned.breaches),
        (
            Verdict::Broken,
            vec![of_name("a", "pkg.gone"), of_name("b", "pkg.types")]
        )
    );
    assert_eq!(
        [loaded.breaches, at_import.breaches],
        [
            vec![of_name("a", "pkg.gone")],
            vec![of_name("a", "pkg.gone")]
        ]
    );
    assert_eq!(typing.breaches, [of_name("b", "pkg.types")]);
}

/// An ignored missing import writes its missing name on the possible graph alone: a direct forbid into it is possibly broken, by a possible breach, and never broken by it.
///
/// Scenario: `a` writes `pkg.version` at import, ignored, and `b` writes `pkg.gone` at import, not ignored; the source files are forbidden, with `direct = true`, to write `missing:pkg.version`, then `missing:`.
///
/// Expected behavior:
/// - the first is possibly broken, by `a` with `pkg.version`, possible;
/// - the second is broken, by `a` with `pkg.version`, possible, and by `b` with `pkg.gone`, certain.
#[test]
fn an_ignored_missing_import_writes_its_missing_name_on_the_possible_graph_alone() {
    let ignored = Missing {
        certainty: Possible,
        ..import("a", "pkg.version", Loads::AtImport)
    };
    let graph = Graph::new(files(&["a", "b"]), Vec::new(), Vec::new())
        .and_then(|graph| {
            graph.with_missing(
                vec![ignored, import("b", "pkg.gone", Loads::AtImport)],
                files(&["a", "b"]).into_iter().collect(),
            )
        })
        .unwrap();
    let judged = |to: Option<&str>| {
        judge(
            &forbid(Selector::missing(to), Forbids::Naming, Point::Mentioned),
            &graph,
        )
        .unwrap()
    };

    let one = judged(Some("pkg.version"));
    let every = judged(None);

    let possible = Breach {
        certainty: Possible,
        ..of_name("a", "pkg.version")
    };
    assert_eq!(
        (one.verdict, one.breaches),
        (Verdict::PossiblyBroken, vec![possible.clone()])
    );
    assert_eq!(
        (every.verdict, every.breaches),
        (Verdict::Broken, vec![possible, of_name("b", "pkg.gone")])
    );
}

/// Missing names are refused in every place of a rule but the second set of a forbid with `direct = true`, outside a walk.
///
/// Scenario: `missing:` stands in the second set of a forbid with `direct = true`, alone and inside a reach; in the second set of a forbid that judges reaching; in a subject; in a set to avoid; in a bound's count; and in a universe.
///
/// Expected behavior:
/// - alone in a direct forbid it is read, and inside a reach it is refused there, as a walk;
/// - each other place refuses it as the place where it stands;
/// - a universe of `missing:` is no plain set.
#[test]
fn missing_names_are_refused_anywhere_but_a_direct_forbid_s_second_set() {
    let every = || Selector::missing(None);
    let into = |to, forbids| forbid(to, forbids, Point::Mentioned).misplaced();
    let mut avoiding = forbid(every(), Forbids::Naming, Point::Mentioned);
    if let Form::Forbid { avoiding: set, .. } = &mut avoiding.form {
        *set = Some(every());
    }
    let mut counted = forbid(every(), Forbids::Naming, Point::Mentioned);
    counted.form = Form::Bound {
        subject: None,
        count: every(),
        side: Side::Upper,
        limit: 0,
    };
    let mut subject = forbid(Selector::paths(&["a"]), Forbids::Naming, Point::Mentioned);
    if let Form::Forbid { subject, .. } = &mut subject.form {
        subject.set = every();
    }

    assert_eq!(into(every(), Forbids::Naming), None);
    assert_eq!(
        into(Selector::reach(every()), Forbids::Naming),
        Some(Misplaced::Walk)
    );
    assert_eq!(into(every(), Forbids::Reaching), Some(Misplaced::Reaching));
    assert_eq!(subject.misplaced(), Some(Misplaced::Subject));
    assert_eq!(avoiding.misplaced(), Some(Misplaced::Avoiding));
    assert_eq!(counted.misplaced(), Some(Misplaced::Count));
    assert_eq!(Plain::of(&every()), None);
}

/// Missing names are no pattern, and the unit graph is never asked of a rule that holds them.
///
/// Scenario: the forbid into `missing:` is declared on a graph whose files write no missing name; then it is asked of the unit graph, at the grain of files and of units.
///
/// Expected behavior:
/// - its declaration has no finding;
/// - at either grain, it is judged on the graph alone.
#[test]
fn missing_names_are_no_pattern_and_are_judged_on_the_graph_alone() {
    let rule = forbid(Selector::missing(None), Forbids::Naming, Point::Mentioned);
    let mut of_unit = rule.clone();
    if let Form::Forbid { subject, .. } = &mut of_unit.form {
        *subject = of_units(&["a"]);
    }
    let mut of_file = rule.clone();
    if let Form::Forbid { subject, .. } = &mut of_file.form {
        *subject = of_files(&["a"]);
    }
    let none = Graph::new(files(&["a", "b"]), Vec::new(), Vec::new()).unwrap();

    assert!(declared(&rule, &none).unwrap().is_empty());
    assert_eq!(
        [
            on_units(&of_file, &written()).unwrap(),
            on_units(&of_unit, &written()).unwrap()
        ],
        [OnUnits::FilesAlone, OnUnits::FilesAlone]
    );
}

/// Returns the graph of the files `pkg/__init__.py` and `pkg/app.py`, each
/// with a module name, where `pkg/app.py` writes `pkg.version` at import,
/// as sure as `certainty` says.
fn version(certainty: crate::graph::Certainty) -> Graph {
    let paths = ["pkg/__init__.py", "pkg/app.py"];
    let writes = Missing {
        certainty,
        ..import("pkg/app.py", "pkg.version", Loads::AtImport)
    };
    Graph::new(files(&paths), Vec::new(), Vec::new())
        .and_then(|graph| graph.with_missing(vec![writes], files(&paths).into_iter().collect()))
        .unwrap()
}

/// A base that writes a missing name only at an ignored path holds no hop of a certain breach of it: the head that drops the rule has a new breach caused by its hop, and one that keeps it owes its possible breach.
///
/// Scenario: on a base, `pkg/app.py` writes `pkg.version` at an ignored path, a possible hop; on one head it writes it at none, certain, and on another still at an ignored path; the forbid of the source files into `missing:` compares each head with the base.
///
/// Expected behavior:
/// - against the first head, the breach is certain and new, and its cause is its one hop, from `pkg/app.py` to `pkg.version`;
/// - against the second, the breach is possible and owed, with no cause.
#[test]
fn a_base_that_writes_a_missing_name_at_an_ignored_path_holds_no_hop_of_a_certain_breach() {
    let base = version(Possible);
    let rule = forbid(Selector::missing(None), Forbids::Naming, Point::Mentioned);
    let told = |head: &Graph| {
        let compared = compared(&rule, &base, head, &Moves::default()).unwrap();
        compared
            .head
            .into_iter()
            .map(|stated| (stated.breach.certainty, stated.state, stated.cause))
            .collect::<Vec<_>>()
    };

    let dropped = told(&version(Certain));
    let kept = told(&version(Possible));

    let hop = Step {
        from: "pkg/app.py".to_owned(),
        to: Node::Missing("pkg.version".to_owned()),
    };
    assert_eq!(dropped, [(Certain, State::New, vec![hop])]);
    assert_eq!(kept, [(Possible, State::Owed, Vec::new())]);
}
