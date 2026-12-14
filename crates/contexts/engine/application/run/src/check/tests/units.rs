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
/// - the findings of the declarations hold one, `unit:ghost` matching nothing, about the table `//shop/*`, at the line of the `[[units]]`, and the check refuses;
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
    assert_eq!(found, [("//shop/*", 1, &ghost)]);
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
/// - the findings of the declarations hold one, of the rule `sales/publishes`, whose unit alone holds an `api`: `//shop/*/api`, the entry's path from the top, unused, at the line of the `[[units]]`, which refuses nothing;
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
    let unused = Wrong::Unused("//shop/*/api".to_owned());
    assert_eq!(found, [("sales/publishes", 3, &unused, false)]);
    assert!(!judged.refuses);
}

/// Returns the judgment of the units of `shop/*`, `sales` over `billing` on their levels, each reading `..` and `../sales`, on the head of `files`, no file of which imports another.
fn levelled_reads(files: &[(&'static str, &'static str)]) -> Vec<(String, Wrong, bool)> {
    let units = rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("levels", 3, &["sales", "billing"]),
            texts("reads", 4, &["..", "../sales"]),
        ],
    );
    let judged = judged(&asked((files, files), declaring(vec![units]))).unwrap();
    assert!(!judged.refuses);
    judged
        .declarations
        .iter()
        .map(|found| (found.code.clone(), found.what.clone(), found.what.refuses()))
        .collect()
}

/// The files of `shop`'s two units, `sales` and `billing`, beside `shop/__init__.py`.
const LEVELLED: [(&str, &str); 5] = [
    ("shop/__init__.py", ""),
    ("shop/sales/__init__.py", ""),
    ("shop/sales/order.py", "x = 1\n"),
    ("shop/billing/__init__.py", ""),
    ("shop/billing/ledger.py", "x = 1\n"),
];

/// A grant whose every pair, in each unit where it takes one out of its rule, another rule forbids is told as `overridden`, of its unit's rule, and refuses nothing; a grant that takes no pair is no finding, and one that a rule forbids in part is none either.
///
/// Scenario: the units of `shop/*` stand on the levels `sales` over `billing`, and read `..` and `../sales`. For `billing`, `../sales` names the unit above it, which its level forbids it; for `sales`, it names nothing outside it, so takes no pair. `..` names, beside the other unit, `shop/__init__.py`, which no rule forbids either unit. No file imports another.
///
/// Expected behavior:
/// - the findings of the declarations hold one, of the rule `billing/reads`: its `reads` of `//shop/sales` overridden by `billing/levels`, which refuses nothing; `sales`, whose grant takes no pair, has none;
/// - `..` is no finding, in neither unit wholly forbidden;
/// - the check refuses nothing.
#[test]
fn a_grant_that_another_rule_wholly_forbids_is_overridden_and_refuses_nothing() {
    let found = levelled_reads(&LEVELLED);

    let overridden = Wrong::Overridden(
        ("reads", "//shop/sales".to_owned()),
        "billing/levels".to_owned(),
    );
    assert_eq!(found, [("billing/reads".to_owned(), overridden, false)]);
}

/// A grant is weighed within the files that its rule judges: a unit's test file, which no closure judges, leaves a grant overridden as it was.
///
/// Scenario: as in `a_grant_that_another_rule_wholly_forbids_is_overridden_and_refuses_nothing`, and `billing` holds the test file `shop/billing/test_ledger.py`.
///
/// Expected behavior:
/// - `billing/reads`'s `//shop/sales` is overridden by `billing/levels` all the same, and nothing else is found.
#[test]
fn a_test_file_of_a_unit_leaves_its_grant_overridden() {
    let files = [
        LEVELLED.as_slice(),
        &[("shop/billing/test_ledger.py", "x = 1\n")],
    ]
    .concat();

    let found = levelled_reads(&files);

    let overridden = Wrong::Overridden(
        ("reads", "//shop/sales".to_owned()),
        "billing/levels".to_owned(),
    );
    assert_eq!(found, [("billing/reads".to_owned(), overridden, false)]);
}

/// A rule that grants some of the pairs that a grant takes overrides it not: a unit's `reads` of another unit stands where that unit publishes to it.
///
/// Scenario: the closed units of `shop/*`, `a` and `b`: `a` reads `../b`, and `b` publishes its module `api.py` to `../a`; `a/use.py` imports it.
///
/// Expected behavior:
/// - no finding of the declarations: `b/publishes` forbids `a` every file of `b` but its `api`, which it grants `a`, so it forbids not every pair of `a`'s grant, and the entry with a `to` is used;
/// - no rule is broken.
#[test]
fn a_rule_that_grants_some_pairs_of_a_grant_does_not_override_it() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/a/__init__.py", ""),
        ("shop/a/use.py", "import shop.b.api\n"),
        ("shop/b/__init__.py", ""),
        ("shop/b/api.py", "x = 1\n"),
    ];
    let publishes = Entry {
        key: "publishes".to_owned(),
        line: 4,
        value: Value::List(vec![published_to(4, "api.py", &["../a"])]),
    };
    let units = rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("reads", 3, &["../b"]),
            publishes,
        ],
    );

    let judged = judged(&asked((&files, &files), declaring(vec![units]))).unwrap();

    assert_eq!(judged.declarations, []);
    assert!(judged.new.is_empty(), "{:?}", judged.new);
}

