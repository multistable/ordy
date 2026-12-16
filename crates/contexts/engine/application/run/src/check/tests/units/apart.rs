// SPDX-License-Identifier: MIT OR Apache-2.0
//! What tells an exception or an accept apart: a standing one is the base's of the same file, rule and two ends; an accept names a unit all of whose files it holds; a local exception masks no step with no end in its unit; and a standing `debt` exception no missing import that the base does not write (16.2, 16.4 to 16.6 of `docs/spec/rules.md`).

use declarations::{Entry, Table, Value};

use super::super::declared::{declaring, rule, text};
use super::asides::{
    accept, checked, checked_apart, exception, names_no_store, open_units, tables, top,
};
use super::local::{shop, told};
use super::standing::{RULE, certain, domain, forbid, judgement};
use crate::check::answer::Masked;
use crate::check::{Unset, Wrong};

/// Returns the finding of an exception that matches nothing, or of an
/// accept that takes on nothing as `taking` says, of `code` at line `line`
/// of `file`, which refuses.
fn nothing(
    code: &str,
    (file, line): (&str, u32),
    taking: Option<()>,
) -> (String, String, u32, Wrong, bool) {
    let what = match taking {
        Some(()) => Wrong::AcceptMatchesNothing(Unset::TakesNothing),
        None => Wrong::ExceptionMatchesNothing(Unset::MasksNothing),
    };
    (code.to_owned(), file.to_owned(), line, what, true)
}

/// An accept whose second end differs from the base's is new to the change: it takes on the breach that the change adds.
///
/// Scenario: the root declares `domain-no-infra` and, at line 6, an accept of it from `shop/domain`: to `shop/infra/x.py` on the base, and to `shop/infra` on the head; the base's `a.py` names `x.py`, and the head's `b.py` names `y.py` too.
///
/// Expected behavior:
/// - no breach new, two owed and accepted.
#[test]
fn an_accept_of_another_second_end_than_the_base_s_is_new() {
    let at = |to: &str| {
        declaring(vec![
            forbid(),
            ("accept", accept(6, RULE, ("shop/domain", to))),
        ])
    };
    let base = domain(&[("shop/domain/a.py", "import shop.infra.x\n")]);
    let head = domain(&[
        ("shop/domain/a.py", "import shop.infra.x\n"),
        ("shop/domain/b.py", "import shop.infra.y\n"),
    ]);

    let judged = checked_apart(
        (&base, &head),
        (Some(at("shop/infra/x.py")), at("shop/infra")),
        (&[], &[]),
    );

    let rule = judgement(&judged);
    assert_eq!(
        (rule.new, rule.owed, rule.accepted),
        (certain(0), certain(2), Some(certain(2)))
    );
}

/// An accept that a local file declares is new where the base declared one of the same rule and ends in the root alone.
///
/// Scenario: `billing`'s local file declares `names-no-store` on the base and the head, and on the head, at line 6, an accept of it from `ledger.py` to `../store/shelf.py`; the base's root declares, at line 9, an accept of the same rule's text and ends, from `shop/billing/ledger.py` to `shop/store/shelf.py`; `billing/ledger.py` imports `shop.store.shelf` on the head alone.
///
/// Expected behavior:
/// - `billing/names-no-store`: no breach new, one owed and accepted.
#[test]
fn an_accept_in_another_file_than_the_base_s_is_new() {
    let mut base_root = open_units();
    let elsewhere = ("shop/billing/ledger.py", "shop/store/shelf.py");
    base_root
        .entries
        .extend(declaring(vec![("accept", accept(9, "names-no-store", elsewhere))]).entries);
    let at_base = top(vec![tables("forbid", 2, vec![names_no_store()])]);
    let local = top(vec![
        tables("forbid", 2, vec![names_no_store()]),
        tables(
            "accept",
            6,
            vec![accept(
                6,
                "names-no-store",
                ("ledger.py", "../store/shelf.py"),
            )],
        ),
    ]);

    let judged = checked_apart(
        (&shop("x = 1\n"), &shop("import shop.store.shelf\n")),
        (Some(base_root), open_units()),
        (
            &[("shop/billing/ordy.toml", "# billing at the base\n", at_base)],
            &[("shop/billing/ordy.toml", "# billing\n", local)],
        ),
    );

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "billing/names-no-store")
        .unwrap();
    assert_eq!(
        (rule.new, rule.owed, rule.accepted),
        (certain(0), certain(1), Some(certain(1)))
    );
}

