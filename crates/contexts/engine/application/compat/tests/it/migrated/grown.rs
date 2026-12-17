// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration writes as a pattern grows with the tree as compat's pattern does: a generation of siblings written as one match, which a package added after the migration joins, a contract's pattern written as a glob, under which a module added after the migration falls, less what the glob names and the pattern does not; and what no glob names alike, written module by module and listed `expanded`.

use graph::{Graph, Head, Loads, Snapshot};
use ordy_compat::{Cause, Given, Verdict, check, folded, migrate, options};

use super::{File, Import, tree, written};

/// What a contract file migrated on one tree gives on another: each
/// contract's verdict in the compatible reading there, and the same folded
/// from the native rules written on the first tree.
pub(super) type Grown = (Vec<Option<bool>>, Vec<Option<bool>>);

/// Returns what `file`, migrated on the tree of `before`, gives on the tree
/// of `after`, whose roots stand in `folders` on both.
#[expect(
    clippy::unwrap_used,
    reason = "a contract file that a test writes and that does not read fails the test, as an assertion does"
)]
pub(super) fn grown(before: &Snapshot, after: &Snapshot, folders: &[&str], file: &str) -> Grown {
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
    assert!(root.contains("Text(\"//shop/*\")"), "{root}");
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
/// - the ancestor is listed `expanded` once, for the second generation.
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
    assert_eq!(expanded, ["shop"]);
}

/// The shop with a library: two packages with a web module each, a module
/// that the web modules must not reach, and a library.
const STORE: [File; 9] = [
    ("shop/__init__.py", Some("shop")),
    ("shop/a/__init__.py", Some("shop.a")),
    ("shop/a/web.py", Some("shop.a.web")),
    ("shop/b/__init__.py", Some("shop.b")),
    ("shop/b/web.py", Some("shop.b.web")),
    ("shop/db.py", Some("shop.db")),
    ("lib/__init__.py", Some("lib")),
    ("lib/y.py", Some("lib.y")),
    ("shop/a/x.py", Some("shop.a.x")),
];

/// Returns a contract file of a forbidden contract `id` from `sources` to
/// `forbidden`, over the shop and the library.
fn forbidden(sources: &str, forbidden: &str) -> String {
    format!(
        "[importlinter]\nroot_packages =\n    shop\n    lib\n\n[importlinter:contract:never]\nname = Never\ntype = forbidden\nsource_modules =\n    {sources}\nforbidden_modules =\n    {forbidden}\n"
    )
}

/// A contract's pattern is written as a glob, so that a module added after the migration that the pattern names is judged as compat judges it.
///
/// Scenario: a contract that every web module of a package of the shop never reaches the database, kept; then a package `c` added, whose web module imports the database.
///
/// Expected behavior:
/// - the migration writes the glob `shop/*/web.py` and lists nothing `expanded`;
/// - on the grown tree, the rule written before the package was added is broken, as compat breaks the contract.
#[test]
fn a_module_added_after_migration_falls_under_the_glob_of_its_pattern() {
    let file = forbidden("shop.*.web", "shop.db");
    let before = tree(&STORE, &[]);
    let mut more = STORE.to_vec();
    more.extend([
        ("shop/c/__init__.py", Some("shop.c")),
        ("shop/c/web.py", Some("shop.c.web")),
    ]);
    let after = tree(&more, &[("shop/c/web.py", "shop/db.py", Loads::AtImport)]);

    let (compat, native) = grown(&before, &after, &["."], &file);

    let (_, _, migration) = super::judged(&before, &["."], &file);
    let local = written(&migration, "shop/ordy.toml");
    assert!(local.contains("//shop/*/web.py"), "{local}");
    assert!(
        migration
            .left
            .iter()
            .all(|left| left.cause != Cause::Expanded)
    );
    assert_eq!((compat.clone(), native), (vec![Some(true)], compat));
}

/// A glob that names a file that the pattern does not leaves it out, so that both name the same files on the head and after.
///
/// Scenario: a contract that the packages of the shop never reach the library, where the shop's own `__init__.py`, which `shop/*` names and `shop.*` does not, imports it; then a module `c` added to the shop, which imports it too.
///
/// Expected behavior:
/// - the migration writes the glob less the shop's own file;
/// - the contract is kept before, broken after, as compat judges it.
#[test]
fn a_glob_leaves_out_what_it_names_and_its_pattern_does_not() {
    let file = forbidden("shop.*", "lib");
    let into: Import = ("shop/__init__.py", "lib/y.py", Loads::AtImport);
    let before = tree(&STORE, &[into]);
    let mut more = STORE.to_vec();
    more.push(("shop/c.py", Some("shop.c")));
    let after = tree(&more, &[into, ("shop/c.py", "lib/y.py", Loads::AtImport)]);

    let (compat, native, migration) = super::judged(&before, &["."], &file);
    let (compat_after, native_after) = grown(&before, &after, &["."], &file);

    let local = written(&migration, "shop/ordy.toml");
    assert!(
        local.contains("except \\\"//shop/__init__.py\\\""),
        "{local}"
    );
    assert_eq!(
        (compat.clone(), compat_after.clone()),
        (vec![Some(false)], vec![Some(true)])
    );
    assert_eq!((native, native_after), (compat, compat_after));
}

