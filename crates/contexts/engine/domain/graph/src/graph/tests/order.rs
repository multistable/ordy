// SPDX-License-Identifier: MIT OR Apache-2.0
//! No answer depends on the order in which a graph's edges are read: the law that lets the edge rows, and not their targets, order the edges at a file, and the same of a view's closure and witnesses; and the walks, which read each target set once, find what a walk of every edge finds.

use std::fmt::Write;
use std::num::NonZeroU32;

use fastrand::Rng;

use crate::algo::{Nodes, Ways, dependents, importers, imports, reach};
use crate::graph::edges::shuffled;
use crate::row::Row;
use crate::{
    Builder, Certainty, External, Followed, Graph, Head, Kind, Loads, Means, Point, Set, View,
};

/// The labels that drawn edges are given.
const LABELS: [&str; 3] = ["import statement", "parent package", "star import"];

/// The external packages that drawn edges go into.
const PACKAGES: [&str; 2] = ["httpx", "rich"];

/// Returns a graph drawn from `rng`, frozen: up to 12 files of both kinds,
/// up to 6 edges from each of every certainty, hop word and label, each on
/// one of the lines 1 to 3 or on none, and up to 2 edges from each into the
/// two external packages, of every hop word and means; so that a file's edge rows of one mechanism and one
/// hop word often go to several target sets, and one target set is often
/// several files' edge rows'.
fn drawn(rng: &mut Rng) -> crate::Snapshot {
    let files = rng.usize(1..=12);
    let path = |file: usize| format!("f{file:02}.py");
    let mut builder = Builder::default();
    for file in 0..files {
        let kind = if rng.u8(0..4) == 0 {
            Kind::Test
        } else {
            Kind::Source
        };
        builder.file(&path(file), kind);
    }
    let certainties = [Certainty::Certain, Certainty::Possible];
    let loads = [Loads::AtImport, Loads::Later, Loads::ForTypes];
    for from in 0..files {
        for _ in 0..rng.usize(0..=6) {
            builder.edge(
                &path(from),
                &path(rng.usize(0..files)),
                certainties[rng.usize(0..2)],
                loads[rng.usize(0..3)],
                LABELS[rng.usize(0..3)],
                NonZeroU32::new(rng.u32(0..4)),
            );
        }
        for _ in 0..rng.usize(0..=2) {
            let package = PACKAGES[rng.usize(0..2)];
            let entry = rng.usize(0..9);
            let entry = (loads[entry / 3], Means::ALL[entry % 3]);
            builder.external_by(&path(from), package, entry, None);
        }
    }
    builder.freeze().unwrap()
}

/// Returns the ways that the walks are asked on: the views at both
/// certainties, up to `at-import` and to `mentioned`, among every file and
/// the source files, each into the external packages up to its point.
fn ways<'bytes>(graph: &Graph<'bytes, Head>) -> Vec<Ways<'bytes, Head>> {
    let mut ways = Vec::new();
    for certainty in [Certainty::Certain, Certainty::Possible] {
        for point in [Point::AtImport, Point::Mentioned] {
            let view = graph.view(certainty, &Followed::up_to(point));
            for view in [view.clone(), view.sources()] {
                let outward = Some(point);
                ways.push(Ways { view, outward });
            }
        }
    }
    ways
}

/// Returns the nodes `nodes` as one line: its paths, then its packages.
fn named(graph: &Graph<'_, Head>, nodes: &Nodes<Head>) -> String {
    let paths = nodes.0.iter().filter_map(|file| graph.path(file));
    let packages = nodes
        .1
        .iter()
        .filter_map(|package| graph.external_name(package));
    paths.chain(packages).collect::<Vec<_>>().join(" ")
}

/// Writes to `written` the walks of `graph` on `ways`, each from one node:
/// from each file and each package, the reach and the dependents avoiding
/// the first file, and the imports and the importers.
fn walks(graph: &Graph<'_, Head>, ways: &Ways<'_, Head>, written: &mut String) {
    let first: Nodes<Head> = (graph.files().take(1).collect(), Row::none());
    let files = graph
        .files()
        .map(|file| (Row::from_iter([file]), Row::none()));
    let packages = graph
        .externals()
        .map(|package| (Row::none(), Row::from_iter([package])));
    for node in files.chain(packages) {
        let onward = reach(ways, node.clone(), &first);
        let back = dependents(ways, node.clone(), &first);
        let (from, into) = (imports(ways, &node), importers(ways, &node));
        let _ = writeln!(
            written,
            "{} | {} | {} | {}",
            named(graph, &onward),
            named(graph, &back),
            named(graph, &from),
            named(graph, &into)
        );
    }
}

