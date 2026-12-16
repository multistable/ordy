// SPDX-License-Identifier: MIT OR Apache-2.0
//! Exceptions and accepts judged by a check: an exception masks its rule's imports on each graph and is counted by its mark, an accept takes on breaches that stay owed and never new, each beside its rule and up to a template's limit, and each that sets nothing aside is told at its line (section 16 of `docs/spec/rules.md`).

use declarations::{Entry, Table, Value};
use ports::MemoryProjects;
use rules::Split;

use super::super::declared::{OWN, declaring, rule, text};
use super::super::{engine, history, judged};
use super::local::{shop, told};
use crate::check::answer::Masked;
use crate::check::{Judged, Unset, Verdict, Wrong};

/// A local file: its path, its bytes, which tell it apart, and its
/// document.
pub(super) type Local = (&'static str, &'static str, Table);

/// The bytes of the base's root `ordy.toml`, where it declares other than
/// the head's.
const BASE_OWN: &str = "# the base's rules\n";

/// The files of a tree, each by its path with its text.
type Files<'files> = &'files [(&'static str, &'static str)];

/// Returns the check of a codebase whose base holds `base` and whose head
/// `head`, each beside the root `ordy.toml` of the document `root` and
/// `locals`.
pub(super) fn checked(
    (base, head): (Files<'_>, Files<'_>),
    root: Table,
    locals: &[Local],
) -> Judged {
    checked_apart((base, head), (None, root), (locals, locals))
}

/// Returns the check of a codebase whose base holds `base` and whose head
/// `head`: the base beside the root `ordy.toml` of the document
/// `base_root`, or of `root` where it gives none, and `base_locals`; the
/// head beside the root of `root` and `locals`.
pub(super) fn checked_apart(
    (base, head): (Files<'_>, Files<'_>),
    (base_root, root): (Option<Table>, Table),
    (base_locals, locals): (&[Local], &[Local]),
) -> Judged {
    let base_own = if base_root.is_some() { BASE_OWN } else { OWN };
    let mut projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], Ok(Some(root)));
    if let Some(base_root) = base_root {
        projects = projects.with_document(BASE_OWN.as_bytes(), &[], Ok(Some(base_root)));
    }
    let mut on_base: Vec<(&str, &str)> = vec![("ordy.toml", base_own)];
    let mut on_head: Vec<(&str, &str)> = vec![("ordy.toml", OWN)];
    for (declared, locals) in [(&mut on_base, base_locals), (&mut on_head, locals)] {
        for (path, bytes, document) in locals {
            declared.push((path, bytes));
            projects = projects.with_document(bytes.as_bytes(), &[], Ok(Some(document.clone())));
        }
    }
    let base = [base, &on_base].concat();
    let head = [head, &on_head].concat();
    judged(&engine(&head, history(&base, &head), projects)).unwrap()
}

/// Returns a local file's top that holds `entries`.
pub(super) const fn top(entries: Vec<Entry>) -> Table {
    Table { line: 1, entries }
}

/// Returns the entry of `key`, at `line`, that holds the tables `tables`.
pub(super) fn tables(key: &str, line: u32, tables: Vec<Table>) -> Entry {
    let items = tables
        .into_iter()
        .map(|table| (table.line, Value::Table(table)));
    Entry {
        key: key.to_owned(),
        line,
        value: Value::List(items.collect()),
    }
}

/// Returns an `[[exceptions]]` at `line` of `rule`, from `from` to `to`,
/// marked `mark`.
pub(super) fn exception(line: u32, rule: &str, (from, to): (&str, &str), mark: &str) -> Table {
    Table {
        line,
        entries: vec![
            text("rule", line + 1, rule),
            text("from", line + 1, from),
            text("to", line + 1, to),
            text("mark", line + 1, mark),
            text("why", line + 1, "It is the architecture."),
        ],
    }
}

/// Returns an `[[accept]]` at `line` of `rule`, from `from` to `to`.
pub(super) fn accept(line: u32, rule: &str, (from, to): (&str, &str)) -> Table {
    Table {
        line,
        entries: vec![
            text("rule", line + 1, rule),
            text("from", line + 1, from),
            text("to", line + 1, to),
            text("why", line + 1, "It moves next quarter."),
            text("owner", line + 1, "billing-team"),
        ],
    }
}

/// The root of `shop`'s open units `shop/*`.
pub(super) fn open_units() -> Table {
    declaring(vec![rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            Entry {
                key: "open".to_owned(),
                line: 3,
                value: Value::Boolean(true),
            },
        ],
    )])
}

/// `billing`'s forbid, at its local file's line 2, on what its files name
/// of `store`.
pub(super) fn names_no_store() -> Table {
    Table {
        line: 2,
        entries: vec![
            text("id", 3, "names-no-store"),
            text("from", 3, "."),
            text("to", 3, "../store"),
            Entry {
                key: "direct".to_owned(),
                line: 3,
                value: Value::Boolean(true),
            },
        ],
    }
}

