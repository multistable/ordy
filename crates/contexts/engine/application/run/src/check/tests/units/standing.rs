// SPDX-License-Identifier: MIT OR Apache-2.0
//! Accepts that the base declares too: a standing accept takes on only the breaches that the base owes, and a new one all that it names; and an exception, standing or new, masks all that it names, paired across the change's moves on the base (16.2, 16.6 of `docs/spec/rules.md`).

use declarations::{Entry, Table, Value};
use rules::Split;

use super::super::declared::{declaring, rule, text};
use super::asides::{accept, checked, checked_apart, exception};
use super::local::told;
use crate::check::{Judged, Judgement, Unset, Wrong};

/// The rule of these tests.
pub(super) const RULE: &str = "domain-no-infra";

/// Returns the files of `shop`, its `domain`, `domain/legacy` and `infra`
/// packages, with `infra/x.py` and `infra/y.py`, and `modules`, each by its
/// path with its text.
pub(super) fn domain(
    modules: &[(&'static str, &'static str)],
) -> Vec<(&'static str, &'static str)> {
    let mut files = vec![
        ("shop/__init__.py", ""),
        ("shop/domain/__init__.py", ""),
        ("shop/domain/legacy/__init__.py", ""),
        ("shop/infra/__init__.py", ""),
        ("shop/infra/x.py", "x = 1\n"),
        ("shop/infra/y.py", "y = 1\n"),
    ];
    files.extend_from_slice(modules);
    files
}

/// The forbid `domain-no-infra`, at line 1: of what `shop/domain` names of
/// `shop/infra/x.py` and `shop/infra/y.py`.
pub(super) fn forbid() -> (&'static str, Table) {
    rule(
        "forbid",
        1,
        vec![
            text("id", 2, RULE),
            text("from", 2, "shop/domain"),
            text("to", 2, "shop/infra/x.py union shop/infra/y.py"),
            Entry {
                key: "direct".to_owned(),
                line: 2,
                value: Value::Boolean(true),
            },
        ],
    )
}

/// The root that declares the forbid and an accept of it at line 6 from
/// `shop/domain` to `shop/infra`.
fn accepted() -> Table {
    declaring(vec![
        forbid(),
        ("accept", accept(6, RULE, ("shop/domain", "shop/infra"))),
    ])
}

/// Returns the record of the rule of these tests in `judged`.
pub(super) fn judgement(judged: &Judged) -> &Judgement {
    judged.rules.iter().find(|rule| rule.id == RULE).unwrap()
}

/// Returns `many` certain breaches.
pub(super) const fn certain(many: usize) -> Split {
    Split {
        certain: many,
        possible: 0,
    }
}

/// The base: `a.py` names `x.py`, and `legacy/l1.py` names it too.
const BASE: [(&str, &str); 2] = [
    ("shop/domain/a.py", "import shop.infra.x\n"),
    ("shop/domain/legacy/l1.py", "import shop.infra.x\n"),
];

/// The head: as the base, and `b.py` names `x.py` and `y.py`, `c.py`
/// names `y.py`, and `legacy/l2.py` names `x.py` and `y.py`.
const HEAD: [(&str, &str); 5] = [
    ("shop/domain/a.py", "import shop.infra.x\n"),
    (
        "shop/domain/b.py",
        "import shop.infra.x\nimport shop.infra.y\n",
    ),
    ("shop/domain/c.py", "import shop.infra.y\n"),
    ("shop/domain/legacy/l1.py", "import shop.infra.x\n"),
    (
        "shop/domain/legacy/l2.py",
        "import shop.infra.x\nimport shop.infra.y\n",
    ),
];

/// A standing accept takes on only the breaches that the base owes: every other breach that its ends name is new, and refuses.
///
/// Scenario: the root declares, on the base and the head, the forbid `domain-no-infra` of what `shop/domain` names of `infra/x.py` and `infra/y.py`, and an accept of it from `shop/domain` to `shop/infra`; the base's `a.py` and `legacy/l1.py` name `x.py`; the head adds `b.py` naming `x.py` and `y.py`, `c.py` naming `y.py`, and `legacy/l2.py` naming `x.py` and `y.py`.
///
/// Expected behavior:
/// - five breaches new, `b.py` to each, `c.py` to `y.py` and `legacy/l2.py` to each, two owed and accepted, `a.py` and `legacy/l1.py` to `x.py`, none paid; no finding of the declarations;
/// - the check refuses.
#[test]
fn a_standing_accept_takes_on_only_what_the_base_owes() {
    let judged = checked((&domain(&BASE), &domain(&HEAD)), accepted(), &[]);

    let rule = judgement(&judged);
    assert_eq!(
        (rule.new, rule.owed, rule.paid, rule.accepted),
        (certain(5), certain(2), certain(0), Some(certain(2)))
    );
    assert_eq!(told(&judged), []);
    assert!(judged.refuses);
}

/// An accept that the change adds takes on every breach that its ends name.
///
/// Scenario: as above, the base declaring the forbid alone.
///
/// Expected behavior:
/// - no breach new, seven owed and accepted, none paid; no finding of the declarations;
/// - the check refuses nothing.
#[test]
fn a_new_accept_takes_on_all_that_it_names() {
    let base = declaring(vec![forbid()]);

    let judged = checked_apart(
        (&domain(&BASE), &domain(&HEAD)),
        (Some(base), accepted()),
        (&[], &[]),
    );

    let rule = judgement(&judged);
    assert_eq!(
        (rule.new, rule.owed, rule.paid, rule.accepted),
        (certain(0), certain(7), certain(0), Some(certain(7)))
    );
    assert_eq!(told(&judged), []);
    assert!(!judged.refuses);
}

