// SPDX-License-Identifier: MIT OR Apache-2.0
//! Local files judged by a check: an `ordy.toml` in a unit's folder adds its grants to the unit's and its rules `<unit>/<id>`, each speaking of pairs with an end in the unit; a grant that an ancestor's constraint wins over is told `overridden` and stops nothing; a local file in no unit's folder, a text of it outside its unit and a `[tool.ordy]` beneath the top are told; and a local file's fault refuses the check at its line (section 15 of `docs/spec/rules.md`, section 8 of `docs/spec/documents.md`).

use declarations::{Entry, Table, Value};
use ports::MemoryProjects;
use rules::Place;

use super::super::declared::{OWN, declaring, rule, set, text};
use super::super::{engine, history, judged};
use super::texts;
use crate::check::{Judged, Unjudged, Verdict, Wrong};

/// A local file: its path, its bytes, which tell it apart, and its
/// document.
type Local = (&'static str, &'static str, Table);

/// Returns the check of a codebase whose head and base both hold `files`,
/// the root `ordy.toml` of the document `root`, and `locals`.
pub(super) fn checked(
    files: &[(&'static str, &'static str)],
    root: Table,
    locals: &[Local],
) -> Result<Judged, Unjudged> {
    let mut all: Vec<(&str, &str)> = files.to_vec();
    all.push(("ordy.toml", OWN));
    let mut projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], Ok(Some(root)));
    for (path, bytes, document) in locals {
        all.push((path, bytes));
        projects = projects.with_document(bytes.as_bytes(), &[], Ok(Some(document.clone())));
    }
    judged(&engine(&all, history(&all, &all), projects))
}

/// Returns a local file's top that holds `entries`.
fn top(entries: Vec<Entry>) -> Table {
    Table { line: 1, entries }
}

/// The files of `shop`'s units: `sales`, `billing` and `store`, each of one
/// module, and `shop/kernel.py`; `billing/ledger.py` imports `importer`.
pub(super) fn shop(importer: &'static str) -> Vec<(&'static str, &'static str)> {
    vec![
        ("shop/__init__.py", ""),
        ("shop/kernel.py", "x = 1\n"),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/order.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/ledger.py", importer),
        ("shop/store/__init__.py", ""),
        ("shop/store/shelf.py", "x = 1\n"),
    ]
}

/// The closed units of `shop/*`, on the levels `sales` over `billing`, as
/// the root declares them.
fn levelled() -> Table {
    declaring(vec![rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("levels", 3, &["sales", "billing", "store"]),
        ],
    )])
}

/// Returns the findings of the declarations of `judged`, each by its code,
/// file, line and what it says, and whether it refuses.
pub(super) fn told(judged: &Judged) -> Vec<(String, String, u32, Wrong, bool)> {
    let found = judged.declarations.iter().map(|found| {
        let place = &found.place;
        let refuses = found.what.refuses();
        (
            found.code.clone(),
            place.file.clone(),
            place.line,
            found.what.clone(),
            refuses,
        )
    });
    found.collect()
}

