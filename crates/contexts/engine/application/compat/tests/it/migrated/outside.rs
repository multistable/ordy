// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a migration declares a forbid whose second set holds an external package, which lies in no unit: a rule of a local file speaks only of pairs with an end in its unit (15.5 of `docs/spec/rules.md`), so one with no such end is found `outside`, judged on no graph, and refuses the check.

use graph::{Loads, Snapshot};

use super::{File, Import, judged, tree, written};

/// Returns a tree of two root packages, `app` and `tests`, whose one module `app.client` imports the external package `fastapi`.
fn two_roots() -> Snapshot {
    let files: [File; 8] = [
        ("app/__init__.py", Some("app")),
        ("app/client.py", Some("app.client")),
        ("app/store.py", Some("app.store")),
        ("app/web.py", Some("app.web")),
        ("app/a/__init__.py", Some("app.a")),
        ("app/a/b.py", Some("app.a.b")),
        ("tests/__init__.py", Some("tests")),
        ("tests/web.py", Some("tests.web")),
    ];
    let imports: [Import; 1] = [("app/client.py", "fastapi", Loads::AtImport)];
    tree(&files, &imports)
}

/// Returns the contract file whose one contract is of the type `kind`, each of `keys` a list of modules.
fn file(kind: &str, keys: [(&str, &[&str]); 2]) -> String {
    let mut text = format!(
        "[importlinter]\nroot_packages =\n    app\n    tests\ninclude_external_packages = True\n\n[importlinter:contract:library]\nname = Library\ntype = {kind}\n"
    );
    for (key, modules) in keys {
        text.push_str(key);
        text.push_str(" =\n");
        for module in modules {
            text.push_str("    ");
            text.push_str(module);
            text.push('\n');
        }
    }
    text
}

/// Returns the contract file that forbids `forbidden` to `sources`.
fn forbids(sources: &[&str], forbidden: &[&str]) -> String {
    let keys = [
        ("source_modules", sources),
        ("forbidden_modules", forbidden),
    ];
    file("forbidden", keys)
}

/// Returns each choice of one or more of `modules`.
fn choices<'m>(modules: &[&'m str]) -> Vec<Vec<&'m str>> {
    let mut chosen: Vec<Vec<&str>> = vec![Vec::new()];
    for module in modules {
        let with: Vec<Vec<&str>> = chosen
            .iter()
            .map(|held| held.iter().copied().chain([*module]).collect())
            .collect();
        chosen.extend(with);
    }
    chosen.retain(|held| !held.is_empty());
    chosen
}

/// A forbid whose sources stand in two root packages is declared at the top where it forbids an external package too, and in the local file of the folder that holds its second set where it forbids that folder's modules alone.
///
/// Scenario: `app.web` and `tests.web` are forbidden three sets in turn: `fastapi` and `app.store`; `app.store` alone; and `fastapi` alone.
///
/// Expected behavior:
/// - each contract is kept, as compat keeps it;
/// - the first and the third are declared in `ordy.toml`, the second in `app/ordy.toml`, each as one rule.
#[test]
fn a_forbid_of_an_external_package_from_two_roots_is_declared_at_the_top() {
    let snapshot = two_roots();
    let members: [(&[&str], &str); 3] = [
        (&["fastapi", "app.store"], "ordy.toml"),
        (&["app.store"], "app/ordy.toml"),
        (&["fastapi"], "ordy.toml"),
    ];

    for (forbidden, at) in members {
        let given = forbids(&["app.web", "tests.web"], forbidden);

        let (compat, native, migration) = judged(&snapshot, &["."], &given);

        assert_eq!(compat, [Some(false)], "{forbidden:?}");
        assert_eq!(native, compat, "{forbidden:?}");
        let rules: Vec<usize> = migration
            .contracts
            .iter()
            .map(|contract| contract.rules.len())
            .collect();
        assert_eq!(rules, [1], "{forbidden:?}");
        assert!(written(&migration, at).contains("forbid"), "{forbidden:?}");
    }
}

/// A forbid keeps its verdict wherever its ends stand, so that no rule that a migration writes is declared where it has no end.
///
/// Scenario: each choice of one source or more of `app.web`, `app.a.b` and `tests.web`, forbidden each choice of one or more of the external `fastapi`, `app.store`, `app.client` and `tests`; `app.client` alone imports anything, `fastapi`.
///
/// Expected behavior:
/// - each of the 105 contracts keeps its verdict once migrated, a rule found outside its unit being folded as a breach; but that of `tests.web` to `tests` alone, which is not migrated, since import-linter judges no pair of it.
#[test]
fn a_forbid_keeps_its_verdict_wherever_its_ends_stand() {
    let snapshot = two_roots();
    let mut differing = Vec::new();
    let mut held = 0;
    for sources in choices(&["app.web", "app.a.b", "tests.web"]) {
        for forbidden in choices(&["fastapi", "app.store", "app.client", "tests"]) {
            let (compat, native, _) = judged(&snapshot, &["."], &forbids(&sources, &forbidden));
            held += 1;
            if native != compat {
                differing.push(format!(
                    "{sources:?} to {forbidden:?}: {compat:?}, {native:?}"
                ));
            }
        }
    }

    let unsaid = "[\"tests.web\"] to [\"tests\"]: [Some(false)], [None]";
    assert_eq!((differing, held), (vec![unsaid.to_owned()], 105));
}

/// A protected contract keeps its verdict wherever its modules stand: it becomes a forbid for each of them, or one forbid for them all where the allowed importers cover each, from every other file of both root packages.
///
/// Scenario: each choice of one or more of the external `fastapi`, `app.store` and `tests.web` protected; `app.client` or `app.web` allowed to import them, alone and beside the protected modules; `app.client` alone imports anything, `fastapi`.
///
/// Expected behavior:
/// - each of the 28 contracts keeps its verdict once migrated, a rule found outside its unit being folded as a breach;
/// - those that protect `fastapi` and do not allow `app.client` are broken, and no other is.
#[test]
fn a_protected_contract_keeps_its_verdict_wherever_its_modules_stand() {
    let snapshot = two_roots();
    let mut differing = Vec::new();
    let mut held = 0;
    for protected in choices(&["fastapi", "app.store", "tests.web"]) {
        for (importer, beside) in [
            ("app.client", false),
            ("app.client", true),
            ("app.web", false),
            ("app.web", true),
        ] {
            let covering = protected.iter().copied().filter(|_| beside);
            let allowed: Vec<&str> = covering.chain([importer]).collect();
            let keys = [
                ("protected_modules", &protected[..]),
                ("allowed_importers", &allowed[..]),
            ];
            let (compat, native, _) = judged(&snapshot, &["."], &file("protected", keys));
            let breaks = protected.contains(&"fastapi") && importer == "app.web";
            held += 1;
            if native != compat || compat != [Some(breaks)] {
                differing.push(format!(
                    "{protected:?} to {allowed:?}: {compat:?}, {native:?}"
                ));
            }
        }
    }

    assert_eq!((differing, held), (Vec::<String>::new(), 28));
}
