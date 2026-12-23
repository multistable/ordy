// SPDX-License-Identifier: MIT OR Apache-2.0
//! The witness on a view, held equal to the reference model's on drawn trees: within every file, the source files or a set drawn; on the certain graph alone and on the possible one; to a set and to each node of a set in one search; the chain on the view's own graph; and on graphs whose edges stand in target sets, frozen with no line. The closure of each view on sets of files and external packages, held to the model's reach.

use std::collections::BTreeSet;

use model::graph::{Certainty as Sure, Edge as Drawn, External, Followed as Follows, Means};
use model::laws::{Model, Random};
use model::selector::{Node as Named, Nodes};
use model::{Implementation, Witness as Modelled};
use ordy_graph::{BuildError, Builder, Certainty, Graph, Head, Kind, Set, Snapshot, View, Witness};

use super::{Case, Written, by, engine_hops, engine_set, loads, model_hops, named};

/// The files that a view is read within: every file, the source files
/// alone, or a set of them drawn.
#[derive(Clone, Debug)]
enum Universe {
    /// Every file of the graph.
    Files,
    /// The source files alone.
    Sources,
    /// The files of a set drawn, of either kind.
    Named(BTreeSet<String>),
}

impl Universe {
    /// Returns one of the three, each as likely, a set drawn holding each
    /// file of `graph` once in two.
    fn drawn(random: &mut Random, graph: &model::Graph) -> Self {
        match random.below(3) {
            0 => Self::Files,
            1 => Self::Sources,
            _ => Self::Named(
                graph
                    .file_set()
                    .into_iter()
                    .filter(|_| random.one_in(2))
                    .collect(),
            ),
        }
    }

    /// Returns the files of `graph` that the universe holds.
    fn files(&self, graph: &model::Graph) -> BTreeSet<String> {
        match self {
            Self::Files => graph.file_set(),
            Self::Sources => graph.sources().file_set(),
            Self::Named(files) => files.clone(),
        }
    }

    /// Returns `view` within the universe.
    fn of<'bytes>(&self, view: View<'bytes, Head>) -> View<'bytes, Head> {
        match self {
            Self::Files => view,
            Self::Sources => view.sources(),
            Self::Named(files) => {
                let graph = view.graph();
                let set = Set::of_files(files.iter().filter_map(|path| graph.file(path)), []);
                view.within(&set)
            }
        }
    }

    /// Returns the graph that the model reads for a view of `graph` within
    /// the universe, read at `certainty`: the graph of its files alone,
    /// which holds the edges into external packages from its files, and of
    /// the certain edges alone, of either sort, on the certain graph; the
    /// model's refusal where it makes no graph.
    fn graph(
        &self,
        graph: &model::Graph,
        certainty: Certainty,
    ) -> Result<model::Graph, model::Malformed> {
        let files = self.files(graph);
        let within = graph.within(&files);
        let edges: Vec<Drawn> = within
            .edges()
            .iter()
            .filter(|edge| certainty == Certainty::Possible || edge.certainty == Sure::Certain)
            .cloned()
            .collect();
        let outside = within
            .externals()
            .iter()
            .filter(|edge| {
                certainty == Certainty::Possible || edge.means.certainty() == Sure::Certain
            })
            .cloned()
            .collect();
        model::Graph::new(within.files().to_vec(), edges, within.units().to_vec())
            .and_then(|kept| kept.with_tests(within.tests().to_vec()))
            .and_then(|kept| kept.with_externals(outside))
    }

    /// Returns the nodes of `nodes` that the universe holds of `graph`:
    /// its files there, and every external package.
    fn held(&self, graph: &model::Graph, nodes: &Nodes) -> Nodes {
        let files = self.files(graph);
        nodes
            .iter()
            .filter(|node| match node {
                Named::File(path) => files.contains(path),
                Named::External(_) | Named::Missing(_) => true,
            })
            .cloned()
            .collect()
    }
}

