// SPDX-License-Identifier: MIT OR Apache-2.0
//! Exceptions and accepts judged by a check: an exception masks its rule's imports on each graph and is counted by its mark, an accept takes on breaches that stay owed and never new, each beside its rule and up to a template's limit, and each that sets nothing aside is told at its line (section 16 of `docs/spec/rules.md`).

use declarations::{Entry, Table, Value};
use ports::MemoryProjects;
use rules::{Place, Split};

use super::super::declared::{OWN, declaring, rule, text};
use super::super::{engine, history, judged};
use super::local::{shop, told};
use crate::check::answer::Masked;
use crate::check::{Judged, Unset, Verdict, Wrong};

/// A local file: its path, its bytes, which tell it apart, and its
/// document.
type Local = (&'static str, &'static str, Table);

/// The files of a tree, each by its path with its text.
type Files<'files> = &'files [(&'static str, &'static str)];

/// Returns the check of a codebase whose base holds `base` and whose head
/// `head`, each beside the root `ordy.toml` of the document `root` and
/// `locals`.
fn checked((base, head): (Files<'_>, Files<'_>), root: Table, locals: &[Local]) -> Judged {
    let mut declared: Vec<(&str, &str)> = vec![("ordy.toml", OWN)];
    let mut projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], Ok(Some(root)));
    for (path, bytes, document) in locals {
        declared.push((path, bytes));
        projects = projects.with_document(bytes.as_bytes(), &[], Ok(Some(document.clone())));
    }
    let base = [base, &declared].concat();
    let head = [head, &declared].concat();
    judged(&engine(&head, history(&base, &head), projects)).unwrap()
}

/// Returns a local file's top that holds `entries`.
const fn top(entries: Vec<Entry>) -> Table {
    Table { line: 1, entries }
}

