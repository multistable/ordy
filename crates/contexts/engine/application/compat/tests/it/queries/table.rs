// SPDX-License-Identifier: MIT OR Apache-2.0
//! The module graph of a codebase's files: the modules that grimp's finder names in the root packages found on the path, the imports between their files, and a squashed module for each external package where it is asked for (7.1 to 7.3 of `docs/spec/compat.md`).

use std::num::NonZeroU32;

use graph::{Builder, Certainty, Fails, Graph, Head, Kind, Loads, Means, Snapshot};
use ordy_compat::{Externals, ModuleGraph, Scope, TypeChecking, Unbuilt, Unqueried};

/// Returns the graph of a codebase whose package `shop` stands in `src`,
/// beside a module `tools`, with two files whose names grimp's finder
/// names no module by, and a copy of one of its modules outside the path:
/// `shop.cart` imports `shop` possibly, and the external package `attrs`,
/// loads `httpx` by a call and declares that it loads `yaml`.
#[expect(
    clippy::unwrap_used,
    reason = "a graph that a test draws and that does not build fails the test, as an assertion does: only the tests draw one"
)]
fn codebase() -> Snapshot {
    let mut builder = Builder::default();
    for (path, module) in [
        ("src/shop/__init__.py", Some("shop")),
        ("src/shop/cart.py", Some("shop.cart")),
        ("src/shop/cart.v2.py", None),
        ("src/shop/.cart.py", None),
        ("shop/cart.py", None),
        ("src/tools.py", Some("tools")),
    ] {
        builder.file(path, Kind::Source);
        if let Some(module) = module {
            builder.module(path, module);
        }
    }
    builder.edge(
        "src/shop/cart.py",
        "src/shop/__init__.py",
        Certainty::Possible,
        Loads::AtImport,
        "import statement",
        None,
    );
    builder.external("src/shop/cart.py", "attrs", Loads::AtImport, None);
    for (package, means) in [("httpx", Means::Call), ("yaml", Means::Declaration)] {
        builder.external_by("src/shop/cart.py", package, (Loads::AtImport, means), None);
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// The module graph holds the modules that grimp's finder names in the root packages on the path, a squashed module for each external package that a statement names where asked, and each import between them followed as certain.
///
/// Scenario: the package `shop` in `src`, holding `cart.py`, `cart.v2.py` and `.cart.py`, with a copy of `cart.py` outside the path and `tools.py` beside the package; `cart.py` imports `attrs` by a statement, loads `httpx` by a call and declares that it loads `yaml`; read with the external packages and without them.
///
/// Expected behavior:
/// - with them, the modules are `attrs`, squashed, `shop` and `shop.cart`, which imports both: a name with a second dot or opening with one is no module, and nor is a package that a call or a declaration alone names;
/// - without them, `shop` and `shop.cart`, which imports `shop`;
/// - a root package not on the path is refused in import-linter's words.
#[test]
fn the_module_graph_holds_the_modules_that_the_finder_names_in_the_root_packages() {
    let snapshot = codebase();
    let graph = Graph::<Head>::of(&snapshot);
    let folders = ["src".to_owned()];
    let packages = ["shop".to_owned()];
    let read =
        |externals| ModuleGraph::of(&graph, &folders, &packages, (externals, TypeChecking::Kept));

    let with = read(Externals::Squashed).map(|modules| {
        let imported = modules
            .imported_by("shop.cart", Scope::Module)
            .map(|names| names.join(" "));
        (
            modules.modules().join(" "),
            modules.squashed("attrs"),
            imported,
        )
    });
    let without = read(Externals::Left).map(|modules| {
        let imported = modules
            .imported_by("shop.cart", Scope::Module)
            .map(|names| names.join(" "));
        (modules.modules().join(" "), imported)
    });
    let missing = ModuleGraph::of(
        &graph,
        &folders,
        &["nothing".to_owned()],
        (Externals::Squashed, TypeChecking::Kept),
    );

    assert_eq!(
        with,
        Ok((
            "attrs shop shop.cart".to_owned(),
            Some(true),
            Ok("attrs shop".to_owned())
        ))
    );
    assert_eq!(
        without,
        Ok(("shop shop.cart".to_owned(), Ok("shop".to_owned())))
    );
    assert_eq!(
        missing.err().map(|unbuilt| (unbuilt.to_string(), unbuilt)),
        Some((
            "Could not find package 'nothing' in your Python path.".to_owned(),
            Unbuilt::Missing("nothing".to_owned())
        ))
    );
}

/// A root package that is a module, or that stands inside a regular package, builds no graph, each refused by its cause: in import-linter's words, or the program's where import-linter has none.
///
/// Scenario: the module `tools` and the package `shop.sub`, which stands inside the regular package `shop`, each named as the root package.
///
/// Expected behavior:
/// - `tools` is refused as a module;
/// - `shop.sub` as a package inside a regular one.
#[test]
fn a_root_package_that_is_a_module_or_stands_in_a_regular_package_builds_no_graph() {
    let mut builder = Builder::default();
    for (path, module) in [
        ("src/shop/__init__.py", "shop"),
        ("src/shop/sub/__init__.py", "shop.sub"),
        ("src/tools.py", "tools"),
    ] {
        builder.file(path, Kind::Source);
        builder.module(path, module);
    }
    let snapshot = Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap();
    let graph = Graph::<Head>::of(&snapshot);
    let refused = |root: &str| {
        ModuleGraph::of(
            &graph,
            &["src".to_owned()],
            &[root.to_owned()],
            (Externals::Left, TypeChecking::Kept),
        )
        .err()
        .map(|unbuilt| (unbuilt.to_string(), unbuilt))
    };

    assert_eq!(
        refused("tools"),
        Some((
            "'tools' is a module, not a package. root_packages should only contain packages (directories with __init__.py), not individual .py files.".to_owned(),
            Unbuilt::Module("tools".to_owned())
        ))
    );
    assert_eq!(
        refused("shop.sub"),
        Some((
            "'shop.sub' is not a top level package: the package above it is a regular one."
                .to_owned(),
            Unbuilt::Inside("shop.sub".to_owned())
        ))
    );
}

/// Returns the graph of a package `app` in `src`, with a module `core`,
/// whose `__init__.py` names, at line 40, a version module that a build
/// writes and the tree does not hold, as `core.py` does at line 3; and a
/// package `lib`, whose `__init__.py` names `lib.gone`, which is not there.
#[expect(
    clippy::unwrap_used,
    reason = "a graph that a test draws and that does not build fails the test, as an assertion does: only the tests draw one"
)]
fn versioned() -> Snapshot {
    let mut builder = Builder::default();
    for (path, module) in [
        ("src/app/__init__.py", "app"),
        ("src/app/core.py", "app.core"),
        ("src/lib/__init__.py", "lib"),
    ] {
        builder.file(path, Kind::Source);
        builder.module(path, module);
    }
    let version = "app._build.helpers.version";
    let fails = Fails::default();
    builder.missing(
        "src/app/__init__.py",
        version,
        Loads::AtImport,
        NonZeroU32::new(40),
        fails,
    );
    builder.missing(
        "src/app/core.py",
        version,
        Loads::AtImport,
        NonZeroU32::new(3),
        fails,
    );
    builder.missing(
        "src/lib/__init__.py",
        "lib.gone",
        Loads::ForTypes,
        NonZeroU32::new(5),
        fails,
    );
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// A module's import of itself is kept where grimp reads one: a name that the tree does not hold, read to the module itself, one part below it, or, with external packages, within its root package; and only where the import is followed.
///
/// Scenario: the package `app`, whose `__init__.py` names a version module that a build writes, at line 40, as `core.py` does, and `lib`, whose `__init__.py` names `lib.gone` for type checking only; read with external packages and without, and with the imports for type checking excluded.
///
/// Expected behavior:
/// - with external packages, `app` imports itself, at line 40, and `app.core` imports `app`; `lib` imports itself; three imports in all, and a direct import of `app` by itself exists as modules;
/// - as a package, `app` imports nothing outside itself;
/// - without external packages, the version module is no import, and `lib` still imports itself: one import;
/// - with the imports for type checking excluded, `lib` imports nothing.
#[test]
fn a_module_s_import_of_itself_is_kept_where_grimp_reads_one() {
    let snapshot = versioned();
    let graph = Graph::<Head>::of(&snapshot);
    let folders = ["src".to_owned()];
    let packages = ["app".to_owned(), "lib".to_owned()];
    let read = |options| ModuleGraph::of(&graph, &folders, &packages, options);
    let with = read((Externals::Squashed, TypeChecking::Kept)).map(|modules| {
        (
            modules
                .importing("app", Scope::Module)
                .map(|names| names.join(" ")),
            modules.line("app", "app"),
            modules
                .imported_by("lib", Scope::Module)
                .map(|names| names.join(" ")),
            modules.count_imports(),
            modules.direct_import_exists(("app", "app"), Scope::Module),
            modules
                .imported_by("app", Scope::Package)
                .map(|names| names.join(" ")),
        )
    });
    let without = read((Externals::Left, TypeChecking::Kept)).map(|modules| {
        (
            modules.count_imports(),
            modules.direct_import_exists(("app", "app"), Scope::Module),
        )
    });
    let typed =
        read((Externals::Left, TypeChecking::Excluded)).map(|modules| modules.count_imports());

    assert_eq!(
        with,
        Ok((
            Ok("app app.core".to_owned()),
            Some(NonZeroU32::new(40)),
            Ok("lib".to_owned()),
            3,
            Ok(true),
            Ok(String::new()),
        ))
    );
    assert_eq!(without, Ok((1, Ok(false))));
    assert_eq!(typed, Ok(0));
    assert_eq!(
        read((Externals::Squashed, TypeChecking::Kept))
            .map(|modules| modules.direct_import_exists(("app", "app"), Scope::Package))
            .ok(),
        Some(Err(Unqueried::Shared))
    );
}
