// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of an overlay on drawn graphs and overlays: a frozen graph given back to a builder, an overlay that assumes nothing, an overlay against a freeze of the graph that it assumes, and against the reference model.

use std::collections::BTreeSet;

use fastrand::Rng;
use ordy_graph::{Graph, Head, Kind, Overlay, Snapshot};

use super::assumed::{Assumed, assumed, given_whole, model_edges, modelled, once, renamed};
use super::rebuilt::{lined, rebuilt, recomputed};
use crate::drawn::content;

/// How many graphs each test draws, from the seeds 0 up to this.
const SEEDS: u64 = 300;

/// How many overlays each test draws over each graph.
const OVERLAYS: usize = 4;

/// A frozen graph given back to a builder as it reads freezes to its own bytes.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, each edge, edge into an external package and missing import with a line drawn or none, and frozen; each is read back whole, its files and kinds, its edges with their lines, its units, its module names, what each dotted name gives, its edges into external packages and its missing imports with their lines, given to a builder, and frozen again.
///
/// Expected behavior:
/// - each freeze again gives the graph's own bytes.
#[test]
fn a_frozen_graph_given_back_to_a_builder_freezes_to_its_own_bytes() {
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let snapshot = lined(&content(&mut rng), &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let again = rebuilt(&graph, &Assumed::default(), &BTreeSet::new())
            .unwrap()
            .freeze()
            .unwrap();

        assert_eq!(again.as_bytes(), snapshot.as_bytes(), "seed {seed}");
    }
}

/// An overlay that assumes nothing writes the graph's own bytes.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, with lines drawn, and frozen; each is overlaid by an overlay that assumes nothing.
///
/// Expected behavior:
/// - the overlay assumes nothing;
/// - each snapshot written is the graph's own bytes.
#[test]
fn an_overlay_that_assumes_nothing_writes_the_graph_s_own_bytes() {
    let nothing = Overlay::default();
    assert!(nothing.is_empty());
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let snapshot = lined(&content(&mut rng), &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let overlaid = graph.overlaid(&nothing).unwrap();

        assert_eq!(overlaid.as_bytes(), snapshot.as_bytes(), "seed {seed}");
    }
}

/// An overlay writes, byte for byte, what a freeze writes of the graph that it assumes.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, with lines drawn, and frozen; over each, 4 overlays are drawn by `assumed`, of cuts, imports added and files added, the paths added before, between and after the graph's. Each overlay is written, and the graph that it assumes is given again to a builder, less the edges cut, with the imports and the files added, and frozen.
///
/// Expected behavior:
/// - the snapshot that the overlay writes is the bytes of the freeze;
/// - the bytes open, as the same bytes.
#[test]
fn an_overlay_writes_what_a_freeze_of_the_graph_that_it_assumes_writes() {
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let snapshot = lined(&content(&mut rng), &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for drawn in 0..OVERLAYS {
            let assumed = assumed(&graph, &mut rng);

            let overlaid = graph.overlaid(&assumed.overlay().unwrap()).unwrap();
            let frozen = recomputed(&graph, &assumed).unwrap().unwrap();
            let opened = Snapshot::open(overlaid.as_bytes().to_vec()).unwrap();

            assert_eq!(
                overlaid.as_bytes(),
                frozen.as_bytes(),
                "seed {seed}, overlay {drawn}: {assumed:?}"
            );
            assert_eq!(opened, overlaid, "seed {seed}, overlay {drawn}");
        }
    }
}

