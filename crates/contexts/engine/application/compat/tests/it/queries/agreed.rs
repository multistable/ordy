// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where both readings of layers apply, every layer present, none closed and one container, the dependencies that grimp's query finds are the pairs that import-linter's `layers` contract breaks (7.12 and 4.3 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

use graph::{Graph, Head, InTurn, Point};
use ordy_compat::{Given, Layer, ModuleGraph, check_modules, options};

use crate::cases::{Listed, built};

/// The modules: a container of three layers, the middle one of two
/// independent siblings, each layer a package of one module, and a module
/// beside them.
const MODULES: [&str; 10] = [
    "app",
    "app.high",
    "app.high.a",
    "app.left",
    "app.left.b",
    "app.right",
    "app.right.c",
    "app.low",
    "app.low.d",
    "app.util",
];

/// The contract of the same layers, in the INI form.
const CONTRACT: &str = "[importlinter]\nroot_package = app\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\ncontainers =\n    app\nlayers =\n    high\n    left | right\n    low\n";

/// How many graphs are drawn, and how many imports each holds.
const DRAWN: (u64, usize) = (96, 7);

/// Returns the imports of the graph of `seed`: `DRAWN.1` pairs of two
/// modules, drawn by a generator of fixed constants, so that each run draws
/// the same graphs.
fn imports(seed: u64) -> Vec<(String, String)> {
    let mut state = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap_or_default() % MODULES.len()
    };
    let mut drawn = Vec::new();
    while drawn.len() < DRAWN.1 {
        let (from, to) = (next(), next());
        if let (Some(from), Some(to)) = (MODULES.get(from), MODULES.get(to))
            && from != to
        {
            drawn.push(((*from).to_owned(), (*to).to_owned()));
        }
    }
    drawn
}

/// Returns the graph of `imports` among [`MODULES`].
fn listed(imports: Vec<(String, String)>) -> Listed {
    Listed {
        modules: MODULES.iter().map(|name| (*name).to_owned()).collect(),
        externals: Vec::new(),
        imports,
    }
}

/// Returns the pairs, importer and imported, that the contract breaks on
/// the graph of `imports`.
#[expect(
    clippy::unwrap_used,
    reason = "a contract that does not read, or a check that refuses it, fails the test, as an assertion does: only the test writes it"
)]
fn breaches(imports: &[(String, String)]) -> BTreeSet<(String, String)> {
    let snapshot = built(&listed(imports.to_vec()));
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let read = options(&Given::Ini(CONTRACT.to_owned())).unwrap().unwrap();
    let report = check_modules(&graph, &read, &InTurn).unwrap();
    report
        .contracts
        .iter()
        .flat_map(|contract| contract.pairs.iter())
        .map(|pair| (pair.importer.clone(), pair.imported.clone()))
        .collect()
}

/// Returns the dependencies, importer and imported, that grimp's query
/// finds for the same layers on the graph of `imports`.
#[expect(
    clippy::unwrap_used,
    reason = "a query that the graph refuses fails the test, as an assertion does: the layers name no module twice and their container is held"
)]
fn dependencies(imports: &[(String, String)]) -> BTreeSet<(String, String)> {
    let graph = ModuleGraph::read(built(&listed(imports.to_vec())), Point::Mentioned);
    let layer = |modules: &[&str]| Layer {
        modules: modules.iter().map(|module| (*module).to_owned()).collect(),
        independent: true,
        closed: false,
    };
    let layers = [layer(&["high"]), layer(&["left", "right"]), layer(&["low"])];
    graph
        .illegal_for_layers(&layers, &["app".to_owned()])
        .unwrap()
        .into_iter()
        .map(|dependency| (dependency.importer, dependency.imported))
        .collect()
}

/// Where both readings of layers apply, grimp's query and import-linter's contract find the same pairs.
///
/// Scenario: 96 graphs of seven imports each, drawn among the modules of a
/// container of the layers `high`, `left | right` and `low`, each layer a
/// package of one module, and a module beside them; on each, the layers'
/// dependencies are asked of the module graph, and the contract of the same
/// layers is checked.
///
/// Expected behavior:
/// - on every graph, the dependencies, by importer and imported, are the
///   pairs that the contract breaks;
/// - at least one graph in four breaks the contract, so that the test
///   compares pairs, and not empty sets alone.
#[test]
fn where_both_readings_of_layers_apply_the_query_s_dependencies_are_the_contract_s_breaches() {
    let mut differing = Vec::new();
    let mut broken = 0;
    for seed in 0..DRAWN.0 {
        let drawn = imports(seed);
        let (found, breached) = (dependencies(&drawn), breaches(&drawn));
        broken += usize::from(!breached.is_empty());
        if found != breached {
            differing.push((seed, found, breached));
        }
    }

    assert_eq!(differing, Vec::new());
    assert!(
        broken * 4 >= usize::try_from(DRAWN.0).unwrap_or_default(),
        "{broken}"
    );
}
