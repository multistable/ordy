// SPDX-License-Identifier: MIT OR Apache-2.0
//! The accept that a breach is named with: the first that takes it on, and none on a breach that no accept takes on; and the owed breaches that no accept takes on, counted of each certainty (16.6 of `docs/spec/rules.md`, 4 and 6.11 of `docs/spec/record.md`).

use declarations::Table;
use rules::Split;

use super::super::declared::{declaring, rule, text};
use super::asides::{accept, checked, checked_apart};
use crate::check::{Finding, Judged, Judgement};

/// The rule of these tests that is a forbid.
pub(super) const RULE: &str = "app-no-db";

/// Returns the files of `pkg`: its `app/a.py`, which imports `lib/b.py`,
/// that file with the text `b`, and the files `c.py` and `d.py` of its
/// `db`, whose `__init__.py` holds `db`.
pub(super) fn pkg(b: &'static str, db: &'static str) -> Vec<(&'static str, &'static str)> {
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
pub(super) fn app_no_db() -> (&'static str, Table) {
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
pub(super) const ON_BASE: &str = "import pkg.db.c\n";

/// The head: `lib/b.py` imports `db/c.py` and `db/d.py`.
pub(super) const ON_HEAD: &str = "import pkg.db.c\nimport pkg.db.d\n";

/// Returns the record of the rule `id` in `judged`.
pub(super) fn judgement<'j>(judged: &'j Judged, id: &str) -> &'j Judgement {
    judged.rules.iter().find(|rule| rule.id == id).unwrap()
}

/// Returns `many` certain breaches.
pub(super) const fn certain(many: usize) -> Split {
    Split {
        certain: many,
        possible: 0,
    }
}

/// Returns the fingerprint of each of `found` of the rule `code`, with the
/// line of the accept that it is named with, where it is named with one.
pub(super) fn accepted(found: &[Finding], code: &str) -> Vec<([String; 2], Option<u32>)> {
    let each = found.iter().filter(|finding| finding.code == code);
    let each = each.map(|finding| {
        let line = finding.accepted.as_ref().map(|accept| accept.place.line);
        (finding.fingerprint.clone(), line)
    });
    each.collect()
}

/// Returns the fingerprint of the breach between the files `one` and
/// `other`.
pub(super) fn print(one: &str, other: &str) -> [String; 2] {
    [one.to_owned(), other.to_owned()]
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

/// The check counts, of each certainty, the owed breaches that no accept takes on: a rule's owed breaches less those that its accepts take on, possible ones among them.
///
/// Scenario: the root declares `app-no-db` and, at line 6, an accept of it from `pkg/app/a.py` to `pkg/db/c.py`, on the base and the head; on both, `lib/b.py` writes `from pkg.db import c, d`, which `db/__init__.py`, binding `c` and `d`, may answer without loading either file, so that `a.py` reaches `db/__init__.py` certainly and `db/c.py` and `db/d.py` possibly.
///
/// Expected behavior:
/// - the rule owes one certain breach and two possible ones, and its accept takes on the possible one of `db/c.py`;
/// - the check counts one certain breach and one possible one that no accept takes on.
#[test]
fn the_owed_breaches_that_no_accept_takes_on_are_counted_of_each_certainty() {
    let taken = ("accept", accept(6, RULE, ("pkg/app/a.py", "pkg/db/c.py")));
    let files = pkg("from pkg.db import c, d\n", "c = 1\nd = 1\n");

    let judged = checked((&files, &files), declaring(vec![app_no_db(), taken]), &[]);

    let rule = judgement(&judged, RULE);
    let split = |certain, possible| Split { certain, possible };
    assert_eq!((rule.owed, rule.accepted), (split(1, 2), Some(split(0, 1))));
    assert_eq!(judged.totals.unaccepted, split(1, 1));
}