/// An exception masks the imports that it names for its rule alone, on the head and the base, and its rule's record counts them by mark; one that masks none is told at its line and refuses.
///
/// Scenario: `billing`'s local file declares `names-no-store`, a forbid of what `billing` names of `store`, and two exceptions of it: one marked `design` at line 6, from `ledger.py` to `../store/shelf.py`, and one marked `debt` at line 9, from `ledger.py` to `../sales`; `billing/ledger.py` imports `shop.store.shelf` on the base and on the head.
///
/// Expected behavior:
/// - `billing/names-no-store` is kept, with no breach new, owed or paid, and its record counts one import masked `design` and none `debt`;
/// - one finding of the declarations: of `billing/names-no-store`, at `shop/billing/ordy.toml` line 9, an exception that masks no import, which refuses;
/// - the check refuses.
#[test]
fn an_exception_masks_its_rule_s_imports_on_both_graphs_and_is_counted_by_its_mark() {
    let files = shop("import shop.store.shelf\n");
    let local = top(vec![
        tables("forbid", 2, vec![names_no_store()]),
        tables(
            "exceptions",
            6,
            vec![
                exception(
                    6,
                    "names-no-store",
                    ("ledger.py", "../store/shelf.py"),
                    "design",
                ),
                exception(9, "names-no-store", ("ledger.py", "../sales"), "debt"),
            ],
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
        .find(|rule| rule.id == "billing/names-no-store")
        .unwrap();
    assert_eq!(rule.verdict, Some(Verdict::Kept));
    assert_eq!(
        (rule.new, rule.owed, rule.paid),
        (Split::default(), Split::default(), Split::default())
    );
    assert_eq!(rule.masked, Some(Masked { design: 1, debt: 0 }));
    let file = "shop/billing/ordy.toml".to_owned();
    assert_eq!(
        told(&judged),
        [(
            "billing/names-no-store".to_owned(),
            file,
            9,
            Wrong::ExceptionMatchesNothing(Unset::MasksNothing),
            true
        )]
    );
    assert!(judged.refuses);
}

/// A breach that an accept takes on is accepted: owed though the base lacks it, never new, refusing nothing, and named among the owed with its accept; an accept that takes on nothing is told at its line.
///
/// Scenario: as above, with no exception, `billing/ledger.py` imports `shop.store.shelf` on the head alone; `billing`'s local file declares the forbid on the base and the head, and on the head alone accepts, at line 6, the breach from `ledger.py` to `../store/shelf.py`, and, at line 9, one from `ledger.py` to `../sales`, which is none: two new accepts.
///
/// Expected behavior:
/// - `billing/names-no-store` is broken, with no breach new, one certain owed, and one certain accepted;
/// - the owed finding names the breach `shop/billing/ledger.py`, `shop/store/shelf.py`, not new, with the accept at line 6, its why and its owner;
/// - one finding of the declarations: of `billing/names-no-store`, at line 9, an accept that takes on no breach, which refuses, and nothing else refuses.
#[test]
fn an_accepted_breach_is_owed_and_never_new_and_an_accept_of_nothing_is_told() {
    let base = shop("x = 1\n");
    let head = shop("import shop.store.shelf\n");
    let local = top(vec![
        tables("forbid", 2, vec![names_no_store()]),
        tables(
            "accept",
            6,
            vec![
                accept(6, "names-no-store", ("ledger.py", "../store/shelf.py")),
                accept(9, "names-no-store", ("ledger.py", "../sales")),
            ],
        ),
    ]);

    let at_base = top(vec![tables("forbid", 2, vec![names_no_store()])]);

    let judged = checked_apart(
        (&base, &head),
        (None, open_units()),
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
    let one = Split {
        certain: 1,
        possible: 0,
    };
    assert_eq!(rule.verdict, Some(Verdict::Broken));
    assert_eq!(
        (rule.new, rule.owed, rule.accepted),
        (Split::default(), one, Some(one))
    );
    let owed: Vec<_> = judged
        .owed
        .iter()
        .map(|finding| {
            let accepted = finding.accepted.as_ref().map(|accept| {
                (
                    accept.place.line,
                    accept.why.as_str(),
                    accept.owner.as_str(),
                )
            });
            (finding.fingerprint.clone(), finding.new, accepted)
        })
        .collect();
    let breach = [
        "shop/billing/ledger.py".to_owned(),
        "shop/store/shelf.py".to_owned(),
    ];
    assert_eq!(
        owed,
        [(
            breach,
            false,
            Some((6, "It moves next quarter.", "billing-team"))
        )]
    );
    let file = "shop/billing/ordy.toml".to_owned();
    assert_eq!(
        told(&judged),
        [(
            "billing/names-no-store".to_owned(),
            file,
            9,
            Wrong::AcceptMatchesNothing(Unset::TakesNothing),
            true
        )]
    );
}

/// A local file's exception masks only imports with an end in its unit: one whose two ends lie outside masks nothing and is told.
///
/// Scenario: `billing`'s local file declares `names-no-store` and, at line 6, an exception of it from `//shop/sales/order.py` to `//shop/store/shelf.py`, an import that `shop/sales/order.py` makes; `billing/ledger.py` imports nothing.
///
/// Expected behavior:
/// - one finding of the declarations: of `billing/names-no-store`, at line 6, an exception that masks no import, which refuses.
#[test]
fn a_local_exception_masks_no_import_with_no_end_in_its_unit() {
    let mut files = shop("x = 1\n");
    if let Some(order) = files
        .iter_mut()
        .find(|(path, _)| *path == "shop/sales/order.py")
    {
        order.1 = "import shop.store.shelf\n";
    }
    let local = top(vec![
        tables("forbid", 2, vec![names_no_store()]),
        tables(
            "exceptions",
            6,
            vec![exception(
                6,
                "names-no-store",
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

    assert_eq!(
        told(&judged),
        [(
            "billing/names-no-store".to_owned(),
            "shop/billing/ordy.toml".to_owned(),
            6,
            Wrong::ExceptionMatchesNothing(Unset::MasksNothing),
            true
        )]
    );
}