/// A base's file is carried into the head's units by its pair where it has one, and placed by its path where the head has no file paired with it, as units are declared by paths.
///
/// Scenario: `shop/*` stands on the levels `billing` over `sales`, open; on the base, `shop/sales/old.py` imports `shop.billing.ledger`, a breach of `sales/levels`. One head deletes `old.py`; another moves it, its bytes the same, to `shop/billing/old.py`.
///
/// Expected behavior:
/// - where it is deleted, the base's breach of `sales/levels` by `shop/sales/old.py` is paid, the file being placed in `sales` by its path;
/// - where it is moved, nothing is paid: the file is carried into `billing` by its pair, where it breaks no rule.
#[test]
fn a_base_file_is_carried_by_its_pair_and_placed_by_its_path_where_it_has_none() {
    let base: [(&str, &str); 5] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/old.py", "import shop.billing.ledger\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/ledger.py", "x = 1\n"),
    ];
    let deleted = [base[0], base[1], base[3], base[4]];
    let moved = [
        base[0],
        base[1],
        ("shop/billing/old.py", base[2].1),
        base[3],
        base[4],
    ];
    let units = || {
        let entries = vec![
            text("match", 2, "shop/*"),
            texts("levels", 3, &["billing", "sales"]),
            set("open", 4),
        ];
        declaring(vec![rule("units", 1, entries)])
    };

    let paid = |head: &[(&'static str, &'static str)]| -> Vec<(String, [String; 2])> {
        let judged = judged(&asked((&base, head), units())).unwrap();
        let paid = judged.paid.iter();
        paid.map(|paid| (paid.code.clone(), paid.fingerprint.clone()))
            .collect()
    };

    let reached = ["shop/sales/old.py", "shop/billing/__init__.py"].map(str::to_owned);
    let ledger = ["shop/sales/old.py", "shop/billing/ledger.py"].map(str::to_owned);
    assert_eq!(
        paid(&deleted),
        [
            ("sales/levels".to_owned(), reached),
            ("sales/levels".to_owned(), ledger)
        ]
    );
    assert_eq!(paid(&moved), []);
}

/// A finding that a unit is not exhaustive carries its declaration's own `why.exhaustive` and `fix.exhaustive`.
///
/// Scenario: `shop/*` is exhaustive with the layer `domain`, open, and says `why.exhaustive` and `fix.exhaustive`; `shop/sales/extra.py` is on no layer.
///
/// Expected behavior:
/// - the one finding of the declarations is `//shop/sales/extra.py`, not exhaustive, with the declared why and fix.
#[test]
fn a_unit_that_is_not_exhaustive_is_told_with_its_declared_words() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/domain/__init__.py", ""),
        ("shop/sales/extra.py", "x = 1\n"),
    ];
    let words = |key: &str, line, said: &str| Entry {
        key: key.to_owned(),
        line,
        value: Value::Table(Table {
            line,
            entries: vec![text("exhaustive", line, said)],
        }),
    };
    let entries = vec![
        text("match", 2, "shop/*"),
        texts("layers", 3, &["domain"]),
        set("exhaustive", 4),
        set("open", 5),
        words("why", 6, "Every module has its layer."),
        words("fix", 7, "Move it into a layer."),
    ];

    let judged = judged(&asked(
        (&files, &files),
        declaring(vec![rule("units", 1, entries)]),
    ))
    .unwrap();

    let found: Vec<&Wrong> = judged
        .declarations
        .iter()
        .map(|found| &found.what)
        .collect();
    let extra = Wrong::NotExhaustive {
        child: "//shop/sales/extra.py".to_owned(),
        why: Some("Every module has its layer.".to_owned()),
        fix: Some("Move it into a layer.".to_owned()),
    };
    assert_eq!(found, [&extra]);
}

