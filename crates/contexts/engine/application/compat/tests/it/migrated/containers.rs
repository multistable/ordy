// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `layers` contract's containers migrated: a unit with the contract's layers only where its structural rules, which judge the source files, judge what compat judges on the head, and else compat's own forbids, with an exhaustive set that leaves out what compat finds undeclared and nothing that the head does not hold.

use graph::Loads;
use ordy_compat::{Cause, Migration};

use super::{File, Import, judged, tree, written};

/// The files of an application of two layers, `web` above `domain`, under
/// the container `app`.
const APP: [File; 5] = [
    ("app/__init__.py", Some("app")),
    ("app/web/__init__.py", Some("app.web")),
    ("app/web/views.py", Some("app.web.views")),
    ("app/domain/__init__.py", Some("app.domain")),
    ("app/domain/model.py", Some("app.domain.model")),
];

/// Returns `APP` with `more`.
fn app(more: &[File]) -> Vec<File> {
    APP.iter().chain(more).copied().collect()
}

/// Returns the contract file of one `layers` contract on the container
/// `app`, with `layers`, top first, and `more` of its options.
fn layered(layers: &[&str], more: &str) -> String {
    let layers: String = layers
        .iter()
        .flat_map(|layer| ["    ", layer, "\n"])
        .collect();
    format!(
        "[importlinter]\nroot_package = app\n\n[importlinter:contract:stack]\nname = Stack\ntype = layers\ncontainers =\n    app\nlayers =\n{layers}{more}"
    )
}

/// Returns whether `migration` wrote its contract as a unit's layers.
fn united(migration: &Migration) -> bool {
    migration
        .contracts
        .iter()
        .flat_map(|contract| &contract.rules)
        .any(|rule| rule.contains("/layers/"))
}

/// A container whose structural rules would judge other files than compat is written as compat's own forbids, and keeps its verdict.
///
/// Scenario: the application, its domain holding a script in a folder with no `__init__.py` that imports the web, which compat's walk does not name; and its domain holding a test that imports the web, which compat names and a structural rule, judging the source files, does not.
///
/// Expected behavior:
/// - the first is kept and the second broken, as compat judges them;
/// - neither is a unit's layers: each is forbids, which name compat's universe.
#[test]
fn a_container_whose_rules_would_judge_other_files_is_written_as_forbids() {
    let script = tree(
        &app(&[("app/domain/scripts/seed.py", None)]),
        &[(
            "app/domain/scripts/seed.py",
            "app/web/views.py",
            Loads::AtImport,
        )],
    );
    let test: [Import; 1] = [(
        "app/domain/test_model.py",
        "app/web/views.py",
        Loads::AtImport,
    )];
    let tested = tree(
        &app(&[("app/domain/test_model.py", Some("app.domain.test_model"))]),
        &test,
    );
    let file = layered(&["web", "domain"], "");

    let (compat, native, migration) = judged(&script, &["."], &file);
    let (compat_test, native_test, migration_test) = judged(&tested, &["."], &file);

    assert_eq!(
        (compat.clone(), compat_test.clone()),
        (vec![Some(false)], vec![Some(true)])
    );
    assert_eq!((native, native_test), (compat, compat_test));
    assert!(!united(&migration) && !united(&migration_test));
}

