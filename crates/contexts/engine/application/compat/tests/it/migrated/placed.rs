// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a migration writes what it writes, and what it keeps: units named apart whatever their paths' lengths, paths that hold a character that ends a word, an exception in the local file of the folder that holds one of its ends, an accept owed by the deepest unit of its importing end, a debt kept only where it hides a breach, and a fold that every refusing finding breaks.

use declarations::{Entry, Table, Value};
use graph::Loads;
use ordy_compat::{Cause, folded};

use super::{File, Import, judged, tree, written};

/// Units whose paths' last parts, joined by `-`, are alike across lengths are named apart, and the contracts keep their verdicts.
///
/// Scenario: the roots `c`, under the folder `a-b`, and `a`, `z` and `q`; each of `c`, `a.b.c` and `z.b.c` imports `q.t` and is forbidden to reach `q`, so that each rule stands in the local file of its package.
///
/// Expected behavior:
/// - each contract is broken, as compat breaks it;
/// - the units at `a-b/c`, `a/b/c` and `z/b/c` are named `a-b-c`, `a-b-c-2` and `z-b-c`.
#[test]
fn units_are_named_apart_whatever_their_paths_lengths() {
    let files: [File; 13] = [
        ("a-b/c/__init__.py", Some("c")),
        ("a-b/c/x.py", Some("c.x")),
        ("a/__init__.py", Some("a")),
        ("a/b/__init__.py", Some("a.b")),
        ("a/b/c/__init__.py", Some("a.b.c")),
        ("a/b/c/x.py", Some("a.b.c.x")),
        ("z/__init__.py", Some("z")),
        ("z/b/__init__.py", Some("z.b")),
        ("z/b/c/__init__.py", Some("z.b.c")),
        ("z/b/c/x.py", Some("z.b.c.x")),
        ("q/__init__.py", Some("q")),
        ("q/t.py", Some("q.t")),
        ("q/u.py", Some("q.u")),
    ];
    let imports: [Import; 3] = [
        ("a-b/c/x.py", "q/t.py", Loads::AtImport),
        ("a/b/c/x.py", "q/t.py", Loads::AtImport),
        ("z/b/c/x.py", "q/t.py", Loads::AtImport),
    ];
    let snapshot = tree(&files, &imports);
    let contract = |at: usize, source: &str| {
        format!(
            "[importlinter:contract:k{at}]\nname = K{at}\ntype = forbidden\nsource_modules =\n    {source}\nforbidden_modules =\n    q\n\n"
        )
    };
    let file = format!(
        "[importlinter]\nroot_packages =\n    c\n    a\n    z\n    q\n\n{}{}{}",
        contract(0, "c"),
        contract(1, "a.b.c"),
        contract(2, "z.b.c")
    );

    let (compat, native, migration) = judged(&snapshot, &[".", "a-b"], &file);

    assert_eq!(compat, [Some(true); 3]);
    assert_eq!(native, compat);
    let rules: Vec<&str> = migration
        .contracts
        .iter()
        .flat_map(|contract| &contract.rules)
        .map(String::as_str)
        .collect();
    assert_eq!(rules, ["a-b-c/k0", "a-b-c-2/k1", "z-b-c/k2"]);
}

/// A folder whose path holds a space, `(`, `)`, `,` or `=` is written in double quotes, and the contracts keep their verdicts.
///
/// Scenario: for each of the five characters, the root `app` under a folder whose name holds it; `app.a` imports `app.b`, which a contract forbids, so that its rule stands in the local file of `app/a`, and a `layers` contract on the container `app`.
///
/// Expected behavior:
/// - each migration is written, and each contract keeps compat's verdict, the first broken and the second kept;
/// - the unit at the container is matched by its path in double quotes.
#[test]
fn a_path_that_holds_a_character_that_ends_a_word_is_quoted() {
    for character in [' ', '(', ')', ',', '='] {
        let top = format!("odd{character}dir");
        let paths: Vec<String> = [
            "__init__.py",
            "a/__init__.py",
            "a/x.py",
            "b/__init__.py",
            "b/y.py",
        ]
        .iter()
        .map(|path| format!("{top}/app/{path}"))
        .collect();
        let modules = ["app", "app.a", "app.a.x", "app.b", "app.b.y"];
        let files: Vec<(&str, Option<&str>)> = paths
            .iter()
            .zip(modules)
            .map(|(path, module)| (path.as_str(), Some(module)))
            .collect();
        let (from, to) = (format!("{top}/app/a/x.py"), format!("{top}/app/b/y.py"));
        let snapshot = tree(&files, &[(&from, &to, Loads::AtImport)]);
        let file = "[importlinter]\nroot_package = app\n\n[importlinter:contract:apart]\nname = Apart\ntype = forbidden\nsource_modules =\n    app.a\nforbidden_modules =\n    app.b\n\n[importlinter:contract:stack]\nname = Stack\ntype = layers\ncontainers =\n    app\nlayers =\n    a\n    b\n";

        let (compat, native, migration) = judged(&snapshot, &[top.as_str()], file);

        assert_eq!(compat, [Some(true), Some(false)], "{top}");
        assert_eq!(native, compat, "{top}");
        let root = written(&migration, "ordy.toml");
        assert!(
            root.contains(&format!("Text(\"\\\"//{top}/app\\\"\")")),
            "{root}"
        );
    }
}