/// Writes to `written` what `view` gives of each node of `graph` alone: for
/// each file, the nodes whose sets of one node it reaches by the view's
/// closure, and its witnesses to every node; the components' numbers, which
/// a reading may choose, are left out. Returns how many nodes the files
/// reach, each file itself left out.
fn closed(graph: &Graph<'_, Head>, view: &View<'_, Head>, written: &mut String) -> usize {
    let files = graph.files().map(|file| Set::of_files([file], []));
    let packages = graph
        .externals()
        .map(|package| Set::of_files([], [package]));
    let alone: Vec<Set<Head>> = files.chain(packages).collect();
    let every = alone
        .iter()
        .cloned()
        .reduce(|one, other| one.union(other, graph))
        .unwrap_or_else(|| Set::of_files([], []));
    let closure = view.closure(&alone);
    let none = Set::of_files([], []);
    let mut beyond = 0;
    for file in graph.files() {
        let reached: Vec<usize> = (0..alone.len())
            .filter(|column| closure.reaches(file, *column))
            .collect();
        let chains = view.witnesses(&Set::of_files([file], []), &every, &none);
        let _ = writeln!(written, "{reached:?} {chains:?}");
        beyond += reached.len().saturating_sub(1);
    }
    beyond
}

/// Returns what the closures and the witnesses of the views of `graph` give
/// of each node alone, written out, at both certainties up to `mentioned`,
/// among every file and the source files; and how many nodes the files
/// reach, each file itself left out.
fn closures(graph: &Graph<'_, Head>) -> (String, usize) {
    let mut written = String::new();
    let mut beyond = 0;
    for certainty in [Certainty::Certain, Certainty::Possible] {
        let view = graph.view(certainty, &Followed::up_to(Point::Mentioned));
        for view in [view.clone(), view.sources()] {
            beyond += closed(graph, &view, &mut written);
        }
    }
    (written, beyond)
}

/// Returns every answer of `graph` that is made of its edges, written out:
/// for each reading, at each certainty, up to `at-import` and to
/// `mentioned`, of every mechanism or of the first label alone, among every
/// file or the source files alone, the components with their files' paths;
/// the walks on three of the [`ways`], the certain graph of every file up to
/// `at-import`, of the source files up to `mentioned`, and the possible
/// graph of every file up to `mentioned`; and for each file the edges that
/// go from it and to it, each with the line that it keeps, sorted, so in no
/// order of their own.
fn answers(graph: &Graph<'_, Head>) -> String {
    let mut written = String::new();
    for certainty in [Certainty::Certain, Certainty::Possible] {
        for point in [Point::AtImport, Point::Mentioned] {
            for followed in [
                Followed::up_to(point),
                Followed::naming(point, &LABELS[..1]),
            ] {
                let view = graph.view(certainty, &followed);
                for view in [view.clone(), view.sources()] {
                    let components: Vec<Vec<&str>> = view
                        .components()
                        .iter()
                        .map(|files| files.iter().filter_map(|file| graph.path(*file)).collect())
                        .collect();
                    let _ = writeln!(written, "{components:?}");
                }
            }
        }
    }
    for ways in ways(graph).iter().step_by(3) {
        walks(graph, ways, &mut written);
    }
    for file in graph.files() {
        let mut from: Vec<_> = graph
            .edges_from(file)
            .map(|edge| (edge, graph.line(edge)))
            .collect();
        let mut to: Vec<_> = graph
            .edges_to(file)
            .map(|edge| (edge, graph.line(edge)))
            .collect();
        from.sort_unstable_by_key(|(edge, _)| (edge.to, edge.mechanism, edge.loads));
        to.sort_unstable_by_key(|(edge, _)| (edge.from, edge.mechanism, edge.loads));
        let _ = writeln!(written, "{from:?}\n{to:?}");
    }
    written
}

