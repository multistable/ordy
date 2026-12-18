// SPDX-License-Identifier: MIT OR Apache-2.0
//! Codebases drawn as trees of packages under one or several roots, and each as a graph of the engine.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Builder, Certainty, Kind, Loads, Snapshot};
use model::draft::Modules;
use model::graph as drawn;
use model::laws::{Mix, Random, edge};

/// The roots that a codebase is drawn under, of which the last stands in a
/// package of the first.
const ROOTS: [&str; 4] = ["", "src/", "packages/one/", "shop/plugins/"];

/// The names of folders and modules: one private, and two that a selector's
/// text reads as words.
const NAMES: [&str; 7] = ["shop", "sales", "api", "cart", "_inner", "self", "union"];

/// A codebase: its graph, as the model holds it and as the engine does, and the module names of its files.
pub(super) struct Codebase {
    /// Its graph of the engine, frozen.
    pub(super) frozen: Snapshot,
    /// Its graph, its test files of their kind.
    pub(super) graph: model::Graph,
    /// Its files' module names, of those that have one.
    pub(super) modules: Modules,
}

/// Gives `files` the modules of the package at `folder`, beneath the root
/// `root`: its `__init__.py` two times in three, and up to three children,
/// each a module, a stub, a test file, a file that no import names, or a
/// package `deep` levels deep at most.
fn package(random: &mut Random, files: &mut Modules, root: &str, folder: &str, deep: usize) {
    let mut give = |path: String, module: &str| {
        let module = module.strip_prefix(root).unwrap_or(module);
        files.insert(path, module.replace('/', "."));
    };
    if !folder.is_empty() && !random.one_in(3) {
        give(format!("{folder}/__init__.py"), folder);
    }
    let within = |name: &str| match folder {
        "" => format!("{root}{name}"),
        _ => format!("{folder}/{name}"),
    };
    let mut below = Vec::new();
    for _ in 0..=random.below(3) {
        let child = within(random.pick(&NAMES).copied().unwrap_or_default());
        match random.below(8) {
            0..=2 => give(format!("{child}.py"), &child),
            3 => give(format!("{child}.pyi"), &child),
            4 => give(within("test_all.py"), &within("test_all")),
            5 => give(within("run-me.py"), ""),
            _ => below.push(child),
        }
    }
    for child in below.into_iter().filter(|_| deep > 0) {
        package(random, files, root, &child, deep - 1);
    }
}

/// Returns a codebase of one root once in two, and of up to three otherwise,
/// with up to fourteen edges between its files, each as the model's laws
/// draw one: certain or possible, of any hop word and mechanism; and none
/// where what is drawn makes no graph.
pub(super) fn codebase(random: &mut Random) -> Option<Codebase> {
    let mut files = Modules::new();
    let roots = if random.one_in(2) {
        1
    } else {
        1 + random.below(3)
    };
    for _ in 0..roots {
        let root = random.pick(&ROOTS).copied().unwrap_or_default();
        let deep = random.below(4);
        package(random, &mut files, root, "", deep);
    }
    let paths: Vec<String> = files.keys().cloned().collect();
    let mut edges: BTreeMap<(String, String), drawn::Edge> = BTreeMap::new();
    for _ in 0..random.below(15) {
        let (Some(from), Some(to)) = (random.pick(&paths), random.pick(&paths)) else {
            continue;
        };
        if from != to {
            let edge = edge(random, from, to, Mix::Mixed);
            edges.insert((from.clone(), to.clone()), edge);
        }
    }
    let tests = paths.iter().filter(|path| path.ends_with("test_all.py"));
    let tests = tests.cloned().collect();
    files.retain(|_, module| !module.is_empty());
    let graph = model::Graph::new(paths, edges.into_values().collect(), Vec::new());
    let graph = graph.ok()?.with_tests(tests).ok()?;
    Some(Codebase {
        frozen: frozen(&graph, &files)?,
        graph,
        modules: files,
    })
}

/// Returns `graph`, whose files' module names are `modules`, given to a
/// builder of the engine and frozen; none where the engine refuses it.
fn frozen(graph: &model::Graph, modules: &Modules) -> Option<Snapshot> {
    let mut builder = Builder::default();
    let tests: BTreeSet<&String> = graph.tests().iter().collect();
    for path in graph.files() {
        let test = tests.contains(path);
        builder.file(path, if test { Kind::Test } else { Kind::Source });
        if let Some(module) = modules.get(path) {
            builder.module(path, module);
            for (dot, _) in module.match_indices('.') {
                builder.package(module.get(..dot).unwrap_or_default());
            }
        }
    }
    for edge in graph.edges() {
        let certainty = match edge.certainty {
            drawn::Certainty::Certain => Certainty::Certain,
            drawn::Certainty::Possible => Certainty::Possible,
        };
        let loads = match edge.loads {
            drawn::Loads::AtImport => Loads::AtImport,
            drawn::Loads::Later => Loads::Later,
            drawn::Loads::ForTypes => Loads::ForTypes,
        };
        builder.edge(
            &edge.from,
            &edge.to,
            certainty,
            loads,
            &edge.mechanism,
            None,
        );
    }
    builder.freeze().ok()
}
