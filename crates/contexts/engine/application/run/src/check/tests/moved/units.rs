// SPDX-License-Identifier: MIT OR Apache-2.0
//! A unit renamed with a rule of its own, from its local file or from a template: the rule's `.` names the unit's folder on the head, and on the base the files that the moves carry there (7.1 of `docs/spec/rules.md`, sections 14 and 15 there); and a unit renamed whose empty `__init__.py` its cycle passes, held by the unit across the move (7.11 and 13.1 there).

use declarations::{Entry, Table, Value};
use ports::MemoryProjects;

use super::super::declared::{OWN, declaring, rule, set, text};
use super::super::{engine, history, judged};
use crate::check::{Judged, Verdict};

/// The bytes of the unit's local file, which tell its document from the root's.
const LOCAL: &str = "# the unit's rules\n";

/// A base whose unit `app/p` imports `lib.api`, and so loads it and `lib/__init__.py`.
const BASE: [(&str, &str); 5] = [
    ("app/__init__.py", ""),
    ("app/p/__init__.py", ""),
    ("app/p/a.py", "import lib.api\n"),
    ("lib/__init__.py", ""),
    ("lib/api.py", "x = 1\n"),
];

/// The head: `app/p` renamed `app/q`, each file of the same bytes.
const HEAD: [(&str, &str); 5] = [
    ("app/__init__.py", ""),
    ("app/q/__init__.py", ""),
    ("app/q/a.py", "import lib.api\n"),
    ("lib/__init__.py", ""),
    ("lib/api.py", "x = 1\n"),
];

/// The forbid `no-lib` of the unit's files loading `lib`.
fn no_lib(line: u32) -> Table {
    Table {
        line,
        entries: vec![
            text("id", line + 1, "no-lib"),
            text("from", line + 2, "."),
            text("to", line + 3, "//lib"),
        ],
    }
}

/// Returns the verdict of the rule `id` in `judged`, its certain breaches new, owed and paid, and whether the check refuses the change.
fn counted(judged: &Judged, id: &str) -> (Option<Verdict>, [usize; 3], bool) {
    let rule = judged.rules.iter().find(|rule| rule.id == id).unwrap();
    let counts = [rule.new.certain, rule.owed.certain, rule.paid.certain];
    (rule.verdict, counts, judged.refuses)
}

/// A unit renamed with the forbid of its own local file keeps its debt owed.
///
/// Scenario: `app/*` are units; `app/p/ordy.toml` forbids the unit's files to load `lib`, and the change renames `app/p` to `app/q`, the local file with it.
///
/// Expected behavior:
/// - `q/no-lib` is broken by two breaches, `a.py`'s of `lib/api.py` and `lib/__init__.py`, owed and none new or paid, and the check refuses nothing.
#[test]
fn a_unit_renamed_with_its_local_file_keeps_its_rule_s_debt_owed() {
    let root = declaring(vec![rule("units", 1, vec![text("match", 2, "app/*")])]);
    let local = Table {
        line: 1,
        entries: vec![Entry {
            key: "forbid".to_owned(),
            line: 1,
            value: Value::List(vec![(1, Value::Table(no_lib(1)))]),
        }],
    };
    let beside = |files: &[(&'static str, &'static str)], unit: &'static str| {
        [files, &[("ordy.toml", OWN), (unit, LOCAL)]].concat()
    };
    let (base, head) = (
        beside(&BASE, "app/p/ordy.toml"),
        beside(&HEAD, "app/q/ordy.toml"),
    );
    let projects = MemoryProjects::new()
        .with_document(OWN.as_bytes(), &[], Ok(Some(root)))
        .with_document(LOCAL.as_bytes(), &[], Ok(Some(local)));

    let judged = judged(&engine(&head, history(&base, &head), projects)).unwrap();

    assert_eq!(
        counted(&judged, "q/no-lib"),
        (Some(Verdict::Broken), [0, 2, 0], false)
    );
}

/// A unit renamed under a template's forbid keeps its debt owed.
///
/// Scenario: `app/*` are units that apply the template `leaf`, whose forbid keeps a unit's files from loading `lib`, and the change renames `app/p` to `app/q`.
///
/// Expected behavior:
/// - `q/no-lib` is broken by two breaches, owed and none new or paid, and the check refuses nothing.
#[test]
fn a_unit_renamed_under_a_template_s_forbid_keeps_its_debt_owed() {
    let mut root = declaring(vec![rule(
        "units",
        1,
        vec![text("match", 2, "app/*"), text("template", 3, "leaf")],
    )]);
    let leaf = Table {
        line: 6,
        entries: vec![Entry {
            key: "forbid".to_owned(),
            line: 8,
            value: Value::List(vec![(8, Value::Table(no_lib(8)))]),
        }],
    };
    root.entries.push(Entry {
        key: "templates".to_owned(),
        line: 5,
        value: Value::Table(Table {
            line: 5,
            entries: vec![Entry {
                key: "leaf".to_owned(),
                line: 6,
                value: Value::Table(leaf),
            }],
        }),
    });
    let beside = |files: &[(&'static str, &'static str)]| [files, &[("ordy.toml", OWN)]].concat();
    let (base, head) = (beside(&BASE), beside(&HEAD));
    let projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], Ok(Some(root)));

    let judged = judged(&engine(&head, history(&base, &head), projects)).unwrap();

    assert_eq!(
        counted(&judged, "q/no-lib"),
        (Some(Verdict::Broken), [0, 2, 0], false)
    );
}

/// A unit renamed whose cycle passes its empty `__init__.py` keeps the cycle owed: the base's `__init__.py`, which git pairs with no file, is paired with its folder's and so held by the unit across the move.
///
/// Scenario: `app/*` are open units, and the acyclic rule `apart` holds `q` and `r`. On the base `app/p/z.py` imports `app.r.y`, and `app/r/y.py` imports `app.p`, whose `__init__.py` is empty, so that `p` and `r` load each other through it alone; the change renames `app/p` to `app/q`, and `y.py` imports `app.q`.
///
/// Expected behavior:
/// - `apart` is broken by the pair of `q` and `r`, owed and not new or paid, and the check refuses nothing.
#[test]
fn a_unit_renamed_whose_cycle_passes_its_empty_init_keeps_it_owed() {
    let root = declaring(vec![
        rule("units", 1, vec![text("match", 2, "app/*"), set("open", 3)]),
        rule(
            "acyclic",
            5,
            vec![
                text("id", 6, "apart"),
                text("members", 7, "unit:q union unit:r"),
            ],
        ),
    ]);
    let base = [
        ("ordy.toml", OWN),
        ("app/__init__.py", ""),
        ("app/p/__init__.py", ""),
        ("app/p/z.py", "import app.r.y\n"),
        ("app/r/__init__.py", ""),
        ("app/r/y.py", "import app.p\nv = 1\n"),
    ];
    let head = [
        ("ordy.toml", OWN),
        ("app/__init__.py", ""),
        ("app/q/__init__.py", ""),
        ("app/q/z.py", "import app.r.y\n"),
        ("app/r/__init__.py", ""),
        ("app/r/y.py", "import app.q\nv = 1\n"),
    ];
    let projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], Ok(Some(root)));

    let judged = judged(&engine(&head, history(&base, &head), projects)).unwrap();

    assert_eq!(
        counted(&judged, "apart"),
        (Some(Verdict::Broken), [0, 1, 0], false)
    );
}