/// Returns the edges at each file of `graph` in the order in which they
/// are read: from each file, then to each.
fn read(graph: &Graph<'_, Head>) -> Vec<String> {
    let files = || graph.files();
    let from = files().map(|file| format!("{:?}", graph.edges_from(file).collect::<Vec<_>>()));
    let to = files().map(|file| format!("{:?}", graph.edges_to(file).collect::<Vec<_>>()));
    from.chain(to).collect()
}

/// Returns what the walks read of `graph` in the order in which they read
/// it: the edge rows from each file, those into it alone and the target sets
/// that hold it; and
/// the files of each target set and the edge rows into it.
fn walked(graph: &Graph<'_, Head>) -> Vec<String> {
    let (onward, back) = (graph.onward(), graph.back());
    let mut read = Vec::new();
    for file in graph.files() {
        read.push(format!("{:?}", onward.rows(file).collect::<Vec<_>>()));
        read.push(format!("{:?}", back.alone(file).collect::<Vec<_>>()));
        read.push(format!("{:?}", back.sets(file).collect::<Vec<_>>()));
    }
    for set in 0..graph.target_set_count() {
        read.push(format!("{:?}", onward.files(set).collect::<Vec<_>>()));
        read.push(format!("{:?}", back.rows(set).collect::<Vec<_>>()));
    }
    read
}

/// No answer of a graph depends on the order in which its edges are read.
///
/// Scenario: 120 graphs are drawn from the seeds 0 to 119, of up to 12 files and up to 6 edges from each, of every certainty, hop word and label, on drawn lines; and each is read as it is and then 5 times with the edges at each file read in an order drawn from the seeds 0 to 4: each next edge of an edge row, each next edge row, each next target set that holds a file, each next file of a target set and each next edge row into it, taken from the front or the back of what is left; each graph also has up to 2 edges from each file into two external packages.
///
/// Expected behavior:
/// - each shuffled reading gives every answer as the reading in order does, byte for byte: the components of every view, at both certainties, up to `at-import` and to `mentioned`, of every mechanism and of one, among every file and the source files; the reach and the dependents avoiding the first file, the imports and the importers, of each file and each package, on three of those views; and each file's edges from it and to it, with their lines, sorted;
/// - the edges at a file, as they are read, come in another order on some shuffled reading of some graph, and so do the edge rows, the target sets and their files as the walks read them, so that the shuffle is seen to reach both;
/// - each edge at a file is read as many times as its list's length says, shuffled or not.
#[test]
fn no_answer_of_a_graph_depends_on_the_order_in_which_its_edges_are_read() {
    let mut reordered = (0, 0);
    for seed in 0..120 {
        let mut rng = Rng::with_seed(seed);
        let snapshot = drawn(&mut rng);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let in_order = answers(&graph);
        let as_read = (read(&graph), walked(&graph));

        for draws in 0..5 {
            let (shuffled_answers, shuffled_read, lengths) = shuffled(draws, || {
                let lengths: Vec<bool> = graph
                    .files()
                    .map(|file| {
                        let edges = graph.edges_from(file);
                        let length = edges.len();
                        length == edges.count()
                    })
                    .collect();
                (answers(&graph), (read(&graph), walked(&graph)), lengths)
            });
            assert_eq!(shuffled_answers, in_order, "seed {seed}, draws {draws}");
            assert!(
                lengths.iter().all(|same| *same),
                "seed {seed}, draws {draws}"
            );
            reordered.0 += usize::from(shuffled_read.0 != as_read.0);
            reordered.1 += usize::from(shuffled_read.1 != as_read.1);
        }
    }

    assert!(reordered.0 > 0 && reordered.1 > 0);
}

/// No closure and no witness of a view depends on the order in which the graph's edges are read.
///
/// Scenario: the first 60 graphs of the law above, from the seeds 0 to 59, each read as it is and then 5 times with the edges at each file read in an order drawn from the seeds 0 to 4, as that law reads them. On the views of every file and of the source files, at both certainties up to `mentioned`, the closure is taken on each file and each external package alone, and the witnesses are asked from each file to every node.
///
/// Expected behavior:
/// - each shuffled reading gives, for each file, the nodes that the closure says it reaches and its witnesses, hop by hop, as the reading in order does;
/// - the files reach other nodes than themselves, so that the closures are seen to go somewhere.
#[test]
fn no_closure_or_witness_of_a_view_depends_on_the_order_in_which_the_edges_are_read() {
    let mut beyond = 0;
    for seed in 0..60 {
        let mut rng = Rng::with_seed(seed);
        let snapshot = drawn(&mut rng);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let (in_order, reached) = closures(&graph);

        for draws in 0..5 {
            let (shuffled_answers, _) = shuffled(draws, || closures(&graph));

            assert_eq!(shuffled_answers, in_order, "seed {seed}, draws {draws}");
        }
        beyond += reached;
    }

    assert!(beyond > 0);
}

