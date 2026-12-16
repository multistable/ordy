// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a standing `debt` exception may hide, which only shrinks, and the accept that a breach is named with: the first that takes it on, and none on a breach that no accept takes on (16.2 and 16.6 of `docs/spec/rules.md`, 4 of `docs/spec/record.md`).

use declarations::Table;
use rules::Split;

use super::super::declared::{declaring, rule, text};
use super::asides::{accept, checked, checked_apart, exception};
use crate::check::answer::Masked;
use crate::check::{Finding, Judged, Judgement};

/// The rule of these tests that is a forbid.
const RULE: &str = "app-no-db";

/// Returns the files of `pkg`: its `app/a.py`, which imports `lib/b.py`,
/// that file with the text `b`, and the files `c.py` and `d.py` of its
/// `db`, whose `__init__.py` holds `db`.
fn pkg(b: &'static str, db: &'static str) -> Vec<(&'static str, &'static str)> {
    vec![
        ("pkg/__init__.py", ""),
        ("pkg/app/__init__.py", ""),
        ("pkg/app/a.py", "import pkg.lib.b\n"),
        ("pkg/lib/__init__.py", ""),
        ("pkg/lib/b.py", b),
        ("pkg/db/__init__.py", db),
        ("pkg/db/c.py", "c = 1\n"),
        ("pkg/db/d.py", "d = 1\n"),
    ]
}

/// The forbid `app-no-db`, at line 1: of what `pkg/app/a.py` reaches of
/// `pkg/db`.
fn app_no_db() -> (&'static str, Table) {
    rule(
        "forbid",
        1,
        vec![
            text("id", 2, RULE),
            text("from", 2, "pkg/app/a.py"),
            text("to", 2, "pkg/db"),
        ],
    )
}

/// The base: `lib/b.py` imports `db/c.py`.
const ON_BASE: &str = "import pkg.db.c\n";

/// The head: `lib/b.py` imports `db/c.py` and `db/d.py`.
const ON_HEAD: &str = "import pkg.db.c\nimport pkg.db.d\n";

/// Returns the record of the rule `id` in `judged`.
fn judgement<'j>(judged: &'j Judged, id: &str) -> &'j Judgement {
    judged.rules.iter().find(|rule| rule.id == id).unwrap()
}

/// Returns `many` certain breaches.
const fn certain(many: usize) -> Split {
    Split {
        certain: many,
        possible: 0,
    }
}

/// Returns the fingerprint of each of `found` of the rule `code`, with the
/// line of the accept that it is named with, where it is named with one.
fn accepted(found: &[Finding], code: &str) -> Vec<([String; 2], Option<u32>)> {
    let each = found.iter().filter(|finding| finding.code == code);
    let each = each.map(|finding| {
        let line = finding.accepted.as_ref().map(|accept| accept.place.line);
        (finding.fingerprint.clone(), line)
    });
    each.collect()
}

/// Returns the fingerprint of the breach between the files `one` and
/// `other`.
fn print(one: &str, other: &str) -> [String; 2] {
    [one.to_owned(), other.to_owned()]
}

/// A standing `debt` exception hides no breach that the change adds through the import that it masks: the breach is new, and refuses; what the base hid stays hidden.
///
/// Scenario: the root declares, on the base and the head, `app-no-db` and, at line 6, a `debt` exception of it from `pkg/app/a.py` to `pkg/lib/b.py`; `a.py` imports `lib/b.py`, which imports `db/c.py` on the base, and `db/d.py` too on the head.
///
/// Expected behavior:
/// - one certain breach new, `a.py` to `db/d.py`, none owed; one import masked `debt`;
/// - the check refuses.
#[test]
fn a_standing_debt_exception_hides_no_breach_that_the_change_adds() {
    let root = declaring(vec![
        app_no_db(),
        (
            "exceptions",
            exception(6, RULE, ("pkg/app/a.py", "pkg/lib/b.py"), "debt"),
        ),
    ]);

    let judged = checked((&pkg(ON_BASE, ""), &pkg(ON_HEAD, "")), root, &[]);

    let rule = judgement(&judged, RULE);
    assert_eq!((rule.new, rule.owed), (certain(1), certain(0)));
    assert_eq!(
        accepted(&judged.new, RULE),
        [(print("pkg/app/a.py", "pkg/db/d.py"), None)]
    );
    assert!(judged.refuses);
}

