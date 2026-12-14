// SPDX-License-Identifier: MIT OR Apache-2.0
//! The units that a configuration declares, judged by a check: their structural rules on the head and on the base, whose units are carried there by the pairing of their files, and a declared rule whose members are units that nest (section 13 of `docs/spec/rules.md`, 4.2 of `docs/spec/graph.md`).

use declarations::{Entry, Table, Value};

use super::declared::{asked, declaring, rule, set, text};
use super::judged;
use crate::check::{Verdict, Wrong};

/// Returns the entry of `key` at `line` with the texts `texts`, in order.
fn texts(key: &str, line: u32, texts: &[&str]) -> Entry {
    let items = texts
        .iter()
        .map(|text| (line, Value::Text((*text).to_owned())))
        .collect();
    Entry {
        key: key.to_owned(),
        line,
        value: Value::List(items),
    }
}

/// The units of `shop/*`, each with the layers `api` over `domain`.
fn layered(line: u32) -> (&'static str, Table) {
    let entries = vec![
        text("match", line + 1, "shop/*"),
        texts("layers", line + 2, &["api", "domain"]),
        set("open", line + 3),
    ];
    rule("units", line, entries)
}

/// A unit's layer that loads one above it breaks the rule of its layers, new on the head where the base holds no such import, and owed where the base holds it already, since the base's units are the head's carried by the pairing of files.
///
/// Scenario: `shop/sales` has the layers `api` and `domain`; on one head `domain/order.py` comes to import `api/routes.py`, and on another the base imported it already.
///
/// Expected behavior:
/// - the rule `sales/layers/domain` is broken on the first, by two new breaches: `api/routes.py` and its package's `__init__.py`, which the import loads;
/// - on the second the two are owed and none is new: the rule is broken all the same, on the head.
#[test]
fn a_layer_that_loads_one_above_breaks_its_rule_new_or_owed_as_the_base_holds_it() {
    let clean: [(&str, &str); 5] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/api/__init__.py", ""),
        ("shop/sales/api/routes.py", "x = 1\n"),
        ("shop/sales/domain/__init__.py", ""),
    ];
    let order = (
        "shop/sales/domain/order.py",
        "import shop.sales.api.routes\n",
    );
    let quiet = ("shop/sales/domain/order.py", "x = 1\n");
    let with = |file| [clean.as_slice(), &[file]].concat();
    let document = || declaring(vec![layered(3)]);

    let new = judged(&asked((&with(quiet), &with(order)), document())).unwrap();
    let owed = judged(&asked((&with(order), &with(order)), document())).unwrap();

    let of = |judged: &crate::check::Judged| {
        let rule = judged
            .rules
            .iter()
            .find(|rule| rule.id == "sales/layers/domain");
        rule.map(|rule| (rule.verdict, rule.new.certain, rule.owed.certain))
    };
    assert_eq!(of(&new), Some((Some(Verdict::Broken), 2, 0)));
    assert_eq!(of(&owed), Some((Some(Verdict::Broken), 0, 2)));
}