/// Returns `graph` frozen with no line on any edge, so that the edges from
/// one file of one manner stand as one edge row, into a target set where
/// they go to two files or more; the freeze's refusal where it makes no
/// graph.
fn unlined(graph: &model::Graph) -> Result<Snapshot, BuildError> {
    let mut builder = Builder::default();
    for file in graph.files() {
        let kind = match graph.kind(file) {
            model::graph::Kind::Source => Kind::Source,
            model::graph::Kind::Test => Kind::Test,
        };
        builder.file(file, kind);
    }
    for edge in graph.edges() {
        let certainty = match edge.certainty {
            Sure::Certain => Certainty::Certain,
            Sure::Possible => Certainty::Possible,
        };
        builder.edge(
            &edge.from,
            &edge.to,
            certainty,
            loads(edge.loads),
            &edge.mechanism,
            None,
        );
    }
    let mut namespaces = BTreeSet::new();
    for edge in graph.externals() {
        if let Some((first, _)) = edge.package.split_once('.')
            && namespaces.insert(first)
        {
            builder.package(first);
        }
        let entry = (loads(edge.loads), by(edge.means));
        builder.external_by(&edge.file, &edge.package, entry, None);
    }
    builder.freeze()
}

/// Whether a chain is compared with the lines of its hops, on the graph
/// frozen with lines, or without, on the graph frozen with none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lines {
    /// Each hop's line is compared.
    Kept,
    /// No hop's line is compared.
    Dropped,
}

/// A witness as both sides write it: its start, and its hops.
type Chain = (Named, Vec<Written>);

/// Returns `chain`, of the engine, as both sides write it, each line
/// dropped where `lines` says so.
fn of_engine(graph: &Graph<'_, Head>, chain: &Witness<Head>, lines: Lines) -> Chain {
    let mut hops = engine_hops(graph, &chain.hops);
    if lines == Lines::Dropped {
        for hop in &mut hops {
            hop.5 = None;
        }
    }
    (named(graph, chain.start), hops)
}

/// Returns `chain`, of the model, as both sides write it, with the line
/// that the drawn graph gave each hop's edge, or none where `lines` says
/// so.
fn of_model(case: &Case, chain: &Modelled, lines: Lines) -> Chain {
    let mut hops = model_hops(&case.lines, &chain.hops);
    if lines == Lines::Dropped {
        for hop in &mut hops {
            hop.5 = None;
        }
    }
    (chain.start.clone(), hops)
}

/// Returns `read` with the edges alone that `follows` follows, of either
/// sort, each made certain, so that the model's witness on it by every edge
/// is the shortest route on the possible graph, whether or not a certain
/// one joins the two; the model's refusal where it makes no graph.
fn flattened(read: &model::Graph, follows: &Follows) -> Result<model::Graph, model::Malformed> {
    let edges = read.edges().iter().filter(|edge| follows.follows(edge));
    let edges: BTreeSet<Drawn> = edges
        .map(|edge| Drawn {
            certainty: Sure::Certain,
            ..edge.clone()
        })
        .collect();
    let outside: BTreeSet<External> = read
        .externals()
        .iter()
        .filter(|edge| follows.follows_out(edge, Sure::Possible))
        .map(|edge| External {
            means: Means::Statement,
            ..edge.clone()
        })
        .collect();
    model::Graph::new(
        read.files().to_vec(),
        edges.into_iter().collect(),
        read.units().to_vec(),
    )
    .and_then(|kept| kept.with_tests(read.tests().to_vec()))
    .and_then(|kept| kept.with_externals(outside.into_iter().collect()))
}

/// A chain's route: its start, and the node that each hop goes to.
type Route = (Named, Vec<Named>);

/// Returns the route of `chain`, as a chain on [`flattened`]'s graph is
/// compared: its edges made certain, it shows no hop as the view does.
fn plain((start, hops): Chain) -> Route {
    (start, hops.into_iter().map(|hop| hop.1).collect())
}