/// A pattern that names the module of the contract's other side too leaves that module out by its path, and is a glob still: a module added later, on either side, is judged as compat judges it.
///
/// Scenario: a contract that the shop's modules never reach its package `a`, which the pattern `shop.*` names too, so that compat skips the pair; then a module added in `a`, clean, which imports its neighbour; and then, on another tree, a module added in the shop, which imports `a`.
///
/// Expected behavior:
/// - the migration writes the glob less `shop/a`, and lists nothing;
/// - the first keeps the contract and the second breaks it, in both readings.
#[test]
fn a_pattern_that_names_the_other_side_leaves_it_out_and_still_grows() {
    let file = forbidden("shop.*", "shop.a");
    let before = tree(&STORE, &[]);
    let with = |path: &'static str, module: &'static str| {
        let mut files = STORE.to_vec();
        files.push((path, Some(module)));
        tree(&files, &[(path, "shop/a/x.py", Loads::AtImport)])
    };

    let (_, _, migration) = super::judged(&before, &["."], &file);
    let inside = grown(&before, &with("shop/a/w.py", "shop.a.w"), &["."], &file);
    let beside = grown(&before, &with("shop/c.py", "shop.c"), &["."], &file);

    let local = written(&migration, "shop/ordy.toml");
    assert!(local.contains("except \\\"//shop/a\\\""), "{local}");
    assert_eq!(migration.left, []);
    assert_eq!(inside, (vec![Some(false)], vec![Some(false)]));
    assert_eq!(beside, (vec![Some(true)], vec![Some(true)]));
}

/// The shop of `STORE` and one more web module under a package of `b`,
/// two parts below the shop.
fn deeper() -> Vec<File> {
    let mut files = STORE.to_vec();
    files.extend([
        ("shop/b/c/__init__.py", Some("shop.b.c")),
        ("shop/b/c/web.py", Some("shop.b.c.web")),
    ]);
    files
}

/// A glob's rule stands at or above the folder before its first `*`, so that a clean module added later under it is a member of the rule's unit, and the check does not refuse it as outside.
///
/// Scenario: a contract that every web module of a package of the shop never reaches the database, where `shop.a.web` alone matches on the head, and one that `shop.b` never reaches it; then a clean package `c` with a web module added.
///
/// Expected behavior:
/// - both contracts are kept before and after, as compat keeps them;
/// - the glob's rule stands in the shop's local file, not in `shop/a`'s.
#[test]
fn a_glob_s_rule_stands_above_its_first_star() {
    let mut files = STORE.to_vec();
    files.retain(|(path, _)| *path != "shop/b/web.py");
    let before = tree(&files, &[]);
    files.extend([
        ("shop/c/__init__.py", Some("shop.c")),
        ("shop/c/web.py", Some("shop.c.web")),
    ]);
    let after = tree(&files, &[]);
    let file = format!(
        "{}\n[importlinter:contract:other]\nname = Other\ntype = forbidden\nsource_modules =\n    shop.b\nforbidden_modules =\n    shop.db\n",
        forbidden("shop.*.web", "shop.db")
    );

    let (compat, native) = grown(&before, &after, &["."], &file);

    let (_, _, migration) = super::judged(&before, &["."], &file);
    assert_eq!(written(&migration, "shop/a/ordy.toml"), "");
    assert!(written(&migration, "shop/ordy.toml").contains("//shop/*/web.py"));
    assert_eq!((compat.clone(), native), (vec![Some(false); 2], compat));
}