/// An overlay that gives files' edges and edges into external packages whole writes, byte for byte, what a freeze of the graph that it assumes writes.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, with lines drawn, and frozen; over each, 4 overlays are drawn by `given_whole`: those of `assumed`, with one or two files, the graph's or added, each given up to four edges whole, to the graph's files or to paths added, each with a certainty, a hop word, a label (one of the graph's, or one that sorts before or after them) and a line drawn; and at most one file given up to three edges into external packages whole, each into one of the graph's packages or one that sorts before or after them, with a hop word and a line drawn. Each overlay is written, and the graph that it assumes is given again to a builder, less the edges cut and every edge, or edge into an external package, of a file whose edges, or edges into them, are given whole, with those given, the imports and the files added, and frozen.
///
/// Expected behavior:
/// - the snapshot that the overlay writes is the bytes of the freeze;
/// - the bytes open, as the same bytes.
#[test]
fn an_overlay_that_gives_files_edges_whole_writes_what_a_freeze_writes() {
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let snapshot = lined(&content(&mut rng), &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for drawn in 0..OVERLAYS {
            let assumed = given_whole(&graph, &mut rng);

            let overlaid = graph.overlaid(&assumed.overlay().unwrap()).unwrap();
            let frozen = recomputed(&graph, &assumed).unwrap().unwrap();
            let opened = Snapshot::open(overlaid.as_bytes().to_vec()).unwrap();

            let at = format!("seed {seed}, overlay {drawn}: {assumed:?}");
            assert_eq!(overlaid.as_bytes(), frozen.as_bytes(), "{at}");
            assert_eq!(opened, overlaid, "{at}");
        }
    }
}

/// Returns `assumed`'s overlay, each file's edges given beside its own.
fn given_beside(assumed: &Assumed) -> Option<Overlay> {
    let mut none = assumed.clone();
    none.edges.clear();
    let mut overlay = none.overlay()?;
    for (from, edges) in &assumed.edges {
        overlay.beside(from, edges.clone()).ok()?;
    }
    Some(overlay)
}

/// Returns `assumed`'s overlay, each file's edges given whole: those given
/// with each edge that `graph` gives the file and no cut of `assumed` takes
/// away.
fn given_all_whole(graph: &Graph<'_, Head>, assumed: &Assumed) -> Option<Overlay> {
    let mut none = assumed.clone();
    none.edges.clear();
    let mut overlay = none.overlay()?;
    for (from, edges) in &assumed.edges {
        let mut all = edges.clone();
        if let Some(file) = graph.file(from) {
            for edge in graph.edges_from(file) {
                let to = graph.path(edge.to)?.to_owned();
                if assumed.cuts.contains(&(from.clone(), to.clone())) {
                    continue;
                }
                let label = graph.label(edge.mechanism)?.to_owned();
                all.insert((to, edge.certainty, edge.loads, label, graph.line(edge)));
            }
        }
        overlay.edges(from, all).ok()?;
    }
    Some(overlay)
}

/// An overlay that gives files edges beside their own writes what the overlay that gives each of them its own edges with those, whole, writes.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, with lines drawn, and frozen; over each, 4 overlays are drawn by `given_whole`. Each is written twice: once with each file's edges given beside its own; once with them given whole, with each edge that the graph gives the file and no cut drawn takes away.
///
/// Expected behavior:
/// - the two overlays write the same bytes, or both refuse.
#[test]
fn an_overlay_that_gives_edges_beside_a_file_s_own_writes_what_giving_them_all_whole_writes() {
    let mut written = 0_usize;
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let snapshot = lined(&content(&mut rng), &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for drawn in 0..OVERLAYS {
            let assumed = given_whole(&graph, &mut rng);

            let beside = given_beside(&assumed).unwrap();
            let whole = given_all_whole(&graph, &assumed).unwrap();
            let (beside, whole) = (graph.overlaid(&beside), graph.overlaid(&whole));

            let at = format!("seed {seed}, overlay {drawn}: {assumed:?}");
            match (beside, whole) {
                (Ok(beside), Ok(whole)) => {
                    assert_eq!(beside.as_bytes(), whole.as_bytes(), "{at}");
                    written += 1;
                }
                (beside, whole) => assert_eq!(beside.is_err(), whole.is_err(), "{at}"),
            }
        }
    }
    assert!(written >= 1_000, "overlays written: {written}");
}