/// Returns the entry of `key`, at `line`, that holds the tables `tables`.
fn tables(key: &str, line: u32, tables: Vec<Table>) -> Entry {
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
fn exception(line: u32, rule: &str, (from, to): (&str, &str), mark: &str) -> Table {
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
fn accept(line: u32, rule: &str, (from, to): (&str, &str)) -> Table {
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
fn open_units() -> Table {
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
fn names_no_store() -> Table {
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
/// Scenario: as above, with no exception, `billing/ledger.py` imports `shop.store.shelf` on the head alone; `billing`'s local file accepts, at line 6, the breach from `ledger.py` to `../store/shelf.py`, and, at line 9, one from `ledger.py` to `../sales`, which is none.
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

    let judged = checked(
        (&base, &head),
        open_units(),
        &[("shop/billing/ordy.toml", "# billing\n", local)],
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

/// A rule that a template gives a unit takes exceptions in the unit's own file, up to the template's limit, 0 where it states none: the first past it is told `over_limit` relating the template's rule, and masks all the same; the root that names the rule sets nothing aside.
///
/// Scenario: the template `part` gives each unit of `shop/*` the forbid `names-no-store`, at line 5, of what it names of `//shop/store`, with no limit; `billing`'s local file excepts it at line 2, from `ledger.py` to `../store/shelf.py`; the root excepts `billing/names-no-store` at line 9; `billing/ledger.py` imports `shop.store.shelf`.
///
/// Expected behavior:
/// - `billing/names-no-store` is kept, its one import masked `design`;
/// - two findings of the declarations: of `//`, at the root's line 9, an exception that names `billing/names-no-store`, which the root may not set aside; and of `billing/names-no-store`, at the local file's line 2, `over_limit` past the limit 0 of the template `part`'s rule `names-no-store`, relating the template's rule at the root's line 5; each refuses.
#[test]
fn a_template_s_rule_takes_exceptions_in_its_unit_s_file_up_to_its_limit() {
    let files = shop("import shop.store.shelf\n");
    let form = Table {
        line: 5,
        entries: vec![
            text("id", 6, "names-no-store"),
            text("from", 6, "."),
            text("to", 6, "//shop/store"),
            Entry {
                key: "direct".to_owned(),
                line: 6,
                value: Value::Boolean(true),
            },
        ],
    };
    let open = Entry {
        key: "open".to_owned(),
        line: 4,
        value: Value::Boolean(true),
    };
    let template = Table {
        line: 4,
        entries: vec![open, tables("forbid", 5, vec![form])],
    };
    let mut root = declaring(vec![rule(
        "units",
        1,
        vec![text("match", 2, "shop/*"), text("template", 2, "part")],
    )]);
    root.entries.push(Entry {
        key: "templates".to_owned(),
        line: 3,
        value: Value::Table(Table {
            line: 3,
            entries: vec![Entry {
                key: "part".to_owned(),
                line: 4,
                value: Value::Table(template),
            }],
        }),
    });
    root.entries.push(tables(
        "exceptions",
        9,
        vec![exception(
            9,
            "billing/names-no-store",
            ("//shop/billing", "//shop/store"),
            "design",
        )],
    ));
    let local = top(vec![tables(
        "exceptions",
        2,
        vec![exception(
            2,
            "names-no-store",
            ("ledger.py", "../store/shelf.py"),
            "design",
        )],
    )]);

    let judged = checked(
        (&files, &files),
        root,
        &[("shop/billing/ordy.toml", "# billing\n", local)],
    );

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "billing/names-no-store")
        .unwrap();
    assert_eq!(rule.verdict, Some(Verdict::Kept));
    assert_eq!(rule.masked, Some(Masked { design: 1, debt: 0 }));
    let limited = |found: &crate::check::Misdeclared| {
        let Wrong::OverLimit(limited) = &found.what else {
            return None;
        };
        Some((
            limited.limit,
            limited.template.clone(),
            limited.rule.clone(),
            found.related.clone(),
        ))
    };
    let over: Vec<_> = judged.declarations.iter().filter_map(limited).collect();
    let template_rule = Place {
        file: "ordy.toml".to_owned(),
        line: 5,
    };
    assert_eq!(
        over,
        [(
            0,
            "part".to_owned(),
            "names-no-store".to_owned(),
            vec![("billing/names-no-store".to_owned(), template_rule)]
        )]
    );
    let said: Vec<_> = told(&judged)
        .into_iter()
        .map(|(code, file, line, what, refuses)| {
            let what = if let Wrong::OverLimit(_) = what {
                "over_limit".to_owned()
            } else {
                format!("{what:?}")
            };
            (code, file, line, what, refuses)
        })
        .collect();
    let named =
        Wrong::ExceptionMatchesNothing(Unset::NamesNoRule("billing/names-no-store".to_owned()));
    assert_eq!(
        said,
        [
            (
                "//".to_owned(),
                "ordy.toml".to_owned(),
                9,
                format!("{named:?}"),
                true
            ),
            (
                "billing/names-no-store".to_owned(),
                "shop/billing/ordy.toml".to_owned(),
                2,
                "over_limit".to_owned(),
                true
            ),
        ]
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

/// A unit's own file sets aside its layer's rule up to the template's limit of layers, and no rule of another unit whose name its own begins.
///
/// Scenario: the template `part`, open, with the layers `api` over `domain`, a limit of one exception for each layer's rule and none for `reads`, gives each unit the forbid `apart` of what it names of `//shop/kernel.py`; it is applied to `shop/*`, and to `shop/sales` named `billing/x`; `billing/domain.py` imports `shop.billing.api`; `billing`'s local file excepts `layers/domain` at line 2, from `domain.py` to `api.py`, and `x/apart` at line 8.
///
/// Expected behavior:
/// - `billing/layers/domain` is kept, one import masked `design`, and no exception is past its limit;
/// - one finding of the declarations: of `//shop/billing`, at line 8, an exception that names `billing/x/apart`, which `billing`'s file may not set aside, though the template gives it to the unit `billing/x`.
#[test]
fn a_unit_s_file_sets_aside_its_layer_s_rule_up_to_its_limit_and_no_other_unit_s_rule() {
    let mut files = shop("x = 1\n");
    files.push(("shop/billing/api.py", "x = 1\n"));
    files.push(("shop/billing/domain.py", "import shop.billing.api\n"));
    let entry = |key: &str, line, value| Entry {
        key: key.to_owned(),
        line,
        value,
    };
    let form = Table {
        line: 7,
        entries: vec![
            text("id", 8, "apart"),
            text("from", 8, "."),
            text("to", 8, "//shop/kernel.py"),
            entry("direct", 8, Value::Boolean(true)),
        ],
    };
    let limits = Table {
        line: 6,
        entries: vec![entry("layers", 6, Value::Whole(1))],
    };
    let layers = Value::List(vec![
        (5, Value::Text("api".to_owned())),
        (5, Value::Text("domain".to_owned())),
    ]);
    let template = Table {
        line: 4,
        entries: vec![
            entry("open", 5, Value::Boolean(true)),
            entry("layers", 5, layers),
            entry("exceptions", 6, Value::Table(limits)),
            tables("forbid", 7, vec![form]),
        ],
    };
    let mut root = declaring(vec![
        rule(
            "units",
            1,
            vec![text("match", 2, "shop/*"), text("template", 2, "part")],
        ),
        rule(
            "units",
            10,
            vec![
                text("match", 11, "shop/sales"),
                text("name", 11, "billing/x"),
                text("template", 11, "part"),
            ],
        ),
    ]);
    root.entries.push(entry(
        "templates",
        3,
        Value::Table(Table {
            line: 3,
            entries: vec![entry("part", 4, Value::Table(template))],
        }),
    ));
    let local = top(vec![tables(
        "exceptions",
        2,
        vec![
            exception(2, "layers/domain", ("domain.py", "api.py"), "design"),
            exception(8, "x/apart", (".", "//shop/kernel.py"), "debt"),
        ],
    )]);

    let judged = checked(
        (&files, &files),
        root,
        &[("shop/billing/ordy.toml", "# billing\n", local)],
    );

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "billing/layers/domain")
        .unwrap();
    assert_eq!(rule.verdict, Some(Verdict::Kept));
    assert_eq!(rule.masked, Some(Masked { design: 1, debt: 0 }));
    let named = Unset::NamesNoRule("billing/x/apart".to_owned());
    assert_eq!(
        told(&judged),
        [(
            "//shop/billing".to_owned(),
            "shop/billing/ordy.toml".to_owned(),
            8,
            Wrong::ExceptionMatchesNothing(named),
            true
        )]
    );
}