/// An accept names a unit by its first end only where that end holds every file of the unit: one that names one of its files takes on no breach of the unit.
///
/// Scenario: the root makes the open units of `shop/*`, forbids `unit:billing` to name `shop/store`, and accepts, at line 6, the breach from `shop/billing/ledger.py`, one of `billing`'s two files, to `shop/store/shelf.py`; `billing/ledger.py` imports `shop.store.shelf` on the base and the head.
///
/// Expected behavior:
/// - one breach owed, none accepted; one finding of the declarations: of `billing-no-store`, at line 6, an accept that takes on nothing.
#[test]
fn an_accept_names_no_unit_of_which_it_holds_some_files() {
    let mut root = open_units();
    let declared = declaring(vec![
        rule(
            "forbid",
            4,
            vec![
                text("id", 5, "billing-no-store"),
                text("from", 5, "unit:billing"),
                text("to", 5, "shop/store"),
                Entry {
                    key: "direct".to_owned(),
                    line: 5,
                    value: Value::Boolean(true),
                },
            ],
        ),
        (
            "accept",
            accept(
                6,
                "billing-no-store",
                ("shop/billing/ledger.py", "shop/store/shelf.py"),
            ),
        ),
    ]);
    root.entries.extend(declared.entries);
    let files = shop("import shop.store.shelf\n");

    let judged = checked((&files, &files), root, &[]);

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "billing-no-store")
        .unwrap();
    assert_eq!((rule.owed, rule.accepted), (certain(1), Some(certain(0))));
    assert_eq!(
        told(&judged),
        [nothing("billing-no-store", ("ordy.toml", 6), Some(()))]
    );
}

/// A local file's exception masks no step of its rule's breach with no end in its unit.
///
/// Scenario: `billing`'s local file forbids `.` to reach `../store`, and excepts, at line 6, the import from `//shop/sales/order.py` to `//shop/store/shelf.py`; `billing/ledger.py` imports `shop.sales.order`, which imports `shop.store.shelf`, on the base and the head.
///
/// Expected behavior:
/// - `billing/reaches-no-store` owes two breaches, `ledger.py` to `store/__init__.py` and to `store/shelf.py`;
/// - one finding of the declarations: of the rule, at line 6, an exception that matches nothing.
#[test]
fn a_local_exception_masks_no_step_with_no_end_in_its_unit() {
    let mut files = shop("import shop.sales.order\n");
    if let Some(order) = files
        .iter_mut()
        .find(|(path, _)| *path == "shop/sales/order.py")
    {
        order.1 = "import shop.store.shelf\n";
    }
    let form = Table {
        line: 2,
        entries: vec![
            text("id", 3, "reaches-no-store"),
            text("from", 3, "."),
            text("to", 3, "../store"),
        ],
    };
    let local = top(vec![
        tables("forbid", 2, vec![form]),
        tables(
            "exceptions",
            6,
            vec![exception(
                6,
                "reaches-no-store",
                ("//shop/sales/order.py", "//shop/store/shelf.py"),
                "debt",
            )],
        ),
    ]);

    let judged = checked(
        (&files, &files),
        open_units(),
        &[("shop/billing/ordy.toml", "# billing\n", local)],
    );

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "billing/reaches-no-store")
        .unwrap();
    assert_eq!(rule.owed, certain(2));
    assert_eq!(
        told(&judged),
        [nothing(
            "billing/reaches-no-store",
            ("shop/billing/ordy.toml", 6),
            None
        )]
    );
}

