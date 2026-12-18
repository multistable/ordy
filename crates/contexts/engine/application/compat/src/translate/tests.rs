// SPDX-License-Identifier: MIT OR Apache-2.0
//! The modules that a side names a file or an external package by, looked up by its own module and the packages above it, held to the plain reading: each module of the side asked in turn whether the node is of it (5.1 of `docs/spec/compat.md`).

use graph::{Builder, Graph, Head, Kind, Loads, Node, Point, Snapshot};

use super::Among;
use crate::modules::{Modules, Scope};

/// Returns the graph of the package `shop`, its package `shop.web`, the
/// module `shop.web.views`, the module `shop.db` and the module `shop.web.db`, the views
/// importing the external packages `requests` and `google`.
fn shop() -> Snapshot {
    let mut builder = Builder::default();
    for (path, name) in [
        ("shop/__init__.py", "shop"),
        ("shop/web/__init__.py", "shop.web"),
        ("shop/web/views.py", "shop.web.views"),
        ("shop/web/db.py", "shop.web.db"),
        ("shop/db.py", "shop.db"),
    ] {
        builder.file(path, Kind::Source);
        builder.module(path, name);
    }
    builder.external("shop/web/views.py", "requests", Loads::AtImport, None);
    builder.external("shop/web/views.py", "google", Loads::AtImport, None);
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// A side names each file and each external package by the modules that the plain reading asks in turn, in either scope.
///
/// Scenario: on the graph of the shop, the side of `shop` and `shop.web` as packages, `shop.web.views` and `shop.db` as modules, and `requests` and `google.cloud`; and the same names, each in the other scope.
///
/// Expected behavior:
/// - for every file and every external package, the side names exactly the modules of it that each of its modules, asked in turn, says that the node is of, in the order of their names;
/// - in the first side, `shop/web/views.py` is named by `shop`, `shop.web` and `shop.web.views`, `shop/web/db.py` by `shop` and `shop.web` and not by `shop.db`, and `requests` by itself.
#[test]
fn a_side_names_a_node_by_the_modules_that_the_plain_reading_finds() {
    let snapshot = shop();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let modules = Modules::of(&graph, &["shop".to_owned()], Point::Mentioned);
    let names = [
        ("shop", Scope::Package),
        ("shop.web", Scope::Package),
        ("shop.web.views", Scope::Module),
        ("shop.db", Scope::Module),
        ("requests", Scope::Package),
        ("google.cloud", Scope::Package),
    ];
    let turned = names.map(|(name, scope)| {
        let other = match scope {
            Scope::Package => Scope::Module,
            Scope::Module => Scope::Package,
        };
        (name, other)
    });
    let nodes: Vec<Node<Head>> = graph
        .files()
        .map(Node::File)
        .chain(graph.externals().map(Node::External))
        .collect();
    let of_file = |side: &Among, path: &str| -> Vec<String> {
        let file = graph.file(path).map(Node::File);
        file.map_or_else(Vec::new, |node| side.naming(&modules, node))
    };

    for listed in [names, turned] {
        let side = Among::of(listed.map(|(name, scope)| (name.to_owned(), scope)));
        let mut sorted = listed;
        sorted.sort();
        for node in &nodes {
            let plain: Vec<String> = sorted
                .iter()
                .filter(|(name, scope)| match node {
                    Node::File(file) => modules.of_module(*file, name, *scope),
                    Node::External(package) => graph
                        .external_name(*package)
                        .is_some_and(|own| own == *name || own.starts_with(&format!("{name}."))),
                })
                .map(|(name, _)| (*name).to_owned())
                .collect();
            assert_eq!(
                side.naming(&modules, *node),
                plain,
                "{node:?} of {listed:?}"
            );
        }
    }
    let side = Among::of(names.map(|(name, scope)| (name.to_owned(), scope)));
    let requests = graph.external("requests").map(Node::External);
    assert_eq!(
        of_file(&side, "shop/web/views.py"),
        ["shop", "shop.web", "shop.web.views"]
    );
    assert_eq!(of_file(&side, "shop/web/db.py"), ["shop", "shop.web"]);
    assert_eq!(
        requests.map(|node| side.naming(&modules, node)),
        Some(vec!["requests".to_owned()])
    );
}
