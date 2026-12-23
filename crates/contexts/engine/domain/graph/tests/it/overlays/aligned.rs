// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two graphs aligned, held on drawn graphs to the pairing of their paths, and their difference to the reference model's edges of each and to the edges into external packages drawn for each: of two graphs drawn apart, of a graph and itself, and of a graph and an overlay of it.

use std::collections::BTreeSet;

use fastrand::Rng;
use ordy_graph::{Alignment, Base, Graph, Head, Loads, Means, Snapshot};

use super::assumed::{as_model, assumed, modelled, once};
use super::rebuilt::lined;
use crate::drawn::{Content, content, entry};

/// How many seeds each test draws its pairs of graphs from, 0 up to this.
const SEEDS: u64 = 300;

/// An edge into an external package as the tests compare it: its file's
/// path, the package's name and its hop word.
type Entering = (String, String, (Loads, Means));

/// Two graphs drawn from one seed, and what each holds as the model holds
/// it: its edges, each once, and its edges into external packages.
struct Pair {
    /// The base, frozen.
    base: Snapshot,
    /// The head, frozen.
    head: Snapshot,
    /// The model's edges of the base.
    base_edges: BTreeSet<model::Edge>,
    /// The model's edges of the head.
    head_edges: BTreeSet<model::Edge>,
    /// The edges into external packages drawn for the base.
    base_entering: BTreeSet<Entering>,
    /// The edges into external packages drawn for the head.
    head_entering: BTreeSet<Entering>,
}

/// Returns the edges into external packages drawn in `content`, each once.
fn entering(content: &Content) -> BTreeSet<Entering> {
    let drawn = content.externals.iter();
    drawn
        .map(|(path, root, drawn)| (path.clone(), (*root).to_owned(), entry(*drawn)))
        .collect()
}

/// Returns three pairs drawn from `seed`: two graphs drawn apart; a graph
/// and itself; and a graph and an overlay of it, drawn by `assumed`. None
/// where the model or a freeze refuses what was drawn.
fn pairs(seed: u64) -> Option<[Pair; 3]> {
    let mut rng = Rng::with_seed(seed);
    let (first, second) = (content(&mut rng), content(&mut rng));
    let one = lined(&first, &mut rng).ok()?;
    let other = lined(&second, &mut rng).ok()?;
    let edges = |content: &Content| Some(once(content.modelled().ok()?.edges()));
    let graph: Graph<'_, Head> = Graph::of(&one);
    let over = assumed(&graph, &mut rng);
    let overlaid = graph.overlaid(&over.overlay()?).ok()?;
    let assumed_edges = once(modelled(&first, &over, &over.added(&graph))?.edges());
    let (first_edges, second_edges) = (edges(&first)?, edges(&second)?);
    let (first_entering, second_entering) = (entering(&first), entering(&second));
    Some([
        Pair {
            base: one.clone(),
            head: other,
            base_edges: first_edges.clone(),
            head_edges: second_edges,
            base_entering: first_entering.clone(),
            head_entering: second_entering,
        },
        Pair {
            base: one.clone(),
            head: one.clone(),
            base_edges: first_edges.clone(),
            head_edges: first_edges.clone(),
            base_entering: first_entering.clone(),
            head_entering: first_entering.clone(),
        },
        Pair {
            base: one,
            head: overlaid,
            base_edges: first_edges,
            head_edges: assumed_edges,
            base_entering: first_entering.clone(),
            head_entering: first_entering,
        },
    ])
}

/// Two graphs are aligned by their paths alone: each file is paired with the other graph's file at its path, or with none, both ways.
///
/// Scenario: from each of the seeds 0 to 299, three pairs of graphs are drawn by `content`, with lines drawn, and frozen: two graphs drawn apart, a graph and itself, and a graph and an overlay of it drawn by `assumed`; each pair is aligned, the first as the base and the second as the head.
///
/// Expected behavior:
/// - each file of the base is paired with the head's file at its path, or with none where the head holds no file there;
/// - each file of the head is paired with the base's file at its path, or with none;
/// - the two hold the same files where, and only where, their paths are the same.
#[test]
fn two_graphs_are_aligned_by_their_paths_alone() {
    for seed in 0..SEEDS {
        for (drawn, pair) in pairs(seed).unwrap().iter().enumerate() {
            let base: Graph<'_, Base> = Graph::of(&pair.base);
            let head: Graph<'_, Head> = Graph::of(&pair.head);

            let aligned = Alignment::of(base, head);

            let at = format!("seed {seed}, pair {drawn}");
            for file in base.files() {
                let path = base.path(file).unwrap();
                assert_eq!(aligned.head_file(file), head.file(path), "{at}: {path}");
            }
            for file in head.files() {
                let path = head.path(file).unwrap();
                assert_eq!(aligned.base_file(file), base.file(path), "{at}: {path}");
            }
            let same = base
                .files()
                .map(|file| base.path(file))
                .eq(head.files().map(|file| head.path(file)));
            assert_eq!(aligned.same_files(), same, "{at}");
        }
    }
}