/// What a set of drawn questions holds of each sort, so that a law can
/// say that it compared enough of each.
#[derive(Default, Debug)]
struct Held {
    /// Witnesses of a hop or more compared.
    chains: usize,
    /// Of those, read on a view within a universe that leaves out a file.
    narrowed: usize,
    /// Of those, on the possible graph, whose chain holds a possible hop.
    possible: usize,
    /// Witnesses to each node that one search gave two or more of.
    batched: usize,
    /// Chains on a view's own graph shorter than its witness to that node.
    shorter: usize,
    /// Files that the closure says reach a column by an edge or more.
    closed: usize,
    /// Of those, a column of one external package.
    outward: usize,
}

/// Returns the nodes that the model's reach of `file` holds on `read`, a
/// graph of [`Universe::graph`]: by its edges between files that `follows`
/// follows, every one of them read, and its edges into external packages
/// that it follows; `file` alone where `read` does not hold it.
fn reach_of(read: &model::Graph, follows: &Follows, file: &str) -> Nodes {
    let mut edges: BTreeSet<(Named, Named)> = read
        .followed(Sure::Possible, follows)
        .into_iter()
        .map(|(from, to)| (Named::File(from), Named::File(to)))
        .collect();
    edges.extend(
        read.externals()
            .iter()
            .filter(|edge| follows.follows_out(edge, Sure::Possible))
            .map(|edge| {
                (
                    Named::File(edge.file.clone()),
                    Named::External(edge.package.clone()),
                )
            }),
    );
    model::graph::reach(&Nodes::from([Named::File(file.to_owned())]), &edges)
}

/// Asserts that the closure of `view` on each node of `to` alone, on `to`
/// and on `from` gives each file of `case` what the model's reach of it on
/// `read` meets, column by column and as the columns that it reaches, and
/// adds what it compared to `held`.
fn closed(
    case: &Case,
    (graph, view): (&Graph<'_, Head>, &View<'_, Head>),
    read: &model::Graph,
    [from, to]: [&Nodes; 2],
    held: &mut Held,
) {
    let mut columns: Vec<Nodes> = to.iter().map(|node| Nodes::from([node.clone()])).collect();
    columns.extend([to.clone(), from.clone()]);
    let sets: Vec<Set<Head>> = columns
        .iter()
        .map(|nodes| engine_set(graph, nodes))
        .collect();
    let closure = view.closure(&sets);
    for path in case.modelled.files() {
        let reach = reach_of(read, &case.follows, path);
        let Some(file) = graph.file(path) else {
            continue;
        };
        let reached: Vec<usize> = closure.reached(file).collect();
        let wanted: Vec<usize> = columns
            .iter()
            .enumerate()
            .filter(|(_, nodes)| !reach.is_disjoint(nodes))
            .map(|(column, _)| column)
            .collect();
        assert_eq!(reached, wanted, "{path}");
        for (column, nodes) in columns.iter().enumerate() {
            let wanted = !reach.is_disjoint(nodes);

            assert_eq!(closure.reaches(file, column), wanted, "{path} {column}");
            let alone = Named::File(path.clone());
            if wanted && !nodes.contains(&alone) {
                held.closed += 1;
                held.outward += usize::from(matches!(
                    nodes.iter().next(),
                    Some(Named::External(_)) if nodes.len() == 1
                ));
            }
        }
    }
}