/// A local `reads` past the map is told `overridden`, of its unit's rule at the local file's line, and stops nothing: the level wins, and the grant takes its pairs out of the unit's closure alone.
///
/// Scenario: the closed units of `shop/*` stand on the levels `sales` over `billing` over `store`; `billing`'s local file `shop/billing/ordy.toml` reads `../sales` at its line 2, and `billing/ledger.py` imports `shop.sales.order`.
///
/// Expected behavior:
/// - one finding of the declarations: of `billing/reads`, at `shop/billing/ordy.toml` line 2, the `reads` entry `//shop/sales` overridden by `billing/levels`, which refuses nothing;
/// - `billing/reads` is kept, the grant taking the pair out of it, and `billing/levels` is broken by the import, new;
/// - the finding relates the rule that overrides the grant, `billing/levels`, at the root's line 1, where its `[[units]]` stands;
/// - the check's local files name `shop/billing/ordy.toml`, of the unit `billing`, with one grant and no rule.
#[test]
fn a_local_reads_past_the_map_is_overridden_and_stops_nothing() {
    let files = shop("import shop.sales.order\n");
    let local = top(vec![texts("reads", 2, &["../sales"])]);

    let judged = checked(
        &files,
        levelled(),
        &[("shop/billing/ordy.toml", "# billing\n", local)],
    )
    .unwrap();

    let overridden = Wrong::Overridden(
        ("reads", "//shop/sales".to_owned()),
        None,
        "billing/levels".to_owned(),
    );
    let file = "shop/billing/ordy.toml".to_owned();
    assert_eq!(
        told(&judged),
        [(
            "billing/reads".to_owned(),
            file.clone(),
            2,
            overridden,
            false
        )]
    );
    let verdict = |id: &str| {
        let rule = judged.rules.iter().find(|rule| rule.id == id);
        rule.and_then(|rule| rule.verdict)
    };
    assert_eq!(verdict("billing/reads"), Some(Verdict::Kept));
    assert_eq!(verdict("billing/levels"), Some(Verdict::Broken));
    let local = judged.local_files.iter().map(|local| {
        (
            &local.file,
            local.units.as_slice(),
            local.rules.len(),
            local.grants,
        )
    });
    let units = ["billing".to_owned()];
    assert_eq!(local.collect::<Vec<_>>(), [(&file, units.as_slice(), 0, 1)]);
    let related: Vec<_> = judged
        .declarations
        .iter()
        .flat_map(|found| &found.related)
        .collect();
    let levels = Place {
        file: "ordy.toml".to_owned(),
        line: 1,
    };
    assert_eq!(related, [&("billing/levels".to_owned(), levels)]);
}

/// A constraint of a local file beneath a grant's file overrides it not: a unit tightens its own subtree, and a grant is overridden by a constraint of its own file or of an ancestor's alone.
///
/// Scenario: the root declares the closed unit `shop/billing`, which reads `../store`; `billing`'s local file forbids `.` to name `../store`.
///
/// Expected behavior:
/// - no finding of the declarations: the local forbid stands beneath the root, whose grant it wins over without overriding it;
/// - `billing/names-no-store`, declared by the local file, is broken by `billing/ledger.py`'s import, and `billing/reads` is kept.
#[test]
fn a_constraint_beneath_a_grant_wins_without_overriding_it() {
    let files = shop("import shop.store.shelf\n");
    let root = declaring(vec![rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/billing"),
            texts("reads", 3, &["../store"]),
        ],
    )]);
    let forbid = rule(
        "forbid",
        1,
        vec![
            text("id", 2, "names-no-store"),
            text("from", 3, "."),
            text("to", 4, "../store"),
            set("direct", 5),
        ],
    );
    let local = declaring(vec![forbid]);

    let judged = checked(
        &files,
        root,
        &[("shop/billing/ordy.toml", "# billing forbids\n", local)],
    )
    .unwrap();

    assert_eq!(told(&judged), []);
    let verdict = |id: &str| {
        let rule = judged.rules.iter().find(|rule| rule.id == id);
        rule.and_then(|rule| rule.verdict)
    };
    assert_eq!(verdict("billing/names-no-store"), Some(Verdict::Broken));
    assert_eq!(verdict("billing/reads"), Some(Verdict::Kept));
    let place = judged
        .rules
        .iter()
        .find(|rule| rule.id == "billing/names-no-store");
    let place = place
        .and_then(|rule| rule.place.clone())
        .map(|place| (place.file, place.line));
    assert_eq!(place, Some(("shop/billing/ordy.toml".to_owned(), 1)));
}

