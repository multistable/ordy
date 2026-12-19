// SPDX-License-Identifier: MIT OR Apache-2.0
//! The module graph of a codebase's files: the modules that grimp's finder names in the root packages found on the path, the imports between their files, and a squashed module for each external package where it is asked for (7.1 to 7.3 of `docs/spec/compat.md`).

use graph::{Builder, Certainty, Graph, Head, Kind, Loads, Snapshot};
use ordy_compat::{Externals, ModuleGraph, Scope, TypeChecking};

/// Returns the graph of a codebase whose package `shop` stands in `src`,
/// beside a module `tools`, with two files whose names grimp's finder
/// names no module by, and a copy of one of its modules outside the path:
/// `shop.cart` imports `shop` possibly, and the external package `attrs`.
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
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// The module graph holds the modules that grimp's finder names in the root packages on the path, a squashed module for each external package where asked, and each import between them followed as certain.
///
/// Scenario: the package `shop` in `src`, holding `cart.py`, `cart.v2.py` and `.cart.py`, with a copy of `cart.py` outside the path and `tools.py` beside the package; read with the external packages and without them.
///
/// Expected behavior:
/// - with them, the modules are `attrs`, squashed, `shop` and `shop.cart`, which imports both: a name with a second dot or opening with one is no module;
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
        missing.err(),
        Some("Could not find package 'nothing' in your Python path.".to_owned())
    );
}