/// An exhaustive container's set excepts each child on the head that needs no layer, compat's walk naming it or not, and lists each of `exhaustive_ignores` that the head does not hold.
///
/// Scenario: the application with a `cli` module, exhaustive with `cli` and `legacy` ignored, `legacy` absent; and the same with a folder `scripts` with no `__init__.py` below the container.
///
/// Expected behavior:
/// - both are kept, as compat keeps them, and no finding of the declarations refuses either;
/// - the first is a unit whose set excepts `cli` alone; the second is forbids, with an open unit and no layers, whose set excepts `cli`, `scripts` and the layers' children;
/// - each lists `app.legacy` as `optional_absent`.
#[test]
fn an_exhaustive_set_excepts_what_the_head_holds_and_lists_what_it_does_not() {
    let cli: [File; 1] = [("app/cli.py", Some("app.cli"))];
    let plain = tree(&app(&cli), &[]);
    let scripted = tree(&app(&[cli[0], ("app/scripts/seed.py", None)]), &[]);
    let file = layered(
        &["web", "domain"],
        "exhaustive = True\nexhaustive_ignores =\n    cli\n    legacy\n",
    );

    let (compat, native, migration) = judged(&plain, &["."], &file);
    let (compat_scripted, native_scripted, scripts) = judged(&scripted, &["."], &file);

    assert_eq!(
        (compat.clone(), compat_scripted.clone()),
        (vec![Some(false)], vec![Some(false)])
    );
    assert_eq!((native, native_scripted), (compat, compat_scripted));
    assert!(united(&migration) && !united(&scripts));
    let root = written(&migration, "ordy.toml");
    assert!(root.contains("[(0, Text(\"cli\"))]"), "{root}");
    let root = written(&scripts, "ordy.toml");
    assert!(
        root.contains(
            "[(0, Text(\"cli\")), (0, Text(\"domain\")), (0, Text(\"scripts\")), (0, Text(\"web\"))]"
        ),
        "{root}"
    );
    for migrated in [&migration, &scripts] {
        let left: Vec<(Cause, &str)> = migrated
            .left
            .iter()
            .map(|left| (left.cause, left.what.as_str()))
            .collect();
        assert_eq!(left, [(Cause::OptionalAbsent, "app.legacy")]);
    }
}

/// A dotted layer of an exhaustive contract declares no child in compat, so its first part, which holds a layer natively, is said by compat's forbids and an exhaustive set that leaves it out.
///
/// Scenario: the application with `core.domain` for `domain`, exhaustive; and the same with `core` among `exhaustive_ignores`.
///
/// Expected behavior:
/// - the first is broken, `core` undeclared, and the second kept, as compat judges them;
/// - the first is forbids, its set not excepting `core`, and the second a unit's layers.
#[test]
fn a_dotted_layer_of_an_exhaustive_contract_keeps_its_verdict() {
    let files: [File; 6] = [
        ("app/__init__.py", Some("app")),
        ("app/web/__init__.py", Some("app.web")),
        ("app/web/views.py", Some("app.web.views")),
        ("app/core/__init__.py", Some("app.core")),
        ("app/core/domain/__init__.py", Some("app.core.domain")),
        ("app/core/domain/model.py", Some("app.core.domain.model")),
    ];
    let snapshot = tree(&files, &[]);
    let dotted = layered(&["web", "core.domain"], "exhaustive = True\n");
    let ignored = layered(
        &["web", "core.domain"],
        "exhaustive = True\nexhaustive_ignores =\n    core\n",
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &dotted);
    let (compat_ignored, native_ignored, unit) = judged(&snapshot, &["."], &ignored);

    assert_eq!(
        (compat.clone(), compat_ignored.clone()),
        (vec![Some(true)], vec![Some(false)])
    );
    assert_eq!((native, native_ignored), (compat, compat_ignored));
    assert!(!united(&migration) && united(&unit));
}

/// The top level of a container's layers, where its peers are independent, makes a rule of each peer, which an ignored import between them sets aside.
///
/// Scenario: the application with an `api` beside the web at the top, `web | api` over `domain`, the web's package importing the api's routes, an import that the contract ignores as design.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it;
/// - it is a unit's layers, with the rule of each top peer, and the web's has the exception.
#[test]
fn an_ignored_import_between_top_peers_is_set_aside() {
    let files = app(&[
        ("app/api/__init__.py", Some("app.api")),
        ("app/api/routes.py", Some("app.api.routes")),
    ]);
    let snapshot = tree(
        &files,
        &[("app/web/__init__.py", "app/api/routes.py", Loads::AtImport)],
    );
    let file = layered(
        &["web | api", "domain"],
        "ignore_imports =\n    # design: the web shows the api\n    app.web -> app.api.routes\n",
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!(compat, [Some(false)]);
    assert_eq!(native, compat);
    let rules: Vec<&str> = migration
        .contracts
        .iter()
        .flat_map(|contract| &contract.rules)
        .map(String::as_str)
        .collect();
    assert_eq!(
        rules,
        ["app/layers/web", "app/layers/api", "app/layers/domain"]
    );
    assert_eq!(migration.ignores.exceptions, 1);
}