/// A standing accept does not let a change swap the breach that it took on for another: the breach paid is paid, and the one added is new.
///
/// Scenario: the root declares the forbid and the accept above on the base and the head; the base's `a.py` names `x.py`; the head's `a.py` names nothing, and its `b.py` names `y.py`.
///
/// Expected behavior:
/// - one breach new, `b.py` to `y.py`, none owed or accepted, one paid;
/// - one finding of the declarations: of `domain-no-infra`, at `ordy.toml` line 6, an accept that takes on no breach, which refuses.
#[test]
fn a_standing_accept_takes_on_no_breach_that_a_swap_adds() {
    let root = declaring(vec![
        forbid(),
        ("accept", accept(6, RULE, ("shop/domain", "shop/infra"))),
    ]);
    let base = domain(&[("shop/domain/a.py", "import shop.infra.x\n")]);
    let head = domain(&[
        ("shop/domain/a.py", "a = 1\n"),
        ("shop/domain/b.py", "import shop.infra.y\n"),
    ]);

    let judged = checked((&base, &head), root, &[]);

    let rule = judgement(&judged);
    assert_eq!(
        (rule.new, rule.owed, rule.paid, rule.accepted),
        (certain(1), certain(0), certain(1), Some(certain(0)))
    );
    assert_eq!(
        told(&judged),
        [(
            RULE.to_owned(),
            "ordy.toml".to_owned(),
            6,
            Wrong::AcceptMatchesNothing(Unset::TakesNothing),
            true
        )]
    );
}

/// An exception whose end names a file where the change moved it masks the import on the base too, paired across the move: the breach is neither paid nor new.
///
/// Scenario: the root declares the forbid and, on the base and the head, an exception of it at line 6 from `shop/domain/a2.py` to `shop/infra/x.py`; the base's `a.py` names `x.py`; the head moves `a.py` to `a2.py`, its bytes the same.
///
/// Expected behavior:
/// - no breach new, owed or paid; one import masked; no finding of the declarations.
#[test]
fn an_exception_masks_a_moved_file_s_import_on_the_base_by_its_pair() {
    let root = declaring(vec![
        forbid(),
        (
            "exceptions",
            exception(6, RULE, ("shop/domain/a2.py", "shop/infra/x.py")),
        ),
    ]);
    let base = domain(&[("shop/domain/a.py", "import shop.infra.x\n")]);
    let head = domain(&[("shop/domain/a2.py", "import shop.infra.x\n")]);

    let judged = checked((&base, &head), root, &[]);

    let rule = judgement(&judged);
    assert_eq!(
        (rule.new, rule.owed, rule.paid),
        (certain(0), certain(0), certain(0))
    );
    assert_eq!(rule.masked, Some(1));
    assert_eq!(told(&judged), []);
}

/// A base whose declarations do not read makes every accept of the head standing: it takes on only what the base owes, and growth is new, so that a check that cannot read the base loosens nothing.
///
/// Scenario: as the standing case above, the head's root declaring the forbid and the accept, and the base's root the same with an exception that holds `mark`, which this version refuses.
///
/// Expected behavior:
/// - five breaches new, two owed and accepted, as of a standing accept; no finding of the declarations; the check refuses.
#[test]
fn a_base_whose_configuration_is_refused_makes_every_accept_standing() {
    let mut base = accepted();
    let marked = Table {
        line: 20,
        entries: vec![
            text("rule", 21, RULE),
            text("from", 21, "shop/domain/a.py"),
            text("to", 21, "shop/infra/x.py"),
            text("mark", 21, "debt"),
            text("why", 21, "It is debt."),
        ],
    };
    base.entries
        .extend(declaring(vec![("exceptions", marked)]).entries);

    let judged = checked_apart(
        (&domain(&BASE), &domain(&HEAD)),
        (Some(base), accepted()),
        (&[], &[]),
    );

    let rule = judgement(&judged);
    assert_eq!(
        (rule.new, rule.owed, rule.accepted),
        (certain(5), certain(2), Some(certain(2)))
    );
    assert_eq!(told(&judged), []);
    assert!(judged.refuses);
}

/// An exception whose first end names a file where the change moved it masks on the base its imports into a package and of a missing name too, each paired across the move by the package's name and the missing name.
///
/// Scenario: the root declares a forbid of what `shop/domain` names of `ext:httpx` and `missing:shop.gone`, and, on the base and the head, an exception of it at line 6 from `shop/domain/a2.py` to both; the base's `a.py` imports `httpx` and `shop.gone`; the head moves `a.py` to `a2.py`, its bytes the same.
///
/// Expected behavior:
/// - no breach new, owed or paid; two imports masked; no finding of the declarations.
#[test]
fn an_exception_masks_a_moved_file_s_package_and_missing_name_on_the_base_by_their_pairs() {
    let to = "ext:httpx union missing:shop.gone";
    let root = declaring(vec![
        rule(
            "forbid",
            1,
            vec![
                text("id", 2, RULE),
                text("from", 2, "shop/domain"),
                text("to", 2, to),
                Entry {
                    key: "direct".to_owned(),
                    line: 2,
                    value: Value::Boolean(true),
                },
            ],
        ),
        ("exceptions", exception(6, RULE, ("shop/domain/a2.py", to))),
    ]);
    let written = "import httpx\nimport shop.gone\n";
    let base = domain(&[("shop/domain/a.py", written)]);
    let head = domain(&[("shop/domain/a2.py", written)]);

    let judged = checked((&base, &head), root, &[]);

    let rule = judgement(&judged);
    assert_eq!(
        (rule.new, rule.owed, rule.paid),
        (certain(0), certain(0), certain(0))
    );
    assert_eq!(rule.masked, Some(2));
    assert_eq!(told(&judged), []);
}
