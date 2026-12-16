// SPDX-License-Identifier: MIT OR Apache-2.0
//! Debt is an accept's: a standing accept of the base's breach takes on no breach that the change grows, which is new and refuses; a new accept that names it takes it on, and is not told; a breach possible on the base and certain on the head is new alone; and where two accepts take a breach on, the first is the one named (16.6 of `docs/spec/rules.md`, 4 of `docs/spec/record.md`).

use declarations::{Entry, Table, Value};

use super::super::declared::{declaring, rule, text};
use super::accepting::{ON_BASE, ON_HEAD, RULE, accepted, certain, judgement, pkg, print};
use super::asides::{accept, checked, checked_apart};
use super::local::told;
use crate::check::{Judged, Unset, Wrong};

/// The forbid of these tests, at line 1: of what `pkg/app/a.py` reaches of
/// `to`.
fn reaches(to: &str) -> (&'static str, Table) {
    rule(
        "forbid",
        1,
        vec![
            text("id", 2, RULE),
            text("from", 2, "pkg/app/a.py"),
            text("to", 2, to),
        ],
    )
}

/// The acyclic rule of these tests, at line 1, over `p/*.py`, avoiding
/// `avoiding` where it gives a set.
fn cycled(avoiding: Option<&str>) -> (&'static str, Table) {
    let mut entries = vec![text("id", 2, "p-acyclic"), text("members", 2, "p/*.py")];
    entries.extend(avoiding.map(|avoiding| text("avoiding", 2, avoiding)));
    rule("acyclic", 1, entries)
}

/// The entry that declines the default rule of cycles at import, which
/// these cycles break too.
fn declined() -> Entry {
    Entry {
        key: "decline".to_owned(),
        line: 40,
        value: Value::List(vec![(
            40,
            Value::Text("ordy/no-cycle-at-import".to_owned()),
        )]),
    }
}

/// Returns `p`'s files: `a.py` imports `b.py`, and `b.py` and `c.py` hold
/// `b` and `c`.
fn p(b: &'static str, c: &'static str) -> Vec<(&'static str, &'static str)> {
    vec![
        ("p/__init__.py", ""),
        ("p/a.py", "import p.b\n"),
        ("p/b.py", b),
        ("p/c.py", c),
    ]
}

/// Returns `pkg`'s files, `a.py` writing `from pkg.db import c`, which
/// `db/__init__.py` holding `db` may answer.
fn surer(db: &'static str) -> Vec<(&'static str, &'static str)> {
    let mut files = pkg("b = 1\n", db);
    if let Some(a) = files.iter_mut().find(|(path, _)| *path == "pkg/app/a.py") {
        a.1 = "from pkg.db import c\n";
    }
    files
}

/// A change of these tests: the id of its rule, its root with a standing
/// accept and with a second accept beside it, and its files on the base
/// and on the head.
type Change = (
    &'static str,
    (Table, Table),
    [Vec<(&'static str, &'static str)>; 2],
);

/// The three changes of these tests, each with the root that declares its
/// rule and a standing accept of the base's breach, and the root with a
/// second accept, which names the breach that the change adds, on the head
/// alone: `a.py`'s route into `db/d.py`; the cycle of `a.py` and `b.py`
/// grown through `c.py`, with no set to avoid and avoiding `p/__init__.py`;
/// and `a.py`'s name of `db/c.py`, possible on the base and certain on the
/// head.
fn changes() -> Vec<Change> {
    let to = "pkg/db/c.py union pkg/db/d.py";
    let routed = |second: bool| {
        let mut declared = vec![
            reaches(to),
            ("accept", accept(6, RULE, ("pkg/app/a.py", "pkg/db/c.py"))),
        ];
        if second {
            declared.push(("accept", accept(12, RULE, ("pkg/app/a.py", "pkg/db/d.py"))));
        }
        declaring(declared)
    };
    let grown = |avoiding: Option<&str>, second: bool| {
        let mut declared = vec![
            cycled(avoiding),
            ("accept", accept(5, "p-acyclic", ("p/a.py", "p/b.py"))),
        ];
        if second {
            let ends = ("p/c.py", "p/a.py union p/b.py");
            declared.push(("accept", accept(11, "p-acyclic", ends)));
        }
        let mut root = declaring(declared);
        root.entries.push(declined());
        root
    };
    let named = |second: bool| {
        let mut declared = vec![
            reaches("pkg/db/c.py"),
            ("accept", accept(6, RULE, ("pkg/app/a.py", "pkg/db/c.py"))),
        ];
        if second {
            declared.push(("accept", accept(12, RULE, ("pkg/app/a.py", "pkg/db"))));
        }
        declaring(declared)
    };
    let cycle = [
        p("import p.a\n", "c = 1\n"),
        p("import p.a\nimport p.c\n", "import p.a\n"),
    ];
    vec![
        (
            RULE,
            (routed(false), routed(true)),
            [pkg(ON_BASE, ""), pkg(ON_HEAD, "")],
        ),
        (
            "p-acyclic",
            (grown(None, false), grown(None, true)),
            cycle.clone(),
        ),
        (
            "p-acyclic",
            (
                grown(Some("p/__init__.py"), false),
                grown(Some("p/__init__.py"), true),
            ),
            cycle,
        ),
        (
            RULE,
            (named(false), named(true)),
            [surer("c = 1\n"), surer("")],
        ),
    ]
}