/// A local file's text of `publishes` that names only files of another unit is told `outside` and grants nothing; a local file in a folder that is no unit is told `not_a_unit`; and a `[tool.ordy]` of a `pyproject.toml` beneath the top is told `beneath_the_top`; each refuses.
///
/// Scenario: the closed units of `shop/*` read `..`; `billing`'s local file publishes `../sales/order.py`, at its line 2; `shop/ordy.toml` stands in `shop`, which no match names; and `shop/store/pyproject.toml` holds a `[tool.ordy]` at its line 3.
///
/// Expected behavior:
/// - three findings of the declarations, each refusing: `outside`, of `//shop/billing`, at the local file's line 2, naming `//shop/sales/order.py` and the unit `billing`; `not_a_unit`, of `//shop`, at `shop/ordy.toml` line 1; and `beneath_the_top`, of `//shop/store`, at `shop/store/pyproject.toml` line 3;
/// - the check refuses the change.
#[test]
fn a_text_outside_its_unit_a_file_in_no_unit_and_a_table_beneath_the_top_are_told() {
    let mut files = shop("x = 1\n");
    files.push(("shop/store/pyproject.toml", "[tool.ordy]\n"));
    let root = declaring(vec![rule(
        "units",
        1,
        vec![text("match", 2, "shop/*"), texts("reads", 3, &[".."])],
    )]);
    let billing = top(vec![texts("publishes", 2, &["../sales/order.py"])]);
    let nowhere = top(vec![texts("reads", 1, &["kernel.py"])]);
    let mut all: Vec<(&str, &str)> = files.clone();
    all.extend([
        ("ordy.toml", OWN),
        ("shop/billing/ordy.toml", "# billing\n"),
        ("shop/ordy.toml", "# shop\n"),
    ]);
    let tool = Table {
        line: 3,
        entries: Vec::new(),
    };
    let projects = MemoryProjects::new()
        .with_document(OWN.as_bytes(), &[], Ok(Some(root)))
        .with_document(b"# billing\n", &[], Ok(Some(billing)))
        .with_document(b"# shop\n", &[], Ok(Some(nowhere)))
        .with_document(b"[tool.ordy]\n", &["tool", "ordy"], Ok(Some(tool)));

    let judged = judged(&engine(&all, history(&all, &all), projects)).unwrap();

    let mut found = told(&judged);
    found.sort_by(|one, other| (&one.1, one.2).cmp(&(&other.1, other.2)));
    let outside = Wrong::Outside(
        Some("//shop/sales/order.py".to_owned()),
        "billing".to_owned(),
    );
    assert_eq!(
        found,
        [
            (
                "//shop/billing".to_owned(),
                "shop/billing/ordy.toml".to_owned(),
                2,
                outside,
                true
            ),
            (
                "//shop".to_owned(),
                "shop/ordy.toml".to_owned(),
                1,
                Wrong::NotAUnit("//shop".to_owned()),
                true
            ),
            (
                "//shop/store".to_owned(),
                "shop/store/pyproject.toml".to_owned(),
                3,
                Wrong::BeneathTheTop("//shop/store/pyproject.toml".to_owned()),
                true
            ),
        ]
    );
    assert!(judged.refuses);
}

