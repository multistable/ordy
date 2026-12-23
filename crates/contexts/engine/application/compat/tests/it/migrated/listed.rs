// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration writes module by module where no glob names as compat's pattern does, each listed `expanded`: two patterns of one contract that can name one module, protected modules that a pattern names, and a pattern whose glob would miss a module of compat's.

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

/// Two patterns of one contract that can name the same module, where no path tells which, are written module by module, and each is listed `expanded`, at its line.
///
/// Scenario: a contract that the shop's web modules, `shop.*.web`, never reach the modules of its packages, `shop.*.*`, which name each web module too, so that compat skips each with itself.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it, and both patterns are listed `expanded`, at the lines that hold them.
#[test]
fn two_patterns_that_can_name_one_module_are_listed_expanded() {
    let snapshot = tree(&SHOP, &[]);
    let file = format!(
        "{HEAD}[importlinter:contract:never]\nname = Never\ntype = forbidden\nsource_modules =\n    shop.*.web\nforbidden_modules =\n    shop.*.*\n"
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    assert_eq!(expanded(&migration), ["shop.*.web", "shop.*.*"]);
    let lines: Vec<Option<usize>> = migration.left.iter().map(|left| left.line).collect();
    assert_eq!(lines, [Some(10), Some(12)]);
}

/// A pattern each of whose modules import-linter skips today, and that another pattern of the contract can name apart from one added later, is listed `expanded` though no rule is written for it.
///
/// Scenario: a contract that the library and the shop's children never reach any module of the shop, on a shop of one module, which is each module that the contract forbids; then a module added in the shop, which imports that one.
///
/// Expected behavior:
/// - both patterns are listed `expanded`;
/// - the module added breaks the contract in compat and no native rule, which is what the entry says.
#[test]
fn a_pattern_that_is_skipped_whole_today_is_listed_expanded() {
    let alone = ["shop/__init__.py", "lib/__init__.py", "lib/y.py"];
    let one = SHOP.into_iter().filter(|(path, _)| alone.contains(path));
    let one: Vec<File> = one.chain([("shop/a.py", Some("shop.a"))]).collect();
    let mut more = one.clone();
    more.push(("shop/c.py", Some("shop.c")));
    let before = tree(&one, &[]);
    let after = tree(&more, &[("shop/c.py", "shop/a.py", Loads::AtImport)]);
    let file = format!(
        "{HEAD}[importlinter:contract:never]\nname = Never\ntype = forbidden\nsource_modules =\n    lib.y\n    shop.*\nforbidden_modules =\n    shop.**\n"
    );

    let (_, _, migration) = judged(&before, &["."], &file);
    let grown = super::grown::grown(&before, &after, &["."], &file);

    assert_eq!(expanded(&migration), ["shop.*", "shop.**"]);
    assert_eq!(grown, (vec![Some(true)], vec![Some(false)]));
}

/// Protected modules that a pattern names, and that the allowed importers do not cover, each keep a rule of their own, and the pattern is listed `expanded`.
///
/// Scenario: a contract that protects the shop's modules, `shop.*`, from all but the library, none of which another module imports.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it;
/// - it has three rules, one for each of `shop.a`, `shop.b` and `shop.db`, and the pattern is listed `expanded`.
#[test]
fn protected_modules_that_a_pattern_names_are_listed_expanded() {
    let snapshot = tree(&SHOP, &[]);
    let file = format!(
        "{HEAD}[importlinter:contract:kept]\nname = Kept\ntype = protected\nprotected_modules =\n    shop.*\nallowed_importers =\n    lib\n"
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    assert_eq!(expanded(&migration), ["shop.*"]);
    let rules = migration
        .contracts
        .first()
        .map(|contract| contract.rules.len());
    assert_eq!(rules, Some(3));
}

/// A pattern whose glob would miss a module that compat expands it to is written module by module, and its rule listed `expanded`.
///
/// Scenario: on a graph of grimp's modules, the modules `shop.deep` and `shop.deep.odd` standing at `lib/deep.py` and `lib/odd.py`, beside each other where their names put one below the other, and importing `lib.y`; a contract that the odd modules of the shop's packages, `shop.*.odd`, never reach it.
///
/// Expected behavior:
/// - the contract is broken, as compat breaks it;
/// - the pattern is listed `expanded`.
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
    assert_eq!(listed, Ok(vec!["shop.*.odd"]));
}