/// A standing `debt` exception masks no missing import that the base does not write: its breach is new, and the exception matches nothing.
///
/// Scenario: the root declares, on the base and the head, a forbid of what `shop/domain` names of `missing:shop.gone` and, at line 6, a `debt` exception of it from `shop/domain/a.py` to `missing:shop.gone`; the head's `a.py` imports `shop.gone`, and the base's nothing.
///
/// Expected behavior:
/// - one certain breach new, and no import masked;
/// - one finding of the declarations: of the rule, at line 6, an exception that matches nothing.
#[test]
fn a_standing_debt_exception_masks_no_missing_import_that_the_base_does_not_write() {
    let root = declaring(vec![
        rule(
            "forbid",
            1,
            vec![
                text("id", 2, RULE),
                text("from", 2, "shop/domain"),
                text("to", 2, "missing:shop.gone"),
                Entry {
                    key: "direct".to_owned(),
                    line: 2,
                    value: Value::Boolean(true),
                },
            ],
        ),
        (
            "exceptions",
            exception(6, RULE, ("shop/domain/a.py", "missing:shop.gone"), "debt"),
        ),
    ]);
    let base = domain(&[("shop/domain/a.py", "a = 1\n")]);
    let head = domain(&[("shop/domain/a.py", "import shop.gone\n")]);

    let judged = checked((&base, &head), root, &[]);

    let rule = judgement(&judged);
    assert_eq!(rule.new, certain(1));
    assert_eq!(rule.masked, Some(Masked { design: 0, debt: 0 }));
    assert_eq!(told(&judged), [nothing(RULE, ("ordy.toml", 6), None)]);
}

/// An exception that masks a missing import past its rule's point matches nothing: the rule judges no such import.
///
/// Scenario: the root declares a forbid of what `shop/domain` names of `missing:shop.gone` up to `loaded`, and, at line 6, a `design` exception of it from `shop/domain/a.py` to `missing:shop.gone`; `a.py` imports `shop.gone` for types alone, on the base and the head.
///
/// Expected behavior:
/// - no breach new or owed, and no import masked;
/// - one finding of the declarations: of the rule, at line 6, an exception that matches nothing.
#[test]
fn an_exception_of_a_missing_import_past_its_rule_s_point_matches_nothing() {
    let root = declaring(vec![
        rule(
            "forbid",
            1,
            vec![
                text("id", 2, RULE),
                text("from", 2, "shop/domain"),
                text("to", 2, "missing:shop.gone"),
                text("when", 2, "loaded"),
                Entry {
                    key: "direct".to_owned(),
                    line: 2,
                    value: Value::Boolean(true),
                },
            ],
        ),
        (
            "exceptions",
            exception(6, RULE, ("shop/domain/a.py", "missing:shop.gone"), "design"),
        ),
    ]);
    let typed = "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import shop.gone\n";
    let files = domain(&[("shop/domain/a.py", typed)]);

    let judged = checked((&files, &files), root, &[]);

    let rule = judgement(&judged);
    assert_eq!((rule.new, rule.owed), (certain(0), certain(0)));
    assert_eq!(rule.masked, Some(Masked { design: 0, debt: 0 }));
    assert_eq!(told(&judged), [nothing(RULE, ("ordy.toml", 6), None)]);
}

/// An exception of an acyclic rule of units matches an import on a route from one unit to another and back, and nothing on a route from one unit back to itself.
///
/// Scenario: the root makes the open units of `shop/*`, declares `units-apart` over `unit:*`, and excepts, at line 9, the import from `shop/sales/order.py` to `util.py`, which no unit holds, and at line 15 the one from `shop/billing/ledger.py` to `shop/store/shelf.py`; `order.py` and `util.py` import each other, and so do `ledger.py` and `shelf.py`, on the base and the head.
///
/// Expected behavior:
/// - one finding of the declarations: of `units-apart`, at line 9, an exception that matches nothing.
#[test]
fn an_exception_of_a_route_back_to_one_unit_matches_nothing() {
    let mut root = open_units();
    let declared = declaring(vec![
        rule(
            "acyclic",
            4,
            vec![text("id", 5, "units-apart"), text("members", 5, "unit:*")],
        ),
        (
            "exceptions",
            exception(
                9,
                "units-apart",
                ("shop/sales/order.py", "util.py"),
                "design",
            ),
        ),
        (
            "exceptions",
            exception(
                15,
                "units-apart",
                ("shop/billing/ledger.py", "shop/store/shelf.py"),
                "design",
            ),
        ),
    ]);
    root.entries.extend(declared.entries);
    let mut files = shop("import shop.store.shelf\n");
    for (path, text) in &mut files {
        match *path {
            "shop/sales/order.py" => *text = "import util\n",
            "shop/store/shelf.py" => *text = "import shop.billing.ledger\n",
            _ => {}
        }
    }
    files.push(("util.py", "import shop.sales.order\n"));

    let judged = checked((&files, &files), root, &[]);

    assert_eq!(
        told(&judged),
        [nothing("units-apart", ("ordy.toml", 9), None)]
    );
}
