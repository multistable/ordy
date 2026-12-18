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

/// Contracts that give the same pattern share one match of units.
///
/// Scenario: the application, its web holding a model too; a contract whose containers are `app.*`, with the layers `views` and `model`, and one that the modules `app.*` are independent.
///
/// Expected behavior:
/// - both are kept, as compat keeps them;
/// - the root declares one match, `//app/*`, which holds the first's layers and whose units the second's rule names.
#[test]
fn contracts_of_one_pattern_share_one_match() {
    let snapshot = tree(&app(&[("app/web/model.py", Some("app.web.model"))]), &[]);
    let file = "[importlinter]\nroot_package = app\n\n[importlinter:contract:stack]\nname = Stack\ntype = layers\ncontainers =\n    app.*\nlayers =\n    (views)\n    (model)\n\n[importlinter:contract:apart]\nname = Apart\ntype = independence\nmodules =\n    app.*\n";

    let (compat, native, migration) = judged(&snapshot, &["."], file);

    assert_eq!(compat, [Some(false); 2]);
    assert_eq!(native, compat);
    let root = written(&migration, "ordy.toml");
    assert_eq!(root.matches("Text(\"//app/*\")").count(), 1, "{root}");
}

/// An exhaustive container's set excepts each child on the head that needs no layer, compat's walk naming it or not, and lists each of `exhaustive_ignores` that the head does not hold.
///
/// Scenario: the application with a `cli` module, exhaustive with `cli` and `legacy` ignored, `legacy` absent; and the same with a folder `scripts` with no `__init__.py` below the container, and a test in the domain that imports the web, which a unit's layers do not judge.
///
/// Expected behavior:
/// - the first is kept and the second broken, as compat judges them, and no finding of the declarations refuses either;
/// - the first is a unit whose set excepts `cli` alone; the second is forbids, with an open unit and no layers, whose set excepts `cli`, `scripts` and the layers' children;
/// - each lists `legacy`, as the contract writes it, as `optional_absent`.
#[test]
fn an_exhaustive_set_excepts_what_the_head_holds_and_lists_what_it_does_not() {
    let cli: [File; 1] = [("app/cli.py", Some("app.cli"))];
    let plain = tree(&app(&cli), &[]);
    let scripted = tree(
        &app(&[
            cli[0],
            ("app/domain/test_model.py", Some("app.domain.test_model")),
            ("app/scripts/seed.py", None),
        ]),
        &[(
            "app/domain/test_model.py",
            "app/web/views.py",
            Loads::AtImport,
        )],
    );
    let file = layered(
        &["web", "domain"],
        "exhaustive = True\nexhaustive_ignores =\n    cli\n    legacy\n",
    );

    let (compat, native, migration) = judged(&plain, &["."], &file);
    let (compat_scripted, native_scripted, scripts) = judged(&scripted, &["."], &file);

    assert_eq!(
        (compat.clone(), compat_scripted.clone()),
        (vec![Some(false)], vec![Some(true)])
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
        assert_eq!(left, [(Cause::OptionalAbsent, "legacy")]);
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

/// Nested containers of one exhaustive contract each judge their own children, and a module under the inner one that compat finds undeclared is no child of the outer one.
///
/// Scenario: the application holding a container `inner` with layers `web` and `domain` and a module `stray` in none; one exhaustive contract on `app` and `app.inner`, with the layers `web`, `domain` and `(inner)`.
///
/// Expected behavior:
/// - the contract is migrated and broken, as compat breaks it, by `app.inner.stray`.
#[test]
fn a_nested_container_s_undeclared_module_is_its_own() {
    let snapshot = tree(
        &app(&[
            ("app/inner/__init__.py", Some("app.inner")),
            ("app/inner/web/__init__.py", Some("app.inner.web")),
            ("app/inner/domain/__init__.py", Some("app.inner.domain")),
            ("app/inner/stray.py", Some("app.inner.stray")),
        ]),
        &[],
    );
    let file = "[importlinter]\nroot_package = app\n\n[importlinter:contract:stack]\nname = Stack\ntype = layers\ncontainers =\n    app\n    app.inner\nlayers =\n    web\n    domain\n    (inner)\nexhaustive = True\n";

    let (compat, native, migration) = judged(&snapshot, &["."], file);

    assert_eq!((compat.clone(), native), (vec![Some(true)], compat));
    assert!(
        migration
            .left
            .iter()
            .all(|left| left.cause != Cause::NotMigrated)
    );
}

/// A child that stands as a stub alone is named as a module is, without its suffix, in the exhaustive set that leaves it out.
///
/// Scenario: the application with a stub `stub.pyi`, the module `app.stub`, which an exhaustive contract ignores.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it.
#[test]
fn a_stub_child_is_left_out_by_its_module_s_name() {
    let snapshot = tree(&app(&[("app/stub.pyi", Some("app.stub"))]), &[]);
    let file = layered(
        &["web", "domain"],
        "exhaustive = True\nexhaustive_ignores =\n    stub\n",
    );

    let (compat, native, _) = judged(&snapshot, &["."], &file);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
}

/// A unit that holds an exhaustive set alone is taken: another contract on its container is written as forbids, and both keep their verdicts.
///
/// Scenario: an exhaustive contract on `app` whose one layer is absent, so that its unit holds no layer and finds both children undeclared; then a contract with the layers `web` and `domain` on `app`.
///
/// Expected behavior:
/// - the first is broken and the second kept, as compat judges them;
/// - the second is not a unit's layers.
#[test]
fn a_unit_with_an_exhaustive_set_alone_is_taken() {
    let snapshot = tree(&APP, &[]);
    let file = format!(
        "{}\n[importlinter:contract:plain]\nname = Plain\ntype = layers\ncontainers =\n    app\nlayers =\n    web\n    domain\n",
        layered(&["(gone)"], "exhaustive = True\n")
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!(
        (compat.clone(), native),
        (vec![Some(true), Some(false)], compat)
    );
    assert!(!united(&migration));
}

/// The words of an exhaustive contract are written for its unit's layers and for its exhaustive set alike.
///
/// Scenario: an exhaustive contract on `app`, with a comment above its section.
///
/// Expected behavior:
/// - the root file holds the comment twice: as `why` of the layers and of the exhaustive set.
#[test]
fn an_exhaustive_set_keeps_its_contract_s_words() {
    let snapshot = tree(&APP, &[]);
    let file = layered(&["web", "domain"], "exhaustive = True\n").replace(
        "[importlinter:contract:stack]",
        "# The web stays on top.\n[importlinter:contract:stack]",
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    let root = written(&migration, "ordy.toml");
    assert_eq!(root.matches("The web stays on top.").count(), 2, "{root}");
}

/// A root whose name is a word of a selector is matched from the top, and its contract keeps its verdict.
///
/// Scenario: the root package `files`, a container with the layers `web` and `domain`, its domain importing its web.
///
/// Expected behavior:
/// - the migration writes the unit's match as `//files`;
/// - the contract is broken, as compat breaks it.
#[test]
fn a_root_named_as_a_word_of_a_selector_is_matched_from_the_top() {
    let files: [File; 5] = [
        ("files/__init__.py", Some("files")),
        ("files/web/__init__.py", Some("files.web")),
        ("files/web/views.py", Some("files.web.views")),
        ("files/domain/__init__.py", Some("files.domain")),
        ("files/domain/model.py", Some("files.domain.model")),
    ];
    let up: Import = (
        "files/domain/model.py",
        "files/web/views.py",
        Loads::AtImport,
    );
    let snapshot = tree(&files, &[up]);
    let file = layered(&["web", "domain"], "exhaustive = True\n")
        .replace("root_package = app", "root_package = files")
        .replace("    app\nlayers", "    files\nlayers");

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!((compat.clone(), native), (vec![Some(true)], compat));
    let root = written(&migration, "ordy.toml");
    assert!(root.contains("Text(\"//files\")"), "{root}");
}

/// A child that an exhaustive set must leave out and that no `except` can name, as a word of a selector, leaves its contract not migrated, with why.
///
/// Scenario: the application with a package `files`, which an exhaustive contract ignores.
///
/// Expected behavior:
/// - the contract is kept by compat and not migrated, its reason naming `files`.
#[test]
fn a_child_that_no_except_can_name_leaves_its_contract_not_migrated() {
    let snapshot = tree(&app(&[("app/files/__init__.py", Some("app.files"))]), &[]);
    let file = layered(
        &["web", "domain"],
        "exhaustive = True\nexhaustive_ignores =\n    files\n",
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!((compat, native), (vec![Some(false)], vec![None]));
    let why = migration
        .contracts
        .first()
        .map(|contract| format!("{:?}", contract.state));
    assert!(
        why.as_deref().is_some_and(|why| why.contains("files")),
        "{why:?}"
    );
}

/// A route that leaves the files that compat walks and comes back through a walked file outside the container makes the container's rules judge other files than compat: it is written as forbids, and keeps its verdict.
///
/// Scenario: the application's domain imports a library outside the root, which imports a module of the application outside both layers, which imports the web.
///
/// Expected behavior:
/// - the contract is kept, as compat keeps it, and is not a unit's layers.
#[test]
fn a_route_out_and_back_through_a_walked_file_is_judged_as_compat_judges_it() {
    let snapshot = tree(
        &app(&[
            ("app/other.py", Some("app.other")),
            ("lib/__init__.py", None),
            ("lib/a.py", None),
        ]),
        &[
            ("app/domain/model.py", "lib/a.py", Loads::AtImport),
            ("lib/a.py", "app/other.py", Loads::AtImport),
            ("app/other.py", "app/web/views.py", Loads::AtImport),
        ],
    );
    let file = layered(&["web", "domain"], "");

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!((compat.clone(), native), (vec![Some(false)], compat));
    assert!(!united(&migration));
}

/// A child that reads as a selector, and not as its own path, as `self` does, cannot be named in `except` either, and leaves its contract not migrated.
///
/// Scenario: the application with a package `self`, which an exhaustive contract ignores.
///
/// Expected behavior:
/// - the contract is kept by compat and not migrated, its reason naming `self`.
#[test]
fn a_child_that_reads_as_a_selector_leaves_its_contract_not_migrated() {
    let snapshot = tree(&app(&[("app/self/__init__.py", Some("app.self"))]), &[]);
    let file = layered(
        &["web", "domain"],
        "exhaustive = True\nexhaustive_ignores =\n    self\n",
    );

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!((compat, native), (vec![Some(false)], vec![None]));
    let why = migration
        .contracts
        .first()
        .map(|contract| format!("{:?}", contract.state));
    assert!(
        why.as_deref().is_some_and(|why| why.contains("`self`")),
        "{why:?}"
    );
}

/// Where a container's rules would judge other files than compat, its exhaustive set must leave out its layers too, and a layer that no `except` can name leaves the contract not migrated, saying so.
///
/// Scenario: the application with the layers `files` and `domain`, under an exhaustive contract, and a test in the domain that imports the files, which a unit's layers do not judge.
///
/// Expected behavior:
/// - the contract is broken by compat and not migrated, its reason saying that the exhaustive set must leave out `files`, which no `except` can name.
#[test]
fn a_layer_that_no_except_can_name_says_why() {
    let files: [File; 4] = [
        ("app/__init__.py", Some("app")),
        ("app/files/__init__.py", Some("app.files")),
        ("app/domain/__init__.py", Some("app.domain")),
        ("app/domain/test_m.py", Some("app.domain.test_m")),
    ];
    let snapshot = tree(
        &files,
        &[(
            "app/domain/test_m.py",
            "app/files/__init__.py",
            Loads::AtImport,
        )],
    );
    let file = layered(&["files", "domain"], "exhaustive = True\n");

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!((compat, native), (vec![Some(true)], vec![None]));
    let why = migration
        .contracts
        .first()
        .map(|contract| format!("{:?}", contract.state));
    let said = "must leave out its child `files`, which no `except` can name";
    assert!(
        why.as_deref().is_some_and(|why| why.contains(said)),
        "{why:?}"
    );
}