/// Asks the drawn question of `seed` of a view of each certainty within a
/// drawn universe, of the graph frozen with lines and with none, of the
/// engine and of the model, asserts that both answer alike, and adds what
/// was compared to `held`; the fault of a graph drawn that the model or a
/// freeze refuses.
fn asked(seed: u64, held: &mut Held) -> Result<(), String> {
    let case = Case::drawn(seed)?;
    let mut random = Random::new(seed ^ 0x5eed);
    let universe = Universe::drawn(&mut random, &case.modelled);
    let narrowed = universe.files(&case.modelled) != case.modelled.file_set();
    let [from, to, avoided] = case
        .sets
        .each_ref()
        .map(|nodes| universe.held(&case.modelled, nodes));
    let bare = unlined(&case.modelled).map_err(|fault| format!("{fault:?}"))?;
    for (snapshot, lines) in [(&case.snapshot, Lines::Kept), (&bare, Lines::Dropped)] {
        let graph: Graph<'_, Head> = Graph::of(snapshot);
        let [from_set, to_set, avoided_set] =
            [&from, &to, &avoided].map(|nodes| engine_set(&graph, nodes));
        for certainty in [Certainty::Certain, Certainty::Possible] {
            let view = universe.of(graph.view(certainty, &case.following()));
            let read = universe
                .graph(&case.modelled, certainty)
                .map_err(|fault| format!("{fault:?}"))?;
            let by_model = |to: &Nodes| {
                Model
                    .witness(&read, &from, to, &case.follows, &avoided)
                    .map(|chain| of_model(&case, &chain, lines))
            };

            let one = view.witness(&from_set, &to_set, &avoided_set);
            let each = view.witnesses(&from_set, &to_set, &avoided_set);

            let one = one.map(|chain| of_engine(&graph, &chain, lines));
            assert_eq!(one, by_model(&to), "{seed} {certainty:?} {lines:?}");
            let each: Vec<Chain> = each
                .iter()
                .map(|chain| of_engine(&graph, chain, lines))
                .collect();
            let wanted: Vec<Chain> = to
                .iter()
                .filter_map(|node| by_model(&Nodes::from([node.clone()])))
                .collect();
            assert_eq!(each, wanted, "{seed} {certainty:?} {lines:?}");
            if let Some((_, hops)) = &one
                && !hops.is_empty()
            {
                held.chains += 1;
                held.narrowed += usize::from(narrowed);
                held.possible += usize::from(hops.iter().any(|hop| hop.2 == Sure::Possible));
            }
            held.batched += usize::from(wanted.len() >= 2);
            let flat = flattened(&read, &case.follows).map_err(|fault| format!("{fault:?}"))?;
            let chains: Vec<Route> = view
                .chains(&from_set, &to_set, &avoided_set)
                .iter()
                .map(|chain| plain(of_engine(&graph, chain, Lines::Dropped)))
                .collect();
            let shortest: Vec<Route> = to
                .iter()
                .filter_map(|node| {
                    let to = Nodes::from([node.clone()]);
                    Model.witness(&flat, &from, &to, &model::EVERY, &avoided)
                })
                .map(|chain| plain(of_model(&case, &chain, Lines::Dropped)))
                .collect();
            assert_eq!(chains, shortest, "{seed} {certainty:?} {lines:?}");
            held.shorter += chains
                .iter()
                .zip(&each)
                .filter(|(chain, witness)| chain.1.len() < witness.1.len())
                .count();
            closed(&case, (&graph, &view), &read, [&from, &to], held);
        }
    }
    Ok(())
}

/// Asks the drawn questions of `seeds`, and returns what they held; the
/// fault of the first graph drawn that does not freeze.
fn asked_over(seeds: std::ops::Range<u64>) -> Result<Held, String> {
    let mut held = Held::default();
    for seed in seeds {
        asked(seed, &mut held)?;
    }
    Ok(held)
}

