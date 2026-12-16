// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an exception and an accept match: an exception matches where an import that it masks is a breach of its rule, or a step of one, on the head with no cut, `missing:` names among its ends; one that matches nothing is told, but of a rule judged on no graph; and an accept names a unit that is a member by its folder (16.4, 16.5 and 16.7 of `docs/spec/rules.md`).

use declarations::{Entry, Table, Value};
use rules::Split;

use super::super::declared::{declaring, rule, text};
use super::asides::{accept, checked, exception, open_units, tables, top};
use super::local::{shop, told};
use super::standing::{RULE, certain, domain, judgement};
use crate::check::answer::Masked;
use crate::check::{Unset, Wrong};

/// Returns `judged`'s finding of an exception that matches nothing, of
/// `code`, at line `line` of `file`, which refuses.
fn matching_nothing(code: &str, file: &str, line: u32) -> (String, String, u32, Wrong, bool) {
    (
        code.to_owned(),
        file.to_owned(),
        line,
        Wrong::ExceptionMatchesNothing(Unset::MasksNothing),
        true,
    )
}

/// The entry `direct = true` at `line`.
fn direct(line: u32) -> Entry {
    Entry {
        key: "direct".to_owned(),
        line,
        value: Value::Boolean(true),
    }
}

/// An exception of an acyclic rule matches nothing once the change breaks the cycle that its import was a step of, though it still masks that import: it is told, and the rule pays nothing.
///
/// Scenario: the root declares `m-acyclic` over `shop/m/*.py` and, at line 5, a `debt` exception of it from `shop/m/a.py` to `shop/m/b.py`; on the base `a.py` and `b.py` import each other; the head's `b.py` imports nothing.
///
/// Expected behavior:
/// - no breach new, owed or paid, and no import masked;
/// - one finding of the declarations: of `m-acyclic`, at `ordy.toml` line 5, an exception that matches nothing, which refuses.
#[test]
fn an_exception_of_a_cycle_that_the_change_breaks_matches_nothing() {
    let root = declaring(vec![
        rule(
            "acyclic",
            1,
            vec![
                text("id", 2, "m-acyclic"),
                text("members", 2, "shop/m/*.py"),
            ],
        ),
        (
            "exceptions",
            exception(5, "m-acyclic", ("shop/m/a.py", "shop/m/b.py"), "debt"),
        ),
    ]);
    let files = |b: &'static str| {
        vec![
            ("shop/__init__.py", ""),
            ("shop/m/__init__.py", ""),
            ("shop/m/a.py", "import shop.m.b\n"),
            ("shop/m/b.py", b),
        ]
    };

    let judged = checked((&files("import shop.m.a\n"), &files("b = 1\n")), root, &[]);

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "m-acyclic")
        .unwrap();
    assert_eq!(
        (rule.new, rule.owed, rule.paid),
        (Split::default(), Split::default(), Split::default())
    );
    assert_eq!(rule.masked, Some(Masked { design: 0, debt: 0 }));
    assert_eq!(
        told(&judged),
        [matching_nothing("m-acyclic", "ordy.toml", 5)]
    );
}

/// An exception that masks an import that breaches nothing matches nothing, and counts nothing masked.
///
/// Scenario: the root forbids `shop/domain` to name `shop/infra/y.py` alone, and excepts, at line 6, as `debt`, the import from `shop/domain/a.py` to `shop/infra/x.py`, which `a.py` makes on the base and the head.
///
/// Expected behavior:
/// - no import masked; one finding of the declarations: of the rule, at line 6, an exception that matches nothing.
#[test]
fn an_exception_of_an_import_that_breaches_nothing_matches_nothing() {
    let root = declaring(vec![
        rule(
            "forbid",
            1,
            vec![
                text("id", 2, RULE),
                text("from", 2, "shop/domain"),
                text("to", 2, "shop/infra/y.py"),
                direct(2),
            ],
        ),
        (
            "exceptions",
            exception(6, RULE, ("shop/domain/a.py", "shop/infra/x.py"), "debt"),
        ),
    ]);
    let files = domain(&[("shop/domain/a.py", "import shop.infra.x\n")]);

    let judged = checked((&files, &files), root, &[]);

    assert_eq!(
        judgement(&judged).masked,
        Some(Masked { design: 0, debt: 0 })
    );
    assert_eq!(told(&judged), [matching_nothing(RULE, "ordy.toml", 6)]);
}

