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
