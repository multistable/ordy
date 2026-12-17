// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration writes module by module where no glob names as compat's pattern does, each rule listed `expanded`: a pattern that the contract's other side splits, protected modules that a pattern names, and a pattern whose glob would miss a module of compat's.

use graph::{Graph, Head, Loads};
use ordy_compat::{Cause, Given, Migration, migrate_modules};

use super::{File, differing, judged, tree};

/// The shop: two packages with a web module each, a database module, and a
/// library.
const SHOP: [File; 8] = [
    ("shop/__init__.py", Some("shop")),
    ("shop/a/__init__.py", Some("shop.a")),
    ("shop/a/web.py", Some("shop.a.web")),
    ("shop/b/__init__.py", Some("shop.b")),
    ("shop/b/web.py", Some("shop.b.web")),
    ("shop/db.py", Some("shop.db")),
    ("lib/__init__.py", Some("lib")),
    ("lib/y.py", Some("lib.y")),
];

/// The head of a contract file over the shop and the library.
const HEAD: &str = "[importlinter]\nroot_packages =\n    shop\n    lib\n\n";

/// Returns what `migration` lists `expanded`.
fn expanded(migration: &Migration) -> Vec<&str> {
    migration
        .left
        .iter()
        .filter(|left| left.cause == Cause::Expanded)
        .map(|left| left.what.as_str())
        .collect()
}

/// A pattern of forbidden modules that the sources split is written module by module, and its rule listed `expanded`.
///
/// Scenario: a contract that `shop.a` never reaches the shop's modules, which the pattern `shop.*` names, `shop.a` among them, so that compat sets it aside from the targets.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it, and its rule listed `expanded`.
#[test]
fn a_pattern_of_targets_that_the_sources_split_is_listed_expanded() {
    let snapshot = tree(&SHOP, &[]);
    let file = format!(
        "{HEAD}[importlinter:contract:never]\nname = Never\ntype = forbidden\nsource_modules =\n    shop.a\nforbidden_modules =\n    shop.*\n"
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    assert_eq!(expanded(&migration), ["never"]);
}

/// Protected modules that a pattern names each keep a rule of their own, each listed `expanded`.
///
/// Scenario: a contract that protects the shop's modules, `shop.*`, from all but the library, none of which another module imports.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it;
/// - its three rules, one for each of `shop.a`, `shop.b` and `shop.db`, are listed `expanded`.
#[test]
fn protected_modules_that_a_pattern_names_are_listed_expanded() {
    let snapshot = tree(&SHOP, &[]);
    let file = format!(
        "{HEAD}[importlinter:contract:kept]\nname = Kept\ntype = protected\nprotected_modules =\n    shop.*\nallowed_importers =\n    lib\n"
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    assert_eq!(expanded(&migration).len(), 3);
}

/// A pattern whose glob would miss a module that compat expands it to is written module by module, and its rule listed `expanded`.
///
/// Scenario: on a graph of grimp's modules, the modules `shop.deep` and `shop.deep.odd` standing at `lib/deep.py` and `lib/odd.py`, beside each other where their names put one below the other, and importing `lib.y`; a contract that the odd modules of the shop's packages, `shop.*.odd`, never reach it.
///
/// Expected behavior:
/// - the contract is broken, as compat breaks it;
/// - its rule is listed `expanded`.
#[test]
fn a_pattern_whose_glob_misses_a_module_is_listed_expanded() {
    let mut files = SHOP.to_vec();
    files.extend([
        ("lib/deep.py", Some("shop.deep")),
        ("lib/odd.py", Some("shop.deep.odd")),
    ]);
    let snapshot = tree(&files, &[("lib/odd.py", "lib/y.py", Loads::AtImport)]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let file = format!(
        "{HEAD}[importlinter:contract:never]\nname = Never\ntype = forbidden\nsource_modules =\n    shop.*.odd\nforbidden_modules =\n    lib.y\n"
    );

    let (differs, broken) = differing(&graph, &file, "odd");
    let migration = migrate_modules(&graph, &Given::Ini(file.clone()));

    assert_eq!((differs, broken), (Vec::<String>::new(), 1));
    let listed = migration.as_ref().map(expanded);
    assert_eq!(listed, Ok(vec!["never"]));
}