/// An exception stands in the local file of its rule's folder where its imported end lies there, though its importing end does not.
///
/// Scenario: a library `lib.pay` that only `app.gateway` may import, and `app.domain`, which imports it too, an import that the contract ignores as design.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it;
/// - its rule and the exception stand in the local file of `lib/pay`.
#[test]
fn an_exception_stands_where_its_imported_end_lies() {
    let files: [File; 6] = [
        ("app/__init__.py", Some("app")),
        ("app/gateway.py", Some("app.gateway")),
        ("app/domain.py", Some("app.domain")),
        ("lib/__init__.py", Some("lib")),
        ("lib/pay/__init__.py", Some("lib.pay")),
        ("lib/pay/client.py", Some("lib.pay.client")),
    ];
    let imports: [Import; 2] = [
        ("app/gateway.py", "lib/pay/client.py", Loads::AtImport),
        ("app/domain.py", "lib/pay/client.py", Loads::AtImport),
    ];
    let snapshot = tree(&files, &imports);
    let file = "[importlinter]\nroot_packages =\n    app\n    lib\n\n[importlinter:contract:only]\nname = Only\ntype = protected\nprotected_modules =\n    lib.pay\nallowed_importers =\n    app.gateway\nignore_imports =\n    # design: the domain pays\n    app.domain -> lib.pay.client\n";

    let (compat, native, migration) = judged(&snapshot, &["."], file);

    assert_eq!(compat, [Some(false)]);
    assert_eq!(native, compat);
    let local = written(&migration, "lib/pay/ordy.toml");
    assert!(
        local.contains("exceptions") && local.contains("//app/domain.py"),
        "{local}"
    );
}

/// An accept with no owner in its note is owed by the deepest unit that holds its importing end.
///
/// Scenario: a container `app`, a unit by its layers; the children of `app`, units of an `acyclic_siblings` contract; and a contract that `app.core.x` never reaches `lib`, whose rule stands in the local file of `app`, with the import of `lib.y` by `app.core.x` ignored as debt.
///
/// Expected behavior:
/// - each contract is kept, as compat keeps it;
/// - the accept is owed by `app-2/core`, the unit of `app/core` that the siblings' match makes, not by `app`, the unit around it.
#[test]
fn an_accept_is_owed_by_the_deepest_unit_of_its_importing_end() {
    let files: [File; 7] = [
        ("app/__init__.py", Some("app")),
        ("app/core/__init__.py", Some("app.core")),
        ("app/core/x.py", Some("app.core.x")),
        ("app/web/__init__.py", Some("app.web")),
        ("lib/__init__.py", Some("lib")),
        ("lib/y.py", Some("lib.y")),
        ("lib/z.py", Some("lib.z")),
    ];
    let snapshot = tree(&files, &[("app/core/x.py", "lib/y.py", Loads::AtImport)]);
    let file = "[importlinter]\nroot_packages =\n    app\n    lib\n\n[importlinter:contract:stack]\nname = Stack\ntype = layers\ncontainers =\n    app\nlayers =\n    web\n    core\n\n[importlinter:contract:sib]\nname = Sib\ntype = acyclic_siblings\nancestors =\n    app\ndepth = 0\n\n[importlinter:contract:rule]\nname = Rule\ntype = forbidden\nsource_modules =\n    app.core.x\nforbidden_modules =\n    lib\nignore_imports =\n    # debt: moves later\n    app.core.x -> lib.y\n";

    let (compat, native, migration) = judged(&snapshot, &["."], file);

    assert_eq!(compat, [Some(false); 3]);
    assert_eq!(native, compat);
    let local = written(&migration, "app/ordy.toml");
    assert!(
        local.contains("accept") && local.contains("Text(\"app-2/core\")"),
        "{local}"
    );
}

