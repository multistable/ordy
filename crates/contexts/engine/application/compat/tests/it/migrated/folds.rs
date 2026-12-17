// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract's native verdict breaks where what it was migrated to would refuse the check: an accept that takes on no breach, an exception that masks nothing, and a rule that matches nothing.

use declarations::{Entry, Table, Value};
use graph::{Graph, Head, Loads, Snapshot};
use ordy_compat::{Migration, folded};

use super::{File, Import, judged, tree};

/// The application and a library that it does not reach.
const APART: [File; 5] = [
    ("app/__init__.py", Some("app")),
    ("app/a.py", Some("app.a")),
    ("app/b.py", Some("app.b")),
    ("lib/__init__.py", Some("lib")),
    ("lib/x.py", Some("lib.x")),
];

/// An import inside the application, which no contract forbids.
const INSIDE: [Import; 1] = [("app/a.py", "app/b.py", Loads::AtImport)];

/// The contract that `app.a` never reaches the library.
const NEVER: &str = "[importlinter]\nroot_packages =\n    app\n    lib\n\n[importlinter:contract:never]\nname = Never\ntype = forbidden\nsource_modules =\n    app.a\nforbidden_modules =\n    lib\n";

/// Returns a table of `entries`, each a key and a text.
fn table(entries: &[(&str, &str)]) -> Table {
    Table {
        line: 900,
        entries: entries
            .iter()
            .map(|(key, text)| Entry {
                key: (*key).to_owned(),
                line: 901,
                value: Value::Text((*text).to_owned()),
            })
            .collect(),
    }
}

/// Returns the id of the contract's rule as the file that declares it
/// names it: within a local file, without its unit's name.
fn here(migration: &Migration) -> String {
    let rule = migration
        .contracts
        .first()
        .and_then(|contract| contract.rules.first());
    let id = rule.cloned().unwrap_or_default();
    id.rsplit_once('/')
        .map_or(id.clone(), |(_, id)| id.to_owned())
}

/// Adds `table` to the list `key` of the document that declares the
/// contract's rule.
fn pushed(migration: &mut Migration, key: &str, table: Table) {
    let written = migration.files.iter_mut().find(|written| {
        written
            .document
            .entries
            .iter()
            .any(|entry| entry.key == "forbid")
    });
    if let Some(written) = written {
        let entries = &mut written.document.entries;
        match entries.iter_mut().find(|entry| entry.key == key) {
            Some(Entry {
                value: Value::List(tables),
                ..
            }) => tables.push((900, Value::Table(table))),
            _ => entries.push(Entry {
                key: key.to_owned(),
                line: 900,
                value: Value::List(vec![(900, Value::Table(table))]),
            }),
        }
    }
}

/// Returns the folded verdict of the only contract of `migration` on the
/// graph of `snapshot`; none where it is not migrated or its documents do
/// not read back.
fn refolded(snapshot: &Snapshot, migration: &Migration) -> Option<bool> {
    let graph = Graph::<Head>::of(snapshot);
    let folded = folded(&graph, migration).ok()?;
    folded.first().and_then(|folded| folded.broken)
}

/// An accept that takes on no breach of its rule breaks the fold, as it refuses the check.
///
/// Scenario: the migration of a contract kept, given an accept of its rule from `app.a` to the library, which `app.a` does not reach.
///
/// Expected behavior:
/// - the contract, kept before, is folded broken.
#[test]
fn an_accept_that_takes_nothing_breaks_the_fold() {
    let snapshot = tree(&APART, &INSIDE);
    let (compat, native, mut migration) = judged(&snapshot, &["."], NEVER);
    let rule = here(&migration);
    let accept = table(&[
        ("rule", rule.as_str()),
        ("from", "//app/a.py"),
        ("to", "//lib/x.py"),
        ("why", "Owed."),
        ("owner", "app"),
    ]);
    pushed(&mut migration, "accept", accept);

    let broken = refolded(&snapshot, &migration);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    assert_eq!(broken, Some(true));
}

/// An exception that masks nothing breaks the fold, as it refuses the check.
///
/// Scenario: the migration of a contract kept, its rule given an exception from `app.a` to `app.b`, an import that the rule does not judge.
///
/// Expected behavior:
/// - the contract, kept before, is folded broken.
#[test]
fn an_exception_that_masks_nothing_breaks_the_fold() {
    let snapshot = tree(&APART, &INSIDE);
    let (compat, native, mut migration) = judged(&snapshot, &["."], NEVER);
    let rule = here(&migration);
    let exception = table(&[
        ("rule", rule.as_str()),
        ("from", "//app/a.py"),
        ("to", "//app/b.py"),
        ("why", "Allowed."),
    ]);
    pushed(&mut migration, "exceptions", exception);

    let broken = refolded(&snapshot, &migration);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    assert_eq!(broken, Some(true));
}

/// A rule that matches nothing breaks the fold, as its finding refuses the check.
///
/// Scenario: the migration of a contract kept, its rule's subject set to a path that names no file.
///
/// Expected behavior:
/// - the contract, kept before, is folded broken.
#[test]
fn a_rule_that_matches_nothing_breaks_the_fold() {
    let snapshot = tree(&APART, &INSIDE);
    let (compat, native, mut migration) = judged(&snapshot, &["."], NEVER);
    let forbids = migration.files.iter_mut().flat_map(|written| {
        written
            .document
            .entries
            .iter_mut()
            .filter(|entry| entry.key == "forbid")
    });
    for entry in forbids {
        if let Value::List(tables) = &mut entry.value {
            for (_, table) in tables {
                if let Value::Table(table) = table {
                    let from = table.entries.iter_mut().find(|entry| entry.key == "from");
                    if let Some(from) = from {
                        from.value = Value::Text("//app/gone.py".to_owned());
                    }
                }
            }
        }
    }

    let broken = refolded(&snapshot, &migration);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    assert_eq!(broken, Some(true));
}
