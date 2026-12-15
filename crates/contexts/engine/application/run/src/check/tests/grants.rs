// SPDX-License-Identifier: MIT OR Apache-2.0
//! The grants of units, judged by a check: an entry of `publishes` with a `to`, which lets its consumers alone through, `unused` where none uses it, and a grant `overridden` where another rule forbids every pair that it takes (13.5, 13.12 and 13.13 of `docs/spec/rules.md`).

use declarations::{Entry, Table, Value};

use super::declared::{asked, declaring, rule, text};
use super::judged;
use super::units::texts;
use crate::check::Wrong;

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
/// - the findings of the declarations hold one, of the rule `sales/publishes`, whose unit alone holds an `api`: `//shop/*/api`, the entry's path from the top, given to `//shop/billing`, unused, at the line of the entry, 6, which refuses nothing;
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
    let unused = Wrong::Unused {
        path: "//shop/*/api".to_owned(),
        to: "//shop/billing".to_owned(),
    };
    assert_eq!(found, [("sales/publishes", 6, &unused, false)]);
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
        None,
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
        None,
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
        let found = found.filter(|found| matches!(found.what, Wrong::Unused { .. }));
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

/// An entry of `publishes` whose path holds an external package is used only where a file of its `to` names a file of the path: importing the package alone uses nothing.
///
/// Scenario: the closed units `a` and `b` of `shop/*` read each other's `api.py` and publish `api.py`, and, in an entry with a `to`, `core.py` with `ext:requests` to `../b`; `a/core.py` and `b/core.py` import `requests`, and `b/core.py` imports `a`'s `api`, which names no file of `a`'s path `core.py`.
///
/// Expected behavior:
/// - the findings of the declarations hold one `unused`, of `a/publishes`, whose `to`'s files import `requests` alone; `b`'s grant, to itself, takes no pair.
#[test]
fn an_entry_whose_to_imports_only_its_paths_package_is_unused() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/a/__init__.py", ""),
        ("shop/a/api.py", "x = 1\n"),
        ("shop/a/core.py", "import requests\n"),
        ("shop/b/__init__.py", ""),
        ("shop/b/api.py", "x = 1\n"),
        (
            "shop/b/core.py",
            "import requests\nfrom shop.a import api\n",
        ),
    ];
    let publishes = Entry {
        key: "publishes".to_owned(),
        line: 4,
        value: Value::List(vec![
            (4, Value::Text("api.py".to_owned())),
            published_to(5, "core.py union ext:requests", &["../b"]),
        ]),
    };
    let units = rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("reads", 3, &["../*/api.py"]),
            publishes,
        ],
    );

    let judged = judged(&asked((&files, &files), declaring(vec![units]))).unwrap();

    let unused: Vec<&str> = judged
        .declarations
        .iter()
        .filter(|found| matches!(found.what, Wrong::Unused { .. }))
        .map(|found| found.code.as_str())
        .collect();
    assert_eq!(unused, ["a/publishes"]);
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
        Some("//shop/billing".to_owned()),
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