/// A debt is kept where it hides a breach, alone or as one without which the others hide fewer, and dropped where another route still breaks its rule.
///
/// Scenario: `app.a` reaches `lib.x` through `app.b` and through `app.c`, and `lib.y` through `app.e` alone; a contract forbids it with `app.b -> lib.x` ignored as debt; another with `app.b -> lib.x`, `app.c -> lib.x` and `app.e -> lib.y` ignored as debt.
///
/// Expected behavior:
/// - the first is broken and the second kept, as compat judges them;
/// - the first's debt hides no breach, so it is dropped `masks_no_breach`; the second's three are each kept, the last hiding a breach alone and the first two one together, one accept for each breach.
#[test]
fn a_debt_that_hides_no_breach_is_dropped() {
    let files: [File; 8] = [
        ("app/__init__.py", Some("app")),
        ("app/a.py", Some("app.a")),
        ("app/b.py", Some("app.b")),
        ("app/c.py", Some("app.c")),
        ("app/e.py", Some("app.e")),
        ("lib/__init__.py", Some("lib")),
        ("lib/x.py", Some("lib.x")),
        ("lib/y.py", Some("lib.y")),
    ];
    let imports: [Import; 6] = [
        ("app/a.py", "app/b.py", Loads::AtImport),
        ("app/a.py", "app/c.py", Loads::AtImport),
        ("app/a.py", "app/e.py", Loads::AtImport),
        ("app/b.py", "lib/x.py", Loads::AtImport),
        ("app/c.py", "lib/x.py", Loads::AtImport),
        ("app/e.py", "lib/y.py", Loads::AtImport),
    ];
    let snapshot = tree(&files, &imports);
    let contract = |id: &str, ignores: &str| {
        format!(
            "\n[importlinter:contract:{id}]\nname = {id}\ntype = forbidden\nsource_modules =\n    app.a\nforbidden_modules =\n    lib\nignore_imports =\n    # debt: owed\n{ignores}"
        )
    };
    let file = [
        "[importlinter]\nroot_packages =\n    app\n    lib\n".to_owned(),
        contract("one", "    app.b -> lib.x\n"),
        contract(
            "all",
            "    app.b -> lib.x\n    app.c -> lib.x\n    app.e -> lib.y\n",
        ),
    ]
    .concat();

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!(compat, [Some(true), Some(false)]);
    assert_eq!(native, compat);
    let left: Vec<(Cause, &str)> = migration
        .left
        .iter()
        .map(|left| (left.cause, left.contract.as_str()))
        .collect();
    assert_eq!(left, [(Cause::MasksNoBreach, "one")]);
    assert_eq!(
        (migration.ignores.accepts, migration.ignores.dropped),
        (2, 1)
    );
}

/// Every finding of the declarations that refuses the check breaks the contracts that it is about, or every contract where it is about none.
///
/// Scenario: the migration of a contract kept, its configuration given a `[[units]]` whose match names nothing.
///
/// Expected behavior:
/// - the contract is folded broken.
#[test]
fn a_finding_that_refuses_the_check_breaks_the_fold() {
    let files: [File; 3] = [
        ("app/__init__.py", Some("app")),
        ("app/a.py", Some("app.a")),
        ("app/b.py", Some("app.b")),
    ];
    let snapshot = tree(&files, &[]);
    let file = "[importlinter]\nroot_package = app\n\n[importlinter:contract:apart]\nname = Apart\ntype = independence\nmodules =\n    app.a\n    app.b\n";
    let (compat, native, mut migration) = judged(&snapshot, &["."], file);
    let ghost = Table {
        line: 900,
        entries: vec![Entry {
            key: "match".to_owned(),
            line: 901,
            value: Value::Text("ghost/here".to_owned()),
        }],
    };
    let root = migration
        .files
        .iter_mut()
        .find(|written| written.file == "ordy.toml");
    if let Some(root) = root {
        let units = root
            .document
            .entries
            .iter_mut()
            .find(|entry| entry.key == "units");
        match units.map(|entry| &mut entry.value) {
            Some(Value::List(tables)) => tables.push((900, Value::Table(ghost))),
            _ => root.document.entries.push(Entry {
                key: "units".to_owned(),
                line: 900,
                value: Value::List(vec![(900, Value::Table(ghost))]),
            }),
        }
    }
    let graph = graph::Graph::<graph::Head>::of(&snapshot);

    let refolded = folded(&graph, &migration);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    let broken: Vec<Option<bool>> = refolded
        .unwrap_or_default()
        .iter()
        .map(|folded| folded.broken)
        .collect();
    assert_eq!(broken, [Some(true)]);
}