/// A `**` of compat, which stands for one part or more, is written `*/**`, so that a module that it does not name, as one directly below its folder, is not named natively either.
///
/// Scenario: a contract that every web module at any depth below a package of the shop never reaches the database, at the scope of packages and at that of modules; then a web module added directly in the shop, which imports the database, and on another tree one added two parts below.
///
/// Expected behavior:
/// - the contract is kept with the module directly in the shop and broken with the one below, as compat judges it, at either scope.
#[test]
fn a_globstar_stands_for_one_part_or_more() {
    let before = tree(&STORE, &[]);
    let mut beside = STORE.to_vec();
    beside.push(("shop/web.py", Some("shop.web")));
    let beside = tree(&beside, &[("shop/web.py", "shop/db.py", Loads::AtImport)]);
    let below = tree(
        &deeper(),
        &[("shop/b/c/web.py", "shop/db.py", Loads::AtImport)],
    );
    for more in ["", "as_packages = False\n"] {
        let file = format!("{}{more}", forbidden("shop.**.web", "shop.db"));

        let (compat, native) = grown(&before, &beside, &["."], &file);
        let (compat_below, native_below) = grown(&before, &below, &["."], &file);

        assert_eq!(
            (compat.clone(), compat_below.clone()),
            (vec![Some(false)], vec![Some(true)])
        );
        assert_eq!((native, native_below), (compat, compat_below), "{more}");
    }
}

/// A pattern at the scope of modules is written as the globs of its modules and of its packages' `__init__.py`, so that a package added later is named as compat names it.
///
/// Scenario: a contract that the shop's modules, as modules, never reach `lib.y`; then a package `c` added, whose `__init__.py` imports it.
///
/// Expected behavior:
/// - the migration writes the glob `shop/*/__init__.py`;
/// - the contract is kept before and broken after, as compat judges it.
#[test]
fn a_package_added_under_a_pattern_of_modules_is_named() {
    let before = tree(&STORE, &[]);
    let mut more = STORE.to_vec();
    more.push(("shop/c/__init__.py", Some("shop.c")));
    let after = tree(
        &more,
        &[("shop/c/__init__.py", "lib/y.py", Loads::AtImport)],
    );
    let file = format!("{}as_packages = False\n", forbidden("shop.*", "lib.y"));

    let (compat, native, migration) = super::judged(&before, &["."], &file);
    let (compat_after, native_after) = grown(&before, &after, &["."], &file);

    let local = written(&migration, "shop/ordy.toml");
    assert!(local.contains("//shop/*/__init__.py"), "{local}");
    assert_eq!(
        (compat.clone(), compat_after.clone()),
        (vec![Some(false)], vec![Some(true)])
    );
    assert_eq!((native, native_after), (compat, compat_after));
}

/// An ignored import whose ends are patterns is written as an exception between globs, so that an import added later that the pattern names is set aside as compat sets it aside.
///
/// Scenario: a contract that the shop never reaches the library, with `shop.*.web -> lib.y` ignored as allowed, which the web of `a` imports; then a package `c` added, whose web module imports it too.
///
/// Expected behavior:
/// - the exception's `from` is the glob `shop/*/web.py`;
/// - the contract is kept before and after, as compat keeps it.
#[test]
fn an_ignored_pattern_sets_aside_what_is_added_under_it() {
    let into: Import = ("shop/a/web.py", "lib/y.py", Loads::AtImport);
    let before = tree(&STORE, &[into]);
    let mut more = STORE.to_vec();
    more.extend([
        ("shop/c/__init__.py", Some("shop.c")),
        ("shop/c/web.py", Some("shop.c.web")),
    ]);
    let after = tree(
        &more,
        &[into, ("shop/c/web.py", "lib/y.py", Loads::AtImport)],
    );
    let file = format!(
        "{}ignore_imports =\n    # allowed: the webs may\n    shop.*.web -> lib.y\n",
        forbidden("shop", "lib")
    );

    let (compat, native, migration) = super::judged(&before, &["."], &file);
    let (compat_after, native_after) = grown(&before, &after, &["."], &file);

    let local = written(&migration, "shop/ordy.toml");
    assert!(local.contains("Text(\"//shop/*/web.py\")"), "{local}");
    assert_eq!(
        (compat.clone(), compat_after.clone()),
        (vec![Some(false)], vec![Some(false)])
    );
    assert_eq!((native, native_after), (compat, compat_after));
}

/// A folder without `__init__.py` added under a glob after the migration is judged natively, though compat's walk never enters it, since no selector reads whether a folder holds one: the stricter side, as `docs/spec/migrate.md` states it.
///
/// Scenario: a contract that every web module of a package of the shop never reaches the database; then a folder `c` added with no `__init__.py`, whose web module imports the database.
///
/// Expected behavior:
/// - compat keeps the contract on the grown tree, and the rule written before breaks it.
#[test]
fn a_folder_without_init_added_under_a_glob_is_judged_natively_alone() {
    let before = tree(&STORE, &[]);
    let mut more = STORE.to_vec();
    more.push(("shop/c/web.py", None));
    let after = tree(&more, &[("shop/c/web.py", "shop/db.py", Loads::AtImport)]);

    let grown = grown(&before, &after, &["."], &forbidden("shop.*.web", "shop.db"));

    assert_eq!(grown, (vec![Some(false)], vec![Some(true)]));
}