/// Which way a walk goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Going {
    /// Along the edges: a reach.
    Onward,
    /// Against them: a dependents.
    Back,
}

/// Returns the reach of `from` on `ways`, or its dependents, as `going`
/// says, by a walk that reads every edge that the view follows at each
/// file it meets, and the edges into external packages of every file that
/// the view holds.
fn by_every_edge(
    ways: &Ways<'_, Head>,
    from: Nodes<Head>,
    avoided: &Nodes<Head>,
    going: Going,
) -> Nodes<Head> {
    let back = going == Going::Back;
    let graph = ways.view.graph();
    let certain = ways.view.certainty() == Certainty::Certain;
    let outward = |edge: &External<Head>| {
        ways.outward.is_some_and(|point| point.includes(edge.loads))
            && !(certain && edge.means == Means::Call)
    };
    let (mut files, mut externals) = from;
    let mut frontier: Vec<_> = files.iter().collect();
    if back {
        for file in graph.files().filter(|file| ways.view.holds(*file)) {
            let into = graph.externals_from(file).filter(outward);
            if into
                .map(|edge| edge.package)
                .any(|package| externals.contains(package))
                && files.insert(file)
                && !avoided.0.contains(file)
            {
                frontier.push(file);
            }
        }
    }
    while let Some(file) = frontier.pop() {
        let next: Vec<_> = if back {
            ways.view.edges_to(file).map(|edge| edge.from).collect()
        } else {
            ways.view.edges_from(file).map(|edge| edge.to).collect()
        };
        for next in next {
            if files.insert(next) && !avoided.0.contains(next) {
                frontier.push(next);
            }
        }
        if !back && ways.view.holds(file) {
            let into = graph.externals_from(file).filter(outward);
            for edge in into {
                externals.insert(edge.package);
            }
        }
    }
    (files, externals)
}

/// The walks, which read each target set once and find a package's importers from the edges into it, find what a walk of every edge finds.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299, as the law above draws its 120; on each of the 8 ways of the walks, from each file and each package, the reach and the dependents are walked avoiding nothing and avoiding the first file, and walked again by a walk that reads every edge that the view follows at each file it meets, and the edges into external packages of every file that the view holds.
///
/// Expected behavior:
/// - each reach and each dependents holds the files and the packages that the walk of every edge finds;
/// - some reach holds more than its start and some dependents too, so that the walks are seen to go somewhere.
#[test]
fn the_walks_find_what_a_walk_of_every_edge_finds_on_drawn_graphs() {
    let mut went = (0, 0);
    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let snapshot = drawn(&mut rng);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let none: Nodes<Head> = (Row::none(), Row::none());
        let first: Nodes<Head> = (graph.files().take(1).collect(), Row::none());
        let files = graph
            .files()
            .map(|file| (Row::from_iter([file]), Row::none()));
        let packages = graph
            .externals()
            .map(|package| (Row::none(), Row::from_iter([package])));
        let nodes: Vec<Nodes<Head>> = files.chain(packages).collect();
        for ways in ways(&graph) {
            for node in &nodes {
                for avoided in [&none, &first] {
                    let onward = reach(&ways, node.clone(), avoided);
                    let back = dependents(&ways, node.clone(), avoided);
                    let expected = (
                        by_every_edge(&ways, node.clone(), avoided, Going::Onward),
                        by_every_edge(&ways, node.clone(), avoided, Going::Back),
                    );
                    assert_eq!((&onward, &back), (&expected.0, &expected.1), "seed {seed}");
                    went.0 += usize::from(onward != *node);
                    went.1 += usize::from(back != *node);
                }
            }
        }
    }

    assert!(went.0 > 0 && went.1 > 0);
}
