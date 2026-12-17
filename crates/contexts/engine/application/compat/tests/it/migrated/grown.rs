// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration writes as a pattern grows with the tree as compat's pattern does: a generation of siblings written as one match, which a package added after the migration joins, and a generation that no match names alike, written unit by unit and listed `expanded`.

use graph::{Graph, Head, Loads, Snapshot};
use ordy_compat::{Cause, Given, Verdict, check, folded, migrate, options};

use super::{File, Import, tree, written};

/// What a contract file migrated on one tree gives on another: each
/// contract's verdict in the compatible reading there, and the same folded
/// from the native rules written on the first tree.
type Grown = (Vec<Option<bool>>, Vec<Option<bool>>);

/// Returns what `file`, migrated on the tree of `before`, gives on the tree
/// of `after`, whose roots stand in `folders` on both.
#[expect(
    clippy::unwrap_used,
    reason = "a contract file that a test writes and that does not read fails the test, as an assertion does"
)]
fn grown(before: &Snapshot, after: &Snapshot, folders: &[&str], file: &str) -> Grown {
    let folders: Vec<String> = folders.iter().map(|folder| (*folder).to_owned()).collect();
    let given = Given::Ini(file.to_owned());
    let migration = migrate(&Graph::<Head>::of(before), &folders, &given).unwrap();
    let graph: Graph<'_, Head> = Graph::of(after);
    let read = options(&given).unwrap().unwrap();
    let report = check(&graph, &folders, &read, &graph::InTurn).unwrap();
    let compat = report
        .contracts
        .iter()
        .map(|checked| match checked.verdict {
            Verdict::Kept => Some(false),
            Verdict::Broken => Some(true),
            Verdict::NotJudged(_) => None,
        })
        .collect();
    let native = folded(&graph, &migration).unwrap();
    (compat, native.iter().map(|folded| folded.broken).collect())
}

/// The shop before: two packages that do not import each other.
const BEFORE: [File; 5] = [
    ("shop/__init__.py", Some("shop")),
    ("shop/a/__init__.py", Some("shop.a")),
    ("shop/a/x.py", Some("shop.a.x")),
    ("shop/b/__init__.py", Some("shop.b")),
    ("shop/b/y.py", Some("shop.b.y")),
];

/// The contract that the shop's children make no cycle.
const SIBLINGS: &str = "[importlinter]\nroot_package = shop\n\n[importlinter:contract:apart]\nname = Apart\ntype = acyclic_siblings\nancestors =\n    shop\ndepth = 0\n";

/// A generation of siblings is written as one match of units, so that a package added after the migration is a member, as compat makes it one.
///
/// Scenario: the shop's children `a` and `b`, which make no cycle, migrated; then a package `c` added, which `a` imports and which imports `a`.
///
/// Expected behavior:
/// - the migration writes the match `shop/*` and lists nothing `expanded`;
/// - on the grown tree, the rule written before the package was added is broken, as compat breaks the contract.
#[test]
fn a_package_added_after_migration_is_a_sibling_as_compat_makes_it_one() {
    let before = tree(&BEFORE, &[]);
    let mut more = BEFORE.to_vec();
    more.extend([
        ("shop/c/__init__.py", Some("shop.c")),
        ("shop/c/z.py", Some("shop.c.z")),
    ]);
    let cycle: [Import; 2] = [
        ("shop/a/x.py", "shop/c/z.py", Loads::AtImport),
        ("shop/c/z.py", "shop/a/x.py", Loads::AtImport),
    ];
    let after = tree(&more, &cycle);
    let folders = ["."];
    let migration = migrate(
        &Graph::<Head>::of(&before),
        &[".".to_owned()],
        &Given::Ini(SIBLINGS.to_owned()),
    );

    let (compat, native) = grown(&before, &after, &folders, SIBLINGS);

    let migration = migration.unwrap_or_else(|why| panic!("{why}"));
    let root = written(&migration, "ordy.toml");
    assert!(root.contains("Text(\"shop/*\")"), "{root}");
    assert!(
        migration
            .left
            .iter()
            .all(|left| left.cause != Cause::Expanded)
    );
    assert_eq!((compat.clone(), native), (vec![Some(true)], compat));
}

/// A generation that no match names alike is written unit by unit and listed `expanded`.
///
/// Scenario: the shop's children to a depth of two, the descendants of `a` skipped, so that the second generation is `b`'s children alone, which the match `shop/*/*` does not name alike, since it names `a`'s child too.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it;
/// - the second generation's rule is listed `expanded`, and the first's is not.
#[test]
fn a_generation_that_no_match_names_alike_is_listed_expanded() {
    let mut files = BEFORE.to_vec();
    files.push(("shop/b/w.py", Some("shop.b.w")));
    let snapshot = tree(&files, &[]);
    let file = "[importlinter]\nroot_package = shop\n\n[importlinter:contract:apart]\nname = Apart\ntype = acyclic_siblings\nancestors =\n    shop\ndepth = 1\nskip_descendants =\n    shop.a\n";

    let (compat, native, migration) = super::judged(&snapshot, &["."], file);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    let expanded: Vec<&str> = migration
        .left
        .iter()
        .filter(|left| left.cause == Cause::Expanded)
        .map(|left| left.what.as_str())
        .collect();
    assert_eq!(expanded, ["apart-shop-2"]);
}