/// A declared rule whose members are units, two of which nest, is judged on no graph and is a finding of the declarations, `units_nest`, which names the two; a rule whose units do not nest is judged.
///
/// Scenario: `shop/*` and `shop/sales/*` are units, open; one acyclic rule's members are `unit:sales union unit:domain`, of which the first holds the second, and another's `unit:sales union unit:billing`.
///
/// Expected behavior:
/// - the first is not judged, with no verdict, and the findings of the declarations hold one, at its line, `sales` holding `domain`;
/// - the second is judged and kept.
#[test]
fn a_rule_whose_member_units_nest_is_judged_on_no_graph_and_told() {
    let files: [(&str, &str); 6] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/domain/__init__.py", ""),
        ("shop/sales/domain/order.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/ledger.py", "x = 1\n"),
    ];
    let units = |line, glob| {
        rule(
            "units",
            line,
            vec![text("match", line, glob), set("open", line)],
        )
    };
    let acyclic = |line, id, members| {
        rule(
            "acyclic",
            line,
            vec![text("id", line, id), text("members", line, members)],
        )
    };
    let document = declaring(vec![
        units(1, "shop/*"),
        units(3, "shop/sales/*"),
        acyclic(5, "nested", "unit:sales union unit:domain"),
        acyclic(8, "apart", "unit:sales union unit:billing"),
    ]);

    let judged = judged(&asked((&files, &files), document)).unwrap();

    let found: Vec<(&str, u32, &Wrong)> = judged
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), found.place.line, &found.what))
        .collect();
    let nest = Wrong::UnitsNest("sales".to_owned(), "domain".to_owned());
    assert_eq!(found, [("nested", 5, &nest)]);
    let verdicts: Vec<(&str, Option<Verdict>)> = judged
        .rules
        .iter()
        .filter(|rule| rule.id == "nested" || rule.id == "apart")
        .map(|rule| (rule.id.as_str(), rule.verdict))
        .collect();
    assert_eq!(verdicts, [("apart", Some(Verdict::Kept)), ("nested", None)]);
}

/// A level's name that names no unit of its match matches nothing and refuses the check, and every other rule is judged all the same.
///
/// Scenario: `shop/*`, open, has the levels `sales`, `ghost` and `billing`, of which no unit is `ghost`; an acyclic rule beside it declares `unit:sales union unit:billing`.
///
/// Expected behavior:
/// - the findings of the declarations hold one, `unit:ghost` matching nothing, at the line of the `[[units]]`, and the check refuses;
/// - `billing/levels`, `sales/levels`'s level being the top, and the acyclic rule are judged and kept.
#[test]
fn a_level_that_names_no_unit_refuses_and_every_other_rule_is_judged() {
    let files: [(&str, &str); 5] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/order.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/ledger.py", "x = 1\n"),
    ];
    let units = rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("levels", 3, &["sales", "ghost", "billing"]),
            set("open", 4),
        ],
    );
    let acyclic = rule(
        "acyclic",
        6,
        vec![
            text("id", 7, "apart"),
            text("members", 8, "unit:sales union unit:billing"),
        ],
    );

    let judged = judged(&asked((&files, &files), declaring(vec![units, acyclic]))).unwrap();

    let found: Vec<(&str, u32, &Wrong)> = judged
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), found.place.line, &found.what))
        .collect();
    let ghost = Wrong::NoUnit("unit:ghost".to_owned());
    assert_eq!(found, [("ghost", 1, &ghost)]);
    assert!(judged.refuses);
    let verdicts: Vec<(&str, Option<Verdict>)> = judged
        .rules
        .iter()
        .filter(|rule| ["apart", "billing/levels"].contains(&rule.id.as_str()))
        .map(|rule| (rule.id.as_str(), rule.verdict))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("apart", Some(Verdict::Kept)),
            ("billing/levels", Some(Verdict::Kept))
        ]
    );
}

/// Returns the entry of `publishes` at `line` that publishes `path` to the
/// units or folders `to`.
fn published_to(line: u32, path: &str, to: &[&str]) -> (u32, Value) {
    let table = Table {
        line,
        entries: vec![text("path", line, path), texts("to", line, to)],
    };
    (line, Value::Table(table))
}

/// The files of three units of `shop/*`: `sales`, whose `api/quote.py` the
/// files `importer` give import, `billing` and `store`.
fn shop(importers: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/api/__init__.py", ""),
        ("shop/sales/api/quote.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/store/__init__.py", ""),
    ];
    [files.as_slice(), importers].concat()
}

/// The closed units of `shop/*`, which read each other and publish their
/// `api` to `billing` alone.
fn published(line: u32) -> (&'static str, Table) {
    let publishes = Entry {
        key: "publishes".to_owned(),
        line: line + 3,
        value: Value::List(vec![published_to(line + 3, "api", &["../billing"])]),
    };
    let entries = vec![
        text("match", line + 1, "shop/*"),
        texts("reads", line + 2, &[".."]),
        publishes,
    ];
    rule("units", line, entries)
}