/// A grant that takes no pair is no finding of `unused`, and each entry of `publishes` is weighed on its own, though two write the same path.
///
/// Scenario: the closed units of `shop/*`: `sales` and `billing` each hold an `api`, published to `../billing`, which no file imports, so that `billing`'s grant, to itself, takes no pair. Then the closed units `a`, `b` and `x`: `x` publishes its `api` to `../a` and, in a second entry, to `../b`; `a/use.py` imports `x/api`, `b` imports nothing.
///
/// Expected behavior:
/// - the first tells `unused` of `sales/publishes` alone;
/// - the second tells `unused` of `x/publishes` once, for the second entry, the first being used.
#[test]
fn a_grant_that_takes_no_pair_is_never_unused_and_each_entry_is_weighed_alone() {
    let both = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/api/__init__.py", ""),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/api/__init__.py", ""),
    ];
    let twice = [
        ("shop/__init__.py", ""),
        ("shop/a/__init__.py", ""),
        ("shop/a/use.py", "import shop.x.api\n"),
        ("shop/b/__init__.py", ""),
        ("shop/x/__init__.py", ""),
        ("shop/x/api/__init__.py", ""),
    ];
    let unused = |files: &[(&'static str, &'static str)], entries: Vec<(u32, Value)>| {
        let publishes = Entry {
            key: "publishes".to_owned(),
            line: 3,
            value: Value::List(entries),
        };
        let reads = texts("reads", 4, &[".."]);
        let units = rule(
            "units",
            1,
            vec![text("match", 2, "shop/*"), publishes, reads],
        );
        let judged = judged(&asked((files, files), declaring(vec![units]))).unwrap();
        let found = judged.declarations.iter();
        let found = found.filter(|found| matches!(found.what, Wrong::Unused(_)));
        found.map(|found| found.code.clone()).collect::<Vec<_>>()
    };

    let of_both = unused(&both, vec![published_to(3, "api", &["../billing"])]);
    let of_twice = unused(
        &twice,
        vec![
            published_to(3, "api", &["../a"]),
            published_to(3, "api", &["../b"]),
        ],
    );

    assert_eq!(of_both, ["sales/publishes"]);
    assert_eq!(of_twice, ["x/publishes"]);
}

/// A grant's published side is read within the files that its rule judges: a test file in a published `api`, which no closure judges, leaves the grant overridden.
///
/// Scenario: `shop/*` stands on the levels `sales` over `billing`; `sales` publishes its `api` to `../billing`, which `billing/levels` forbids, and its `api` holds the test file `test_api.py`.
///
/// Expected behavior:
/// - `sales/publishes`'s `//shop/*/api` is overridden by `billing/levels`.
#[test]
fn a_test_file_in_a_published_path_leaves_its_grant_overridden() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/api/__init__.py", ""),
        ("shop/sales/api/test_api.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
    ];
    let publishes = Entry {
        key: "publishes".to_owned(),
        line: 4,
        value: Value::List(vec![published_to(4, "api", &["../billing"])]),
    };
    let entries = vec![
        text("match", 2, "shop/*"),
        texts("levels", 3, &["sales", "billing"]),
        publishes,
    ];

    let judged = judged(&asked(
        (&files, &files),
        declaring(vec![rule("units", 1, entries)]),
    ))
    .unwrap();

    let overridden = Wrong::Overridden(
        ("publishes", "//shop/*/api".to_owned()),
        "billing/levels".to_owned(),
    );
    let found: Vec<(&str, &Wrong)> = judged
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), &found.what))
        .collect();
    assert!(
        found.contains(&("sales/publishes", &overridden)),
        "{found:?}"
    );
}

/// Of the chains of one length between two units, a breach of an acyclic rule of units is proved by the first in the order of its route's paths, whatever file of the other unit it reaches.
///
/// Scenario: the open units `a` and `b` of `shop/*`, namespace packages: `a/a1.py` imports `b/b2.py`, `a/a2.py` imports `b/b1.py`, and `b/b1.py` imports `a/a1.py`; the acyclic rule `apart` holds the two.
///
/// Expected behavior:
/// - `apart` is broken by the pair, whose chain there is `a/a1.py` to `b/b2.py`, the first of the two chains of one hop, then back from `b/b1.py` to `a/a1.py`.
#[test]
fn a_units_cycle_is_proved_by_the_first_chain_of_its_length() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/a/a1.py", "import shop.b.b2\n"),
        ("shop/a/a2.py", "import shop.b.b1\n"),
        ("shop/b/b1.py", "import shop.a.a1\n"),
        ("shop/b/b2.py", "x = 1\n"),
    ];
    let units = rule("units", 1, vec![text("match", 2, "shop/*"), set("open", 3)]);
    let apart = rule(
        "acyclic",
        5,
        vec![
            text("id", 6, "apart"),
            text("members", 7, "unit:a union unit:b"),
        ],
    );

    let judged = judged(&asked((&[], &files), declaring(vec![units, apart]))).unwrap();

    let chains: Vec<Vec<(&str, &str)>> = judged
        .new
        .iter()
        .filter(|finding| finding.code == "apart")
        .map(|finding| {
            let hops = finding.chain.iter();
            hops.map(|hop| (hop.file.as_str(), hop.imports.as_str()))
                .collect()
        })
        .collect();
    assert_eq!(
        chains,
        [vec![
            ("shop/a/a1.py", "shop/b/b2.py"),
            ("shop/b/b1.py", "shop/a/a1.py")
        ]]
    );
}