/// An overlay that removes files and gives module names and names' giving writes what a freeze of the graph that it assumes writes, and refuses what the freeze refuses.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, with lines drawn, and frozen; over each, 4 overlays are drawn by `renamed`: those of `given_whole`, with up to two of the graph's files that they name nothing of removed; up to two files, the graph's or added, given a module name (one of the graph's names, one that sorts before or after them, one under a name that gives nothing, or an external package's) or none; and up to two such names, each given up to two files, the graph's or added, a package with no file, or nothing; and at most one file given up to three missing imports whole, of the graph's names or of dots, dots before a name and a name under a first part that gives nothing, each with a hop word, a line and how it fails drawn. Each overlay is written, and the graph that it assumes is given again to a builder, less each file removed with its edges, every edge into it, its place in its unit and every name's giving of it, with the module names, the names' giving and the missing imports given, and frozen.
///
/// Expected behavior:
/// - where the freeze writes a snapshot, the overlay writes its bytes, and they open as the same bytes;
/// - where the freeze refuses the graph, the overlay refuses it;
/// - the draws write at least 600 snapshots, remove at least 300 files and give at least 300 module names, 300 names' giving and 200 files' missing imports in them, and refuse at least 30 overlays.
#[test]
fn an_overlay_that_removes_files_and_gives_names_writes_what_a_freeze_writes() {
    let (mut written, mut removed, mut refused) = (0_usize, 0_usize, 0_usize);
    let (mut modules, mut names, mut missing) = (0_usize, 0_usize, 0_usize);
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let snapshot = lined(&content(&mut rng), &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for drawn in 0..OVERLAYS {
            let assumed = renamed(&graph, &mut rng);

            let overlaid = graph.overlaid(&assumed.overlay().unwrap());
            let frozen = recomputed(&graph, &assumed).unwrap();

            let at = format!("seed {seed}, overlay {drawn}: {assumed:?}");
            match (overlaid, frozen) {
                (Ok(overlaid), Ok(frozen)) => {
                    let opened = Snapshot::open(overlaid.as_bytes().to_vec()).unwrap();
                    assert_eq!(overlaid.as_bytes(), frozen.as_bytes(), "{at}");
                    assert_eq!(opened, overlaid, "{at}");
                    written += 1;
                    removed += assumed.removed.len();
                    modules += assumed.modules.len();
                    names += assumed.names.len();
                    missing += assumed.missing.len();
                }
                (Err(_), Err(_)) => refused += 1,
                (overlaid, frozen) => {
                    panic!("{at}: the overlay gave {overlaid:?}, and the freeze {frozen:?}")
                }
            }
        }
    }
    assert!(written >= 600, "snapshots written: {written}");
    assert!(removed >= 300, "files removed in them: {removed}");
    assert!(refused >= 30, "overlays refused: {refused}");
    assert!(modules >= 300, "module names given in them: {modules}");
    assert!(names >= 300, "names' giving given in them: {names}");
    assert!(
        missing >= 200,
        "files given missing imports whole in them: {missing}"
    );
}

/// A graph overlaid holds the reference model's graph less the edges cut, with the imports and the files added.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, with lines drawn, and frozen; over each, 4 overlays are drawn by `assumed`. The model's graph of what was drawn is taken less every edge between a pair cut, with each import added as an edge, certain, at import, by an import statement, and with each file added, a test file where the model reads its path as one; the overlay is written, and its graph read.
///
/// Expected behavior:
/// - the graph overlaid holds the model's files, in the order of their paths;
/// - its edges are the model's, each once and certain where any giving of it is certain;
/// - its test files are the model's test files.
#[test]
fn a_graph_overlaid_holds_the_model_s_graph_less_the_edges_cut_with_the_imports_and_files_added() {
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let snapshot = lined(&content, &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for drawn in 0..OVERLAYS {
            let assumed = assumed(&graph, &mut rng);
            let model = modelled(&content, &assumed, &assumed.added(&graph)).unwrap();

            let overlaid = graph.overlaid(&assumed.overlay().unwrap()).unwrap();
            let read: Graph<'_, Head> = Graph::of(&overlaid);
            let paths: Vec<String> = read
                .files()
                .map(|file| read.path(file).unwrap().to_owned())
                .collect();
            let tests: BTreeSet<String> = read
                .files()
                .filter(|file| read.kind(*file) == Some(Kind::Test))
                .map(|file| read.path(file).unwrap().to_owned())
                .collect();

            let at = format!("seed {seed}, overlay {drawn}: {assumed:?}");
            assert_eq!(
                paths,
                model.file_set().into_iter().collect::<Vec<_>>(),
                "{at}"
            );
            let edges = model_edges(&read).unwrap();
            let expected = once(model.edges());
            assert_eq!(edges.len(), expected.len(), "{at}");
            assert_eq!(edges.into_iter().collect::<BTreeSet<_>>(), expected, "{at}");
            assert_eq!(tests, model.files_of(model::Kind::Test), "{at}");
        }
    }
}