/// The difference of two graphs is the edges that one holds and the other does not, as the model's edges of each give it, whatever the two are.
///
/// Scenario: from each of the seeds 0 to 299, three pairs of graphs are drawn and frozen as for the alignment: two graphs drawn apart, a graph and itself, and a graph and an overlay of it; the model's edges of each graph are taken, each once, those of the overlay as the model's graph less the edges cut with the imports added. Each pair is aligned and asked its difference.
///
/// Expected behavior:
/// - the edges removed are the model's edges of the base that the model's edges of the head lack, each once, in the base's order;
/// - the edges added are the model's edges of the head that those of the base lack, each once, in the head's order;
/// - the difference of a graph and itself holds nothing.
#[test]
fn the_difference_of_two_graphs_is_the_edges_that_one_holds_and_the_other_does_not() {
    for seed in 0..SEEDS {
        for (drawn, pair) in pairs(seed).unwrap().iter().enumerate() {
            let base: Graph<'_, Base> = Graph::of(&pair.base);
            let head: Graph<'_, Head> = Graph::of(&pair.head);

            let difference = Alignment::of(base, head).difference();

            let at = format!("seed {seed}, pair {drawn}");
            let removed = difference.removed.iter().map(|edge| as_model(&base, *edge));
            let removed: Vec<model::Edge> = removed.collect::<Option<_>>().unwrap();
            let added = difference.added.iter().map(|edge| as_model(&head, *edge));
            let added: Vec<model::Edge> = added.collect::<Option<_>>().unwrap();
            let gone: BTreeSet<_> = pair
                .base_edges
                .difference(&pair.head_edges)
                .cloned()
                .collect();
            let new: BTreeSet<_> = pair
                .head_edges
                .difference(&pair.base_edges)
                .cloned()
                .collect();
            assert_eq!(removed.len(), gone.len(), "{at}");
            assert_eq!(removed.into_iter().collect::<BTreeSet<_>>(), gone, "{at}");
            assert!(difference.removed.is_sorted(), "{at}");
            assert_eq!(added.len(), new.len(), "{at}");
            assert_eq!(added.into_iter().collect::<BTreeSet<_>>(), new, "{at}");
            assert!(difference.added.is_sorted(), "{at}");
            if drawn == 1 {
                assert!(difference.is_empty(), "{at}");
            }
        }
    }
}

/// The difference of two graphs holds the edges into external packages that one holds and the other does not, as drawn for each.
///
/// Scenario: from each of the seeds 0 to 299, the three pairs of graphs of the alignment are drawn and frozen; the edges into external packages drawn for each graph are taken, each once, by its file's path, the package's name, its hop word and its means, an overlay's those of the graph that it is drawn over. Each pair is aligned and asked its difference.
///
/// Expected behavior:
/// - the edges into external packages removed are those drawn for the base and not for the head, in the base's order;
/// - those added are those drawn for the head and not for the base, in the head's order.
#[test]
fn the_difference_of_two_graphs_holds_the_edges_into_external_packages_that_one_holds_alone() {
    for seed in 0..SEEDS {
        for (drawn, pair) in pairs(seed).unwrap().iter().enumerate() {
            let base: Graph<'_, Base> = Graph::of(&pair.base);
            let head: Graph<'_, Head> = Graph::of(&pair.head);

            let difference = Alignment::of(base, head).difference();

            let removed: Vec<Entering> = difference
                .removed_externals
                .iter()
                .map(|edge| {
                    let path = base.path(edge.from).unwrap().to_owned();
                    let name = base.external_name(edge.package).unwrap().to_owned();
                    (path, name, (edge.loads, edge.means))
                })
                .collect();
            let added: Vec<Entering> = difference
                .added_externals
                .iter()
                .map(|edge| {
                    let path = head.path(edge.from).unwrap().to_owned();
                    let name = head.external_name(edge.package).unwrap().to_owned();
                    (path, name, (edge.loads, edge.means))
                })
                .collect();
            let gone = pair.base_entering.difference(&pair.head_entering).cloned();
            let new = pair.head_entering.difference(&pair.base_entering).cloned();
            let at = format!("seed {seed}, pair {drawn}");
            assert_eq!(removed, gone.collect::<Vec<_>>(), "{at}");
            assert_eq!(added, new.collect::<Vec<_>>(), "{at}");
        }
    }
}