/// A view's witness, and its witnesses to each node of a set, are the model's within each universe, on the certain graph and on the possible one, over the first quarter of the seeds.
///
/// Scenario: over the seeds 0 to 624, a question is drawn as `chains.rs` draws it: a tree grown by certain edges, two sets and a set avoided, and what is followed; and a universe: every file, the source files, or a set of the files drawn, a third of the time each, of which the question's sets keep their files and every external package. The graph is frozen twice, each edge given a line, and with no line so that the edges from one file of one manner stand in target sets. On each, a view of the certain graph and one of the possible graph, within the universe, give the witness from the first set to the second, the witnesses to each node of the second, the chains on the view's own graph to each node of the second, and the closure on each node of the second alone, on the second and on the first; the model is asked the same on the graph of the universe's files with the edges into packages from them, of the certain edges alone for the certain view, and for the chains its witness on that graph with every edge made certain.
///
/// Expected behavior:
/// - the view's witness is the model's, hop by hop with each hop's manner and, on the graph frozen with lines, its line; or neither gives one;
/// - the view's witnesses are the model's witness to each node of the second set alone, for every node that has one, in the order of the nodes;
/// - the view's chains are the routes of the model's witnesses on the graph made certain, the shortest on the view's own graph to each node of the second set, in the order of the nodes;
/// - the view's closure on each node of the second set alone, on the second set and on the first gives each file of the graph the columns that the model's reach of it meets, by the edges between files and into external packages that the view follows, column by column and as the columns that the file reaches;
/// - of the 2,500 views, 120 or more give a witness of a hop or more, 60 of them within a universe that leaves out a file, 5 of them with a possible hop; 500 or more give witnesses to two nodes or more; 10 chains or more are shorter than the witness to their node; and the closures say 2,500 times or more that a file reaches a column by an edge or more, 500 times or more a column of one external package.
#[test]
fn a_view_s_witnesses_are_the_model_s_within_each_universe() {
    let held = asked_over(0..625).unwrap();

    assert!(
        held.chains >= 120
            && held.narrowed >= 60
            && held.possible >= 5
            && held.batched >= 500
            && held.closed >= 2_500
            && held.outward >= 500
            && held.shorter >= 10,
        "{held:?}"
    );
}

/// A view's witnesses and closure are the model's over the second quarter of the seeds.
///
/// Scenario: as the first quarter's test, over the seeds 625 to 1,249.
///
/// Expected behavior:
/// - each of the view's answers, its witnesses, its chains and its closure, is the model's, as in the first quarter;
/// - the questions hold as many of each sort as in the first quarter.
#[test]
fn a_view_s_witnesses_of_the_second_quarter_are_the_model_s() {
    let held = asked_over(625..1250).unwrap();

    assert!(
        held.chains >= 120
            && held.narrowed >= 60
            && held.possible >= 5
            && held.batched >= 500
            && held.closed >= 2_500
            && held.outward >= 500
            && held.shorter >= 10,
        "{held:?}"
    );
}

/// A view's witnesses and closure are the model's over the third quarter of the seeds.
///
/// Scenario: as the first quarter's test, over the seeds 1,250 to 1,874.
///
/// Expected behavior:
/// - each of the view's answers, its witnesses, its chains and its closure, is the model's, as in the first quarter;
/// - the questions hold as many of each sort as in the first quarter.
#[test]
fn a_view_s_witnesses_of_the_third_quarter_are_the_model_s() {
    let held = asked_over(1250..1875).unwrap();

    assert!(
        held.chains >= 120
            && held.narrowed >= 60
            && held.possible >= 5
            && held.batched >= 500
            && held.closed >= 2_500
            && held.outward >= 500
            && held.shorter >= 10,
        "{held:?}"
    );
}

/// A view's witnesses and closure are the model's over the last quarter of the seeds.
///
/// Scenario: as the first quarter's test, over the seeds 1,875 to 2,499.
///
/// Expected behavior:
/// - each of the view's answers, its witnesses, its chains and its closure, is the model's, as in the first quarter;
/// - the questions hold as many of each sort as in the first quarter.
#[test]
fn a_view_s_witnesses_of_the_last_quarter_are_the_model_s() {
    let held = asked_over(1875..2500).unwrap();

    assert!(
        held.chains >= 120
            && held.narrowed >= 60
            && held.possible >= 5
            && held.batched >= 500
            && held.closed >= 2_500
            && held.outward >= 500
            && held.shorter >= 10,
        "{held:?}"
    );
}
