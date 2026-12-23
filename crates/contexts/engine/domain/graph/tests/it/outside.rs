// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a frozen graph keeps beside its files' edges, held to what was drawn: what each dotted name gives, the edges into external packages, and the missing imports.

use std::collections::BTreeSet;

use fastrand::Rng;
use ordy_graph::{External, Given, Graph, Head, Loads, Means, Snapshot};

use crate::drawn::{content, entry, hop_word};

/// Returns each dotted name of `graph` that gives something, in order,
/// once with each file that it gives, by its path, or once with none for
/// a package with no file.
fn given(graph: &Graph<'_, Head>) -> Vec<(String, Option<String>)> {
    let path = |file| graph.path(file).unwrap_or_default().to_owned();
    let named = |(name, given): (&str, Given<Head>)| {
        let files = graph.files_of(given).into_iter();
        let files: Vec<Option<String>> = match given {
            Given::Package | Given::Nothing => vec![None],
            Given::File(_) | Given::Several(_) => files.map(|file| Some(path(file))).collect(),
        };
        let name = name.to_owned();
        files.into_iter().map(move |file| (name.clone(), file))
    };
    graph.given().flat_map(named).collect()
}

/// What a frozen graph keeps of names and of the outside is what was drawn, each once and in its order.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, each with a module name for some files, up to 2 further dotted names that give a file or a package with no file, the parent of each name as a package with no file where nothing else gives it, up to 6 edges into three external packages and up to 5 missing imports, each a name as it is written or a name from the top that gives nothing under a first part that gives something, some given twice; each is given to a builder in a shuffled order, and the snapshot's bytes are copied and opened.
///
/// Expected behavior:
/// - the dotted names that give something are the module names and the further names drawn, in their order, each with the file drawn for it or a package with no file, and each asked alone gives the same;
/// - the external packages are the import roots drawn, in their order, each once;
/// - the edges from each file into external packages are those drawn for it, by their import root, then their hop word and then their means, each once;
/// - the edges into each external package are those from each file that go into it, by their file, then their hop word and then their means;
/// - the missing imports of each file are those drawn for it, by their name and then their hop word, each once, and the graph counts them all.
#[test]
fn what_a_frozen_graph_keeps_of_names_and_of_the_outside_is_what_was_drawn() {
    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let order = content.order(&mut rng);
        let kept = content.frozen(&order, &mut rng).unwrap().into_bytes();

        let snapshot = Snapshot::open(kept).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let path = |file| graph.path(file).unwrap().to_owned();
        let given = given(&graph);
        let own = content
            .modules
            .iter()
            .map(|(path, name)| (name.clone(), Some(path.clone())));
        let drawn: BTreeSet<_> = content.given.iter().cloned().chain(own).collect();
        assert_eq!(given, drawn.into_iter().collect::<Vec<_>>(), "seed {seed}");
        for (name, expected) in &given {
            let alone = graph.files_of(graph.gives(name)).into_iter().map(path);
            let alone: Vec<String> = alone.collect();
            let held = expected.as_ref().is_none_or(|file| alone.contains(file));
            assert_eq!(
                (held, alone.is_empty()),
                (true, expected.is_none()),
                "seed {seed}: {name}"
            );
        }
        let roots: Vec<&str> = graph
            .externals()
            .map(|id| graph.import_root(id).unwrap())
            .collect();
        let drawn: BTreeSet<&str> = content.externals.iter().map(|(_, root, _)| *root).collect();
        assert_eq!(roots, drawn.into_iter().collect::<Vec<_>>(), "seed {seed}");
        for package in graph.externals() {
            let into: Vec<External<Head>> = graph.externals_to(package).collect();
            let from: Vec<External<Head>> = graph
                .files()
                .flat_map(|file| graph.externals_from(file))
                .filter(|edge| edge.package == package)
                .collect();
            assert_eq!(into, from, "seed {seed}: {package:?}");
        }
        let mut missing = 0;
        for file in graph.files() {
            let of_file = path(file);
            let root = |edge: &External<Head>| graph.import_root(edge.package).unwrap();
            let entering: Vec<(&str, (Loads, Means))> = graph
                .externals_from(file)
                .map(|edge| (root(&edge), (edge.loads, edge.means)))
                .collect();
            let drawn = content
                .externals
                .iter()
                .filter(|(path, _, _)| *path == of_file);
            let drawn: BTreeSet<_> = drawn
                .map(|(_, root, drawn)| (*root, entry(*drawn)))
                .collect();
            assert_eq!(
                entering,
                drawn.into_iter().collect::<Vec<_>>(),
                "seed {seed}: {of_file}"
            );
            let kept: Vec<(&str, Loads)> = graph
                .missing_from(file)
                .map(|import| (import.name, import.loads))
                .collect();
            let drawn = content
                .missing
                .iter()
                .filter(|(path, _, _)| *path == of_file);
            let drawn: BTreeSet<_> = drawn
                .map(|(_, name, loads)| (*name, hop_word(*loads)))
                .collect();
            assert_eq!(
                kept,
                drawn.into_iter().collect::<Vec<_>>(),
                "seed {seed}: {of_file}"
            );
            missing += kept.len();
        }
        assert_eq!(graph.missing_count(), missing, "seed {seed}");
    }
}