/// An entry of `publishes` with a `to` lets the files of its `to` name its path, and no other file outside the unit.
///
/// Scenario: the units of `shop/*` read each other and publish `api` to `../billing` alone; `billing/ledger.py` and `store/shelf.py` each import `sales/api/quote.py`, new on the head.
///
/// Expected behavior:
/// - `sales/publishes` is broken by one new breach, of `store/shelf.py`;
/// - no finding of the declarations is told, the entry being used.
#[test]
fn an_entry_with_a_to_lets_its_consumers_name_its_path_and_no_other_file() {
    let ledger = ("shop/billing/ledger.py", "import shop.sales.api.quote\n");
    let shelf = ("shop/store/shelf.py", "import shop.sales.api.quote\n");
    let base = shop(&[]);
    let head = shop(&[ledger, shelf]);

    let judged = judged(&asked((&base, &head), declaring(vec![published(3)]))).unwrap();

    let breaches: Vec<(&str, &str)> = judged
        .new
        .iter()
        .map(|finding| (finding.code.as_str(), finding.span.0.as_str()))
        .collect();
    assert_eq!(breaches, [("sales/publishes", "shop/store/shelf.py")]);
    assert!(judged.declarations.is_empty(), "{:?}", judged.declarations);
}

/// An entry of `publishes` with a `to` through which no file of its `to` names its path is told as `unused`, and refuses nothing.
///
/// Scenario: the units of `shop/*` read each other and publish `api` to `../billing` alone, and no file imports `sales/api/quote.py`.
///
/// Expected behavior:
/// - the findings of the declarations hold one, `api` unused, at the line of the `[[units]]`, which refuses nothing;
/// - the check refuses nothing, no rule being broken.
#[test]
fn an_entry_with_a_to_that_no_consumer_uses_is_told_and_refuses_nothing() {
    let files = shop(&[("shop/billing/ledger.py", "x = 1\n")]);

    let judged = judged(&asked((&files, &files), declaring(vec![published(3)]))).unwrap();

    let found: Vec<(&str, u32, &Wrong, bool)> = judged
        .declarations
        .iter()
        .map(|found| {
            let refuses = found.what.refuses();
            (found.code.as_str(), found.place.line, &found.what, refuses)
        })
        .collect();
    let unused = Wrong::Unused("api".to_owned());
    assert_eq!(found, [("shop/*", 3, &unused, false)]);
    assert!(!judged.refuses);
}

/// A grant whose every pair, in each unit where it takes one out of its rule, another rule forbids is told as `overridden`, and refuses nothing; one that another rule forbids in some units alone is no finding.
///
/// Scenario: the units of `shop/*` stand on the levels `sales` over `billing`, and read `..` and `../sales`: for `billing`, `../sales` names the unit above it, which its level forbids it, and `..` names `sales` alone too; for `sales`, `../sales` names nothing outside it, and `..` names `billing`, below it. No file imports another.
///
/// Expected behavior:
/// - the findings of the declarations hold one, `reads` of `../sales` overridden by `billing/levels`, which refuses nothing;
/// - `..`, overridden for `billing` and not for `sales`, is no finding;
/// - the check refuses nothing.
#[test]
fn a_grant_that_another_rule_wholly_forbids_is_overridden_and_refuses_nothing() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/order.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/ledger.py", "x = 1\n"),
    ];
    let units = rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("levels", 3, &["sales", "billing"]),
            texts("reads", 4, &["..", "../sales"]),
        ],
    );

    let judged = judged(&asked((&files, &files), declaring(vec![units]))).unwrap();

    let found: Vec<(&str, &Wrong, bool)> = judged
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), &found.what, found.what.refuses()))
        .collect();
    let overridden = Wrong::Overridden(
        ("reads", "../sales".to_owned()),
        "billing/levels".to_owned(),
    );
    assert_eq!(found, [("shop/*", &overridden, false)]);
    assert!(!judged.refuses);
}