/// Of debts that hide a breach together, one is dropped at a time, against those still kept, so that deleting every ignore listed `masks_no_breach` leaves compat's verdict as it was.
///
/// Scenario: `app.a` reaches `lib.x` through `app.r1` and `app.h1`, and through `app.r2` and `app.h2`; a contract forbids it with `app.r1 -> app.h1`, `app.h1 -> lib.x` and `app.h2 -> lib.x` ignored as debt; then the same contract with the ignores listed `masks_no_breach` deleted.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it;
/// - `app.r1 -> app.h1` alone is listed `masks_no_breach`, and with it deleted compat still keeps the contract.
#[test]
fn debts_that_hide_a_breach_together_are_never_both_dropped() {
    let files: [File; 8] = [
        ("app/__init__.py", Some("app")),
        ("app/a.py", Some("app.a")),
        ("app/r1.py", Some("app.r1")),
        ("app/r2.py", Some("app.r2")),
        ("app/h1.py", Some("app.h1")),
        ("app/h2.py", Some("app.h2")),
        ("lib/__init__.py", Some("lib")),
        ("lib/x.py", Some("lib.x")),
    ];
    let imports: [Import; 6] = [
        ("app/a.py", "app/r1.py", Loads::AtImport),
        ("app/a.py", "app/r2.py", Loads::AtImport),
        ("app/r1.py", "app/h1.py", Loads::AtImport),
        ("app/r2.py", "app/h2.py", Loads::AtImport),
        ("app/h1.py", "lib/x.py", Loads::AtImport),
        ("app/h2.py", "lib/x.py", Loads::AtImport),
    ];
    let snapshot = tree(&files, &imports);
    let ignores = ["app.r1 -> app.h1", "app.h1 -> lib.x", "app.h2 -> lib.x"];
    let file = |ignores: &[&str]| {
        let ignores: String = ignores
            .iter()
            .flat_map(|ignore| ["    ", ignore, "\n"])
            .collect();
        format!(
            "[importlinter]\nroot_packages =\n    app\n    lib\n\n[importlinter:contract:d]\nname = D\ntype = forbidden\nsource_modules =\n    app.a\nforbidden_modules =\n    lib\nignore_imports =\n    # debt: cut\n{ignores}"
        )
    };

    let (compat, native, migration) = judged(&snapshot, &["."], &file(&ignores));
    let dropped: Vec<&str> = migration
        .left
        .iter()
        .filter(|left| left.cause == Cause::MasksNoBreach)
        .map(|left| left.what.as_str())
        .collect();
    let kept: Vec<&str> = ignores
        .iter()
        .copied()
        .filter(|ignore| !dropped.contains(ignore))
        .collect();
    let (followed, _, _) = judged(&snapshot, &["."], &file(&kept));

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    assert_eq!(dropped, ["app.r1 -> app.h1"]);
    assert_eq!(followed, [Some(false)]);
}

/// A debt that hides a breach alone is kept, though another debt hides the same breach.
///
/// Scenario: `app.a` reaches `lib.x` through `app.h` alone; a contract forbids it with `app.a -> app.h` and `app.h -> lib.x` both ignored as debt, each of which cuts the one route.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it;
/// - neither debt is dropped.
#[test]
fn a_debt_that_hides_a_breach_alone_is_kept() {
    let files: [File; 5] = [
        ("app/__init__.py", Some("app")),
        ("app/a.py", Some("app.a")),
        ("app/h.py", Some("app.h")),
        ("lib/__init__.py", Some("lib")),
        ("lib/x.py", Some("lib.x")),
    ];
    let imports: [Import; 2] = [
        ("app/a.py", "app/h.py", Loads::AtImport),
        ("app/h.py", "lib/x.py", Loads::AtImport),
    ];
    let snapshot = tree(&files, &imports);
    let file = "[importlinter]\nroot_packages =\n    app\n    lib\n\n[importlinter:contract:d]\nname = D\ntype = forbidden\nsource_modules =\n    app.a\nforbidden_modules =\n    lib\nignore_imports =\n    # debt: cut\n    app.a -> app.h\n    app.h -> lib.x\n";

    let (compat, native, migration) = judged(&snapshot, &["."], file);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    assert!(
        migration
            .left
            .iter()
            .all(|left| left.cause != Cause::MasksNoBreach)
    );
}