/// A standing accept of the base's breach takes on no breach that the change grows: the growth is new, names no accept, and refuses, and the base's breach stays accepted.
///
/// Scenario: each change of `changes`, its base and head declaring the rule and the standing accept alone.
///
/// Expected behavior:
/// - `a.py` to `db/d.py` new and `a.py` to `db/c.py` owed with the accept at line 6;
/// - either cycle: `a.py` with `c.py` and `b.py` with `c.py` new, `a.py` with `b.py` owed with the accept at line 5;
/// - `a.py` to `db/c.py`, now certain, new with no accept, and nothing owed;
/// - each check refuses.
#[test]
fn a_standing_accept_takes_on_no_growth_which_is_new_and_refuses() {
    let checks: Vec<(&str, Judged)> = changes()
        .into_iter()
        .map(|(id, (root, _), [base, head])| (id, checked((&base, &head), root, &[])))
        .collect();

    let (a, c, d) = ("pkg/app/a.py", "pkg/db/c.py", "pkg/db/d.py");
    let said: Vec<_> = checks
        .iter()
        .map(|(id, judged)| (accepted(&judged.new, id), accepted(&judged.owed, id)))
        .collect();
    let grown = (
        vec![
            (print("p/a.py", "p/c.py"), None),
            (print("p/b.py", "p/c.py"), None),
        ],
        vec![(print("p/a.py", "p/b.py"), Some(5))],
    );
    assert_eq!(
        said,
        [
            (vec![(print(a, d), None)], vec![(print(a, c), Some(6))]),
            grown.clone(),
            grown,
            (vec![(print(a, c), None)], vec![]),
        ]
    );
    assert!(checks.iter().all(|(_, judged)| judged.refuses));
}

/// A new accept that names the breach that the change grows takes it on: it is accepted, and the new accept is told nothing.
///
/// Scenario: each change of `changes`, its head declaring the second accept beside the standing one.
///
/// Expected behavior:
/// - no breach new; `a.py` to `db/d.py` accepted with the accept at line 12; the cycles' new pairs with the one at line 11; `a.py` to `db/c.py` with the one at line 12;
/// - no finding of the declarations but, where the breach made certain is the base's one breach, the standing accept at line 6, which takes on nothing; and only that check refuses.
#[test]
fn a_new_accept_takes_on_the_growth_that_it_names() {
    let checks: Vec<(&str, Judged)> = changes()
        .into_iter()
        .map(|(id, (standing, both), [base, head])| {
            (
                id,
                checked_apart((&base, &head), (Some(standing), both), (&[], &[])),
            )
        })
        .collect();

    let (a, c, d) = ("pkg/app/a.py", "pkg/db/c.py", "pkg/db/d.py");
    let new: Vec<usize> = checks
        .iter()
        .map(|(id, judged)| judgement(judged, id).new.certain)
        .collect();
    let owed: Vec<_> = checks
        .iter()
        .map(|(id, judged)| accepted(&judged.owed, id))
        .collect();
    let grown = vec![
        (print("p/a.py", "p/b.py"), Some(5)),
        (print("p/a.py", "p/c.py"), Some(11)),
        (print("p/b.py", "p/c.py"), Some(11)),
    ];
    assert_eq!(new, [0, 0, 0, 0]);
    assert_eq!(
        owed,
        [
            vec![(print(a, c), Some(6)), (print(a, d), Some(12))],
            grown.clone(),
            grown,
            vec![(print(a, c), Some(12))],
        ]
    );
    let refusing: Vec<_> = checks
        .iter()
        .map(|(_, judged)| (told(judged), judged.refuses))
        .collect();
    let nothing = (
        RULE.to_owned(),
        "ordy.toml".to_owned(),
        6,
        Wrong::AcceptMatchesNothing(Unset::TakesNothing),
        true,
    );
    assert_eq!(
        refusing,
        [
            (vec![], false),
            (vec![], false),
            (vec![], false),
            (vec![nothing], true)
        ]
    );
}