/// A standing `debt` exception of an acyclic rule hides no cycle that the change grows through the import that it masks.
///
/// Scenario: the root declares, on the base and the head, `p-acyclic` over `p/*.py` and, at line 5, a `debt` exception of it from `p/a.py` to `p/b.py`; on the base `a.py` and `b.py` import each other, and on the head `b.py` imports `c.py` too, which imports `a.py`.
///
/// Expected behavior:
/// - two certain breaches new, `a.py` with `c.py` and `b.py` with `c.py`; the check refuses.
#[test]
fn a_standing_debt_exception_hides_no_cycle_that_the_change_grows() {
    let root = declaring(vec![
        rule(
            "acyclic",
            1,
            vec![text("id", 2, "p-acyclic"), text("members", 2, "p/*.py")],
        ),
        (
            "exceptions",
            exception(5, "p-acyclic", ("p/a.py", "p/b.py"), "debt"),
        ),
    ]);
    let files = |b: &'static str, c: &'static str| {
        vec![
            ("p/__init__.py", ""),
            ("p/a.py", "import p.b\n"),
            ("p/b.py", b),
            ("p/c.py", c),
        ]
    };

    let judged = checked(
        (
            &files("import p.a\n", "c = 1\n"),
            &files("import p.a\nimport p.c\n", "import p.a\n"),
        ),
        root,
        &[],
    );

    assert_eq!(judgement(&judged, "p-acyclic").new, certain(2));
    assert!(judged.refuses);
}

/// A standing `debt` exception masks an import at its certainty on the base or a surer one alone: one that the base holds as possible and the change makes certain is masked no more, and its breach is new.
///
/// Scenario: the root declares, on the base and the head, a forbid of what `pkg/app/a.py` names of `pkg/db/c.py` and, at line 6, a `debt` exception of it between the two; `a.py` writes `from pkg.db import c`, which `db/__init__.py` answers on the base, binding `c`, and does not on the head.
///
/// Expected behavior:
/// - one certain breach new, and no import masked; the check refuses.
#[test]
fn an_import_that_the_change_makes_certain_is_masked_no_more() {
    let root = declaring(vec![
        rule(
            "forbid",
            1,
            vec![
                text("id", 2, RULE),
                text("from", 2, "pkg/app/a.py"),
                text("to", 2, "pkg/db/c.py"),
            ],
        ),
        (
            "exceptions",
            exception(6, RULE, ("pkg/app/a.py", "pkg/db/c.py"), "debt"),
        ),
    ]);
    let files = |db: &'static str| {
        let mut files = pkg("b = 1\n", db);
        if let Some(a) = files.iter_mut().find(|(path, _)| *path == "pkg/app/a.py") {
            a.1 = "from pkg.db import c\n";
        }
        files
    };

    let judged = checked((&files("c = 1\n"), &files("")), root, &[]);

    let rule = judgement(&judged, RULE);
    assert_eq!(rule.new, certain(1));
    assert_eq!(rule.masked, Some(Masked { design: 0, debt: 0 }));
    assert!(judged.refuses);
}