/// A local file's rule whose id its unit's template gives a rule of too is refused, naming both places; a local file's unknown key is refused by its path at its line, with the nearest; and a key that stands in the root alone is refused at its line.
///
/// Scenario: the units of `shop/*` apply a template that gives `apart`; `billing`'s local file declares `apart` too. Then a local file that holds `reeds`, one whose entry of `publishes` holds `tp`, and one that holds `decline`.
///
/// Expected behavior:
/// - the first is refused `invalid_configuration` at `shop/billing/ordy.toml` line 1, naming `billing/apart`, the root's line 3 and the local file's line 1;
/// - the second `unknown_key` of `reeds` at the local file's line 2, nearest `reads`, and a misspelled key of an entry of `publishes` by its path, `publishes.tp`, nearest `publishes.to`;
/// - the third `invalid_configuration` at the local file's line 2.
#[test]
fn a_local_file_s_fault_refuses_the_check_at_its_line() {
    let files = shop("x = 1\n");
    let given = Table {
        line: 3,
        entries: vec![
            text("id", 4, "apart"),
            text("from", 5, "."),
            text("to", 6, "../store"),
        ],
    };
    let template = Table {
        line: 2,
        entries: vec![Entry {
            key: "forbid".to_owned(),
            line: 3,
            value: Value::List(vec![(3, Value::Table(given))]),
        }],
    };
    let templates = Entry {
        key: "templates".to_owned(),
        line: 2,
        value: Value::Table(Table {
            line: 2,
            entries: vec![Entry {
                key: "context".to_owned(),
                line: 2,
                value: Value::Table(template),
            }],
        }),
    };
    let mut root = declaring(vec![rule(
        "units",
        7,
        vec![text("match", 8, "shop/*"), text("template", 9, "context")],
    )]);
    root.entries.push(templates);
    let apart = declaring(vec![rule(
        "forbid",
        1,
        vec![
            text("id", 2, "apart"),
            text("from", 3, "."),
            text("to", 4, "../sales"),
        ],
    )]);

    let entry = Table {
        line: 2,
        entries: vec![text("path", 2, "ledger.py"), texts("tp", 2, &["../sales"])],
    };
    let publishes = Entry {
        key: "publishes".to_owned(),
        line: 2,
        value: Value::List(vec![(2, Value::Table(entry))]),
    };
    let misspelled = checked(
        &files,
        levelled(),
        &[("shop/billing/ordy.toml", "# tp\n", top(vec![publishes]))],
    );
    let twice = checked(
        &files,
        root,
        &[("shop/billing/ordy.toml", "# twice\n", apart)],
    );
    let unknown = checked(
        &files,
        levelled(),
        &[(
            "shop/billing/ordy.toml",
            "# reeds\n",
            top(vec![texts("reeds", 2, &[".."])]),
        )],
    );
    let alone = checked(
        &files,
        levelled(),
        &[(
            "shop/billing/ordy.toml",
            "# decline\n",
            top(vec![texts("decline", 2, &["ordy/no-cycle-at-import"])]),
        )],
    );

    let Err(Unjudged::InvalidConfiguration { file, line, why }) = twice else {
        panic!("{twice:?}");
    };
    assert_eq!((file.as_str(), line), ("shop/billing/ordy.toml", Some(1)));
    let why = why.to_string();
    assert!(
        why.contains("billing/apart")
            && why.contains("line 3")
            && why.contains("line 1 of `shop/billing/ordy.toml`"),
        "{why}"
    );
    let Err(Unjudged::UnknownKey {
        file,
        key,
        nearest,
        line,
    }) = unknown
    else {
        panic!("{unknown:?}");
    };
    assert_eq!(
        (file.as_str(), key.as_str(), nearest.as_str(), line),
        ("shop/billing/ordy.toml", "reeds", "reads", 2)
    );
    let Err(Unjudged::UnknownKey { key, nearest, .. }) = misspelled else {
        panic!("{misspelled:?}");
    };
    assert_eq!(
        (key.as_str(), nearest.as_str()),
        ("publishes.tp", "publishes.to")
    );
    let Err(Unjudged::InvalidConfiguration { file, line, why }) = alone else {
        panic!("{alone:?}");
    };
    assert_eq!((file.as_str(), line), ("shop/billing/ordy.toml", Some(2)));
    assert!(
        why.to_string()
            .contains("`decline` stands in the configuration at the codebase's top alone"),
        "{why}"
    );
}

/// Each key that stands in the root alone is refused in a local file at its line, never read as a key that no table holds (8.3 of `docs/spec/documents.md`).
///
/// Scenario: on the shop of the levelled units, `billing`'s local file holds, at its line 2, `decline`, then `units`, then `templates`, then `impact`, each alone.
///
/// Expected behavior:
/// - each is refused `invalid_configuration` at `shop/billing/ordy.toml` line 2.
#[test]
fn each_key_of_the_root_alone_is_refused_in_a_local_file() {
    let files = shop("x = 1\n");
    let empty = || {
        Value::Table(Table {
            line: 2,
            entries: Vec::new(),
        })
    };
    let alone = [
        (
            "decline",
            Value::List(vec![(2, Value::Text("ordy/no-cycle-at-import".to_owned()))]),
        ),
        ("units", Value::List(Vec::new())),
        ("templates", empty()),
        ("impact", empty()),
    ];

    for (key, value) in alone {
        let entry = Entry {
            key: key.to_owned(),
            line: 2,
            value,
        };
        let refused = checked(
            &files,
            levelled(),
            &[("shop/billing/ordy.toml", "# alone\n", top(vec![entry]))],
        );

        let Err(Unjudged::InvalidConfiguration { file, line, .. }) = refused else {
            panic!("{key}: {refused:?}");
        };
        assert_eq!(
            (file.as_str(), line),
            ("shop/billing/ordy.toml", Some(2)),
            "{key}"
        );
    }
}