/// A breach possible on the base and certain on the head stands in one state alone: new, and not paid.
///
/// Scenario: the root declares, on the base and the head, a forbid of what `pkg/app/a.py` reaches of `pkg/db/c.py` and a standing accept of it; on the base `a.py` imports `lib/b.py` and `lib/e.py`, each writing `from pkg.db import c`, which `db/__init__.py` answers binding `c`; on the head `a.py` imports `lib/b.py` alone, which imports `pkg.db.c`.
///
/// Expected behavior:
/// - one certain breach new, none owed, none paid, and no paid breach named.
#[test]
fn a_breach_made_certain_is_new_and_not_paid() {
    let root = declaring(vec![
        reaches("pkg/db/c.py"),
        ("accept", accept(6, RULE, ("pkg/app/a.py", "pkg/db/c.py"))),
    ]);
    let files = |a: &'static str, b: &'static str, db: &'static str| {
        let mut files = pkg(b, db);
        if let Some(at) = files.iter_mut().find(|(path, _)| *path == "pkg/app/a.py") {
            at.1 = a;
        }
        files.push(("pkg/lib/e.py", "from pkg.db import c\n"));
        files
    };
    let base = files(
        "import pkg.lib.b\nimport pkg.lib.e\n",
        "from pkg.db import c\n",
        "c = 1\n",
    );
    let head = files("import pkg.lib.b\n", "import pkg.db.c\n", "c = 1\n");

    let judged = checked((&base, &head), root, &[]);

    let rule = judgement(&judged, RULE);
    assert_eq!(
        (rule.new, rule.owed, rule.paid),
        (certain(1), certain(0), certain(0))
    );
    assert_eq!(judged.paid, []);
}

/// Where two accepts take a breach on, the first by its line is the one that it is named with, of a forbid and of an acyclic rule counted by its components and by its members' rows.
///
/// Scenario: the root declares `app-no-db` of `pkg/db` with two new accepts of `a.py` to `pkg/db`, at lines 6 and 12, `a.py` reaching `db/c.py`; and `p-acyclic`, with no set to avoid and avoiding `p/__init__.py`, with two new accepts of `p/a.py` and `p/b.py`, at lines 5 and 11, which import each other; on the head alone.
///
/// Expected behavior:
/// - each breach is accepted, named with the accept at the first line, 6 or 5.
#[test]
fn where_two_accepts_take_a_breach_on_the_first_is_named() {
    let two = |declared: (&'static str, Table), (id, first, second): (&str, u32, u32), ends| {
        let mut root = declaring(vec![
            declared,
            ("accept", accept(first, id, ends)),
            ("accept", accept(second, id, ends)),
        ]);
        root.entries.push(declined());
        root
    };
    let forbid = two(reaches("pkg/db"), (RULE, 6, 12), ("pkg/app/a.py", "pkg/db"));
    let counted = |avoiding| two(cycled(avoiding), ("p-acyclic", 5, 11), ("p/a.py", "p/b.py"));
    let bare = |root: &Table| {
        let mut bare = root.clone();
        bare.entries.retain(|entry| entry.key != "accept");
        bare
    };
    let check = |files: &[(&'static str, &'static str)], root: Table| {
        checked_apart((files, files), (Some(bare(&root)), root), (&[], &[]))
    };

    let routed = check(&pkg(ON_BASE, ""), forbid);
    let cycles: Vec<Judged> = [None, Some("p/__init__.py")]
        .into_iter()
        .map(|avoiding| check(&p("import p.a\n", "c = 1\n"), counted(avoiding)))
        .collect();

    let (a, init, c) = ("pkg/app/a.py", "pkg/db/__init__.py", "pkg/db/c.py");
    assert_eq!(
        accepted(&routed.owed, RULE),
        [(print(a, init), Some(6)), (print(a, c), Some(6))]
    );
    for cycle in &cycles {
        assert_eq!(
            accepted(&cycle.owed, "p-acyclic"),
            [(print("p/a.py", "p/b.py"), Some(5))]
        );
    }
}