/// What sets aside a rule judged on no graph is told nothing.
///
/// Scenario: the root declares the forbid `unbound`, in `report` mode, from `siblings(self)`, which names the member in hand where none is, and, at line 6, an exception of it.
///
/// Expected behavior:
/// - no finding of the declarations, and the check refuses nothing.
#[test]
fn an_exception_of_a_rule_judged_on_no_graph_is_told_nothing() {
    let root = declaring(vec![
        rule(
            "forbid",
            1,
            vec![
                text("id", 2, "unbound"),
                text("from", 2, "siblings(self)"),
                text("to", 2, "shop/infra"),
                text("mode", 2, "report"),
            ],
        ),
        (
            "exceptions",
            exception(
                6,
                "unbound",
                ("shop/domain/a.py", "shop/infra/x.py"),
                "design",
            ),
        ),
    ]);
    let files = domain(&[("shop/domain/a.py", "import shop.infra.x\n")]);

    let judged = checked((&files, &files), root, &[]);

    assert_eq!(told(&judged), []);
    assert!(!judged.refuses);
}

/// An exception whose second end names `missing:` masks the missing import that it names, as the forbid judges it.
///
/// Scenario: the root forbids `shop/domain` to name `missing:shop.gone`, and excepts, at line 6, as `design`, the missing import from `shop/domain/a.py` to `missing:shop.gone`, which `a.py` writes on the base and the head.
///
/// Expected behavior:
/// - no breach new or owed, one import masked `design`, and no finding of the declarations.
#[test]
fn an_exception_masks_the_missing_import_that_it_names() {
    let root = declaring(vec![
        rule(
            "forbid",
            1,
            vec![
                text("id", 2, RULE),
                text("from", 2, "shop/domain"),
                text("to", 2, "missing:shop.gone"),
                direct(2),
            ],
        ),
        (
            "exceptions",
            exception(6, RULE, ("shop/domain/a.py", "missing:shop.gone"), "design"),
        ),
    ]);
    let files = domain(&[("shop/domain/a.py", "import shop.gone\n")]);

    let judged = checked((&files, &files), root, &[]);

    let rule = judgement(&judged);
    assert_eq!((rule.new, rule.owed), (certain(0), certain(0)));
    assert_eq!(rule.masked, Some(Masked { design: 1, debt: 0 }));
    assert_eq!(told(&judged), []);
}

/// A local file's exception masks no import into an external package from a file outside its unit, though the import is a step of its rule's breach.
///
/// Scenario: `billing`'s local file forbids `.` to reach `ext:httpx`, and excepts, at line 6, the import from `//shop/sales/order.py` to `ext:httpx`; `billing/ledger.py` imports `shop.sales.order`, which imports `httpx`, on the base and the head.
///
/// Expected behavior:
/// - `billing/no-httpx` owes one breach;
/// - one finding of the declarations: of `billing/no-httpx`, at line 6, an exception that matches nothing.
#[test]
fn a_local_exception_masks_no_import_into_a_package_from_outside_its_unit() {
    let mut files = shop("import shop.sales.order\n");
    if let Some(order) = files
        .iter_mut()
        .find(|(path, _)| *path == "shop/sales/order.py")
    {
        order.1 = "import httpx\n";
    }
    let form = Table {
        line: 2,
        entries: vec![
            text("id", 3, "no-httpx"),
            text("from", 3, "."),
            text("to", 3, "ext:httpx"),
        ],
    };
    let local = top(vec![
        tables("forbid", 2, vec![form]),
        tables(
            "exceptions",
            6,
            vec![exception(
                6,
                "no-httpx",
                ("//shop/sales/order.py", "ext:httpx"),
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
        .find(|rule| rule.id == "billing/no-httpx")
        .unwrap();
    assert_eq!(rule.owed, certain(1));
    assert_eq!(
        told(&judged),
        [matching_nothing(
            "billing/no-httpx",
            "shop/billing/ordy.toml",
            6
        )]
    );
}

/// An accept of a rule whose members are units names a member by its folder: it takes on the unit's breach.
///
/// Scenario: the root makes the open units of `shop/*`, forbids `unit:billing` to name `shop/store`, and accepts, at line 6, the breach from `shop/billing` to `shop/store/shelf.py`; `billing/ledger.py` imports `shop.store.shelf` on the base and the head.
///
/// Expected behavior:
/// - one breach owed and accepted, none new; no finding of the declarations.
#[test]
fn an_accept_names_a_unit_that_is_a_member_by_its_folder() {
    let mut root = open_units();
    let declared = declaring(vec![
        rule(
            "forbid",
            4,
            vec![
                text("id", 5, "billing-no-store"),
                text("from", 5, "unit:billing"),
                text("to", 5, "shop/store"),
                direct(5),
            ],
        ),
        (
            "accept",
            accept(
                6,
                "billing-no-store",
                ("shop/billing", "shop/store/shelf.py"),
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
    assert_eq!(
        (rule.new, rule.owed, rule.accepted),
        (certain(0), certain(1), Some(certain(1)))
    );
    assert_eq!(told(&judged), []);
}