/// A breach is named with the first accept that takes it on, a standing one only where the base owes it, and with none where none does.
///
/// Scenario: the root declares `app-no-db` and, at line 6, an accept of it from `pkg/app/a.py` to `pkg/db`, on the base and the head, and, on the head alone, a second at line 12 with the same ends but `pkg/db/d.py`; `a.py` imports `lib/b.py`, which imports `db/c.py` on the base, and `db/d.py` too on the head; then the same with the first accept alone.
///
/// Expected behavior:
/// - with both: no breach new; owed and accepted `a.py` to `db/__init__.py` and to `db/c.py`, each with the accept at line 6, and to `db/d.py` with the accept at line 12;
/// - with the first alone: `a.py` to `db/d.py` new, named with no accept, the others owed with the accept at line 6.
#[test]
fn a_breach_is_named_with_the_first_accept_that_takes_it_on_and_none_where_none_does() {
    let first = ("accept", accept(6, RULE, ("pkg/app/a.py", "pkg/db")));
    let second = ("accept", accept(12, RULE, ("pkg/app/a.py", "pkg/db/d.py")));
    let standing = declaring(vec![app_no_db(), first.clone()]);
    let both = declaring(vec![app_no_db(), first, second]);
    let files = (&pkg(ON_BASE, "")[..], &pkg(ON_HEAD, "")[..]);

    let named = checked_apart(files, (Some(standing.clone()), both), (&[], &[]));
    let alone = checked(files, standing, &[]);

    let (init, c, d) = (
        print("pkg/app/a.py", "pkg/db/__init__.py"),
        print("pkg/app/a.py", "pkg/db/c.py"),
        print("pkg/app/a.py", "pkg/db/d.py"),
    );
    assert_eq!(accepted(&named.new, RULE), []);
    assert_eq!(
        accepted(&named.owed, RULE),
        [
            (init.clone(), Some(6)),
            (c.clone(), Some(6)),
            (d.clone(), Some(12))
        ]
    );
    assert_eq!(accepted(&alone.new, RULE), [(d, None)]);
    assert_eq!(accepted(&alone.owed, RULE), [(init, Some(6)), (c, Some(6))]);
}

/// An accept of an acyclic rule names no cycle that the change grows, and a standing accept no breach that the change makes certain.
///
/// Scenario: the root declares, on the base and the head, `p-acyclic` over `p/*.py`, with no set to avoid and then avoiding `p/__init__.py`, and, at line 5, an accept of it from `p` to `p`; on the base `a.py` and `b.py` import each other, and on the head `b.py` imports `c.py` too, which imports `a.py`; then a forbid of what `pkg/app/a.py` names of `pkg/db/c.py`, its import possible on the base and certain on the head, with a standing accept between the two.
///
/// Expected behavior:
/// - the cycle, either way: `a.py` with `b.py` owed with the accept, `a.py` with `c.py` and `b.py` with `c.py` new with none;
/// - the forbid: one certain breach new, named with no accept.
#[test]
fn an_accept_names_no_breach_that_it_does_not_take_on() {
    let cycled = |avoiding: Option<&str>| {
        let mut entries = vec![text("id", 2, "p-acyclic"), text("members", 2, "p/*.py")];
        entries.extend(avoiding.map(|avoiding| text("avoiding", 2, avoiding)));
        declaring(vec![
            rule("acyclic", 1, entries),
            ("accept", accept(5, "p-acyclic", ("p", "p"))),
        ])
    };
    let files = |b: &'static str, c: &'static str| {
        vec![
            ("p/__init__.py", ""),
            ("p/a.py", "import p.b\n"),
            ("p/b.py", b),
            ("p/c.py", c),
        ]
    };
    let surer = declaring(vec![
        rule(
            "forbid",
            1,
            vec![
                text("id", 2, RULE),
                text("from", 2, "pkg/app/a.py"),
                text("to", 2, "pkg/db/c.py"),
            ],
        ),
        ("accept", accept(6, RULE, ("pkg/app/a.py", "pkg/db/c.py"))),
    ]);
    let named = |db: &'static str| {
        let mut files = pkg("b = 1\n", db);
        if let Some(a) = files.iter_mut().find(|(path, _)| *path == "pkg/app/a.py") {
            a.1 = "from pkg.db import c\n";
        }
        files
    };

    let (base, head) = (
        files("import p.a\n", "c = 1\n"),
        files("import p.a\nimport p.c\n", "import p.a\n"),
    );
    let grown: Vec<Judged> = [None, Some("p/__init__.py")]
        .into_iter()
        .map(|avoiding| checked((&base, &head), cycled(avoiding), &[]))
        .collect();
    let made = checked((&named("c = 1\n"), &named("")), surer, &[]);

    for grown in &grown {
        assert_eq!(
            accepted(&grown.owed, "p-acyclic"),
            [(print("p/a.py", "p/b.py"), Some(5))]
        );
        assert_eq!(
            accepted(&grown.new, "p-acyclic"),
            [
                (print("p/a.py", "p/c.py"), None),
                (print("p/b.py", "p/c.py"), None)
            ]
        );
    }
    assert_eq!(
        accepted(&made.new, RULE),
        [(print("pkg/app/a.py", "pkg/db/c.py"), None)]
    );
}