/// A rule whose folder two tables of units make a unit stands in the local file above it, since a local file there would declare it of each unit and judge it twice.
///
/// Scenario: an `acyclic_siblings` contract on the shop, whose match makes `shop/a` a unit, a `layers` contract on the container `shop.a`, whose table makes it one too, and a contract that `shop.a` never reaches the library, broken by `shop.a.x`.
///
/// Expected behavior:
/// - the first two are kept and the third contract broken, as compat judges them;
/// - its rule stands in the shop's local file, not in `shop/a`'s.
#[test]
fn a_folder_that_two_tables_make_a_unit_holds_no_rule() {
    let files: [File; 8] = [
        ("shop/__init__.py", Some("shop")),
        ("shop/a/__init__.py", Some("shop.a")),
        ("shop/a/w.py", Some("shop.a.w")),
        ("shop/a/x.py", Some("shop.a.x")),
        ("shop/b/__init__.py", Some("shop.b")),
        ("shop/b/y.py", Some("shop.b.y")),
        ("lib/__init__.py", Some("lib")),
        ("lib/z.py", Some("lib.z")),
    ];
    let snapshot = tree(&files, &[("shop/a/x.py", "lib/z.py", Loads::AtImport)]);
    let file = "[importlinter]\nroot_packages =\n    shop\n    lib\n\n[importlinter:contract:one]\nname = One\ntype = acyclic_siblings\nancestors =\n    shop\ndepth = 0\n\n[importlinter:contract:two]\nname = Two\ntype = layers\ncontainers =\n    shop.a\nlayers =\n    w\n    x\n\n[importlinter:contract:never]\nname = Never\ntype = forbidden\nsource_modules =\n    shop.a\nforbidden_modules =\n    lib\n";

    let (compat, native, migration) = judged(&snapshot, &["."], file);

    assert_eq!(
        (compat.clone(), native),
        (vec![Some(false), Some(false), Some(true)], compat)
    );
    assert_eq!(written(&migration, "shop/a/ordy.toml"), "");
    assert!(written(&migration, "shop/ordy.toml").contains("forbid"));
}

/// A rule whose folder a match of units already makes a unit stands in that unit's local file, and no second table makes the folder a unit.
///
/// Scenario: an `acyclic_siblings` contract on the shop, which makes `shop/a` a unit of its match, and a contract that `shop.a` never reaches the library, broken by `shop.a.x`.
///
/// Expected behavior:
/// - the siblings are kept and the second contract broken, as compat judges them;
/// - the root declares no unit matched at `//shop/a`.
#[test]
fn a_folder_that_a_match_makes_a_unit_takes_no_second_table() {
    let files: [File; 7] = [
        ("shop/__init__.py", Some("shop")),
        ("shop/a/__init__.py", Some("shop.a")),
        ("shop/a/x.py", Some("shop.a.x")),
        ("shop/b/__init__.py", Some("shop.b")),
        ("shop/b/y.py", Some("shop.b.y")),
        ("lib/__init__.py", Some("lib")),
        ("lib/z.py", Some("lib.z")),
    ];
    let snapshot = tree(&files, &[("shop/a/x.py", "lib/z.py", Loads::AtImport)]);
    let file = "[importlinter]\nroot_packages =\n    shop\n    lib\n\n[importlinter:contract:one]\nname = One\ntype = acyclic_siblings\nancestors =\n    shop\ndepth = 0\n\n[importlinter:contract:never]\nname = Never\ntype = forbidden\nsource_modules =\n    shop.a\nforbidden_modules =\n    lib\n";

    let (compat, native, migration) = judged(&snapshot, &["."], file);

    assert_eq!(
        (compat.clone(), native),
        (vec![Some(false), Some(true)], compat)
    );
    let root = written(&migration, "ordy.toml");
    assert!(!root.contains("Text(\"//shop/a\")"), "{root}");
    assert!(written(&migration, "shop/a/ordy.toml").contains("forbid"));
}
