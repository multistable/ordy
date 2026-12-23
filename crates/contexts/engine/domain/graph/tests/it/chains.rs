// SPDX-License-Identifier: MIT OR Apache-2.0
//! The witness and what a question reaches, held equal to the reference model's on drawn trees: nested folders, external packages of dotted names, pairs of files joined by edges of several manners, each point, sets avoided; and each hop's line, the least of those that its edge was given with. `views.rs` holds the witness on a view to the model's.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use model::graph::{Certainty as Sure, External, Followed as Follows, Kind as Of};
use model::laws::{Hand, Mix, Model, Random, followed, grown, set, tree};
use model::selector::{Node as Named, Nodes};
use model::witness::Way;
use model::{Implementation, Selector as Drawn};
use ordy_graph::{
    BuildError, Builder, Certainty, Direction, Followed, Graph, Head, Hop, Kind, Loads, Node,
    Point, Set, Snapshot,
};

use crate::drawn::by;

mod views;

/// A hop as both sides write it: the file it leaves, the node it reaches,
/// the certainty, hop word and mechanism of the edge it shows, and the
/// line that edge keeps.
type Written = (
    String,
    Named,
    Sure,
    model::graph::Loads,
    String,
    Option<NonZeroU32>,
);

/// The lines that the drawn graph gives its edges, by what tells two edges
/// apart and by how surely each was given, and its edges into packages,
/// each the least given: an edge kept as certain keeps the least line that
/// it was given with as certain, and one kept as possible the least of all
/// (2.32 of `docs/spec/graph.md`).
#[derive(Default)]
struct Lines {
    /// Of each edge between files: its two files, its mechanism, its hop
    /// word and how surely it was given.
    inside: BTreeMap<(String, String, String, model::graph::Loads, Sure), NonZeroU32>,
    /// Of each edge into a package: its file, the package, its mechanism
    /// and its hop word.
    outside: BTreeMap<(String, String, String, model::graph::Loads), NonZeroU32>,
}

/// Returns `graph` with no edge into an external package of one part that
/// a dotted package stands under, which a builder would refuse.
fn freezable(graph: model::Graph) -> Result<model::Graph, model::Malformed> {
    let dotted: BTreeSet<String> = graph
        .externals()
        .iter()
        .filter_map(|edge| edge.package.split_once('.'))
        .map(|(first, _)| first.to_owned())
        .collect();
    let kept: Vec<External> = graph
        .externals()
        .iter()
        .filter(|edge| !dotted.contains(&edge.package))
        .cloned()
        .collect();
    graph.with_externals(kept)
}

/// Returns `loads` in the engine's words.
const fn loads(loads: model::graph::Loads) -> Loads {
    match loads {
        model::graph::Loads::AtImport => Loads::AtImport,
        model::graph::Loads::Later => Loads::Later,
        model::graph::Loads::ForTypes => Loads::ForTypes,
    }
}

/// Returns `loads` in the model's words.
const fn modelled(loads: Loads) -> model::graph::Loads {
    match loads {
        Loads::AtImport => model::graph::Loads::AtImport,
        Loads::Later => model::graph::Loads::Later,
        Loads::ForTypes => model::graph::Loads::ForTypes,
    }
}

/// Returns `certainty` in the model's words.
const fn sure(certainty: Certainty) -> Sure {
    match certainty {
        Certainty::Certain => Sure::Certain,
        Certainty::Possible => Sure::Possible,
    }
}

/// Returns `graph` frozen, each edge given with the line of its place among
/// the graph's edges, from 1, and each edge into a package with the line of
/// its place among those, from 1; and the lines that each keeps. The
/// freeze's refusal where it makes no graph.
fn frozen(graph: &model::Graph) -> Result<(Snapshot, Lines), BuildError> {
    let mut builder = Builder::default();
    let mut lines = Lines::default();
    for file in graph.files() {
        let kind = match graph.kind(file) {
            Of::Source => Kind::Source,
            Of::Test => Kind::Test,
        };
        builder.file(file, kind);
    }
    let numbered = |at: usize| {
        NonZeroU32::new(u32::try_from(at + 1).unwrap_or(u32::MAX)).unwrap_or(NonZeroU32::MIN)
    };
    for (at, edge) in graph.edges().iter().enumerate() {
        let certainty = match edge.certainty {
            Sure::Certain => Certainty::Certain,
            Sure::Possible => Certainty::Possible,
        };
        let line = numbered(at);
        builder.edge(
            &edge.from,
            &edge.to,
            certainty,
            loads(edge.loads),
            &edge.mechanism,
            Some(line),
        );
        let key = (
            edge.from.clone(),
            edge.to.clone(),
            edge.mechanism.clone(),
            edge.loads,
            edge.certainty,
        );
        lines.inside.entry(key).or_insert(line);
    }
    let mut namespaces = BTreeSet::new();
    for (at, edge) in graph.externals().iter().enumerate() {
        if let Some((first, _)) = edge.package.split_once('.')
            && namespaces.insert(first)
        {
            builder.package(first);
        }
        let line = numbered(at);
        let entry = (loads(edge.loads), by(edge.means));
        builder.external_by(&edge.file, &edge.package, entry, Some(line));
        let key = (
            edge.file.clone(),
            edge.package.clone(),
            edge.means.mechanism().to_owned(),
            edge.loads,
        );
        lines.outside.entry(key).or_insert(line);
    }
    Ok((builder.freeze()?, lines))
}

/// Returns the engine's set of `nodes` on `graph`.
fn engine_set(graph: &Graph<'_, Head>, nodes: &Nodes) -> Set<Head> {
    let files = nodes.iter().filter_map(|node| match node {
        Named::File(path) => graph.file(path),
        Named::External(_) | Named::Missing(_) => None,
    });
    let packages = nodes.iter().filter_map(|node| match node {
        Named::External(name) => graph.external(name),
        Named::File(_) | Named::Missing(_) => None,
    });
    Set::of_files(files, packages)
}

/// Returns `node` of `graph` in the model's words.
fn named(graph: &Graph<'_, Head>, node: Node<Head>) -> Named {
    match node {
        Node::File(file) => Named::File(graph.path(file).unwrap_or_default().to_owned()),
        Node::External(package) => {
            Named::External(graph.external_name(package).unwrap_or_default().to_owned())
        }
    }
}

/// Returns each hop of the engine's witness as both sides write one.
fn engine_hops(graph: &Graph<'_, Head>, hops: &[Hop<Head>]) -> Vec<Written> {
    hops.iter()
        .map(|hop| {
            let from = graph.path(hop.from()).unwrap_or_default().to_owned();
            let (mechanism, line) = match hop {
                Hop::File(edge) => (
                    graph.label(edge.mechanism).unwrap_or_default().to_owned(),
                    graph.line(*edge),
                ),
                Hop::External(edge) => (
                    edge.means.mechanism().to_owned(),
                    graph.external_line(*edge),
                ),
                Hop::Missing(missing) => {
                    ("import statement".to_owned(), graph.written_line(*missing))
                }
            };
            let to = hop
                .to()
                .map_or_else(|| Named::Missing(String::new()), |to| named(graph, to));
            (
                from,
                to,
                sure(hop.certainty()),
                modelled(hop.loads()),
                mechanism,
                line,
            )
        })
        .collect()
}

/// Returns each hop of the model's witness as both sides write one, with
/// the line that the drawn graph gave its edge.
fn model_hops(lines: &Lines, hops: &[model::Hop]) -> Vec<Written> {
    hops.iter()
        .map(|hop| {
            let line = match &hop.to {
                Named::File(to) => lines
                    .inside
                    .get(&(
                        hop.from.clone(),
                        to.clone(),
                        hop.mechanism.clone(),
                        hop.loads,
                        hop.certainty,
                    ))
                    .copied(),
                Named::External(package) => lines
                    .outside
                    .get(&(
                        hop.from.clone(),
                        package.clone(),
                        hop.mechanism.clone(),
                        hop.loads,
                    ))
                    .copied(),
                Named::Missing(_) => None,
            };
            (
                hop.from.clone(),
                hop.to.clone(),
                hop.certainty,
                hop.loads,
                hop.mechanism.clone(),
                line,
            )
        })
        .collect()
}

/// Returns one step of the model's witness from `from` to `to` that
/// avoids nothing, drawn among its steps, its nodes between its first and
/// its last; nothing where it has none.
fn on_route(
    graph: &model::Graph,
    (from, to): (&Nodes, &Nodes),
    follows: &Follows,
    random: &mut Random,
) -> Nodes {
    let Some(chain) = Model.witness(graph, from, to, follows, &Nodes::new()) else {
        return Nodes::new();
    };
    let steps: Vec<Named> = chain
        .hops
        .iter()
        .take(chain.hops.len().saturating_sub(1))
        .map(|hop| hop.to.clone())
        .collect();
    if steps.is_empty() {
        return Nodes::new();
    }
    steps
        .get(random.below(steps.len()))
        .cloned()
        .into_iter()
        .collect()
}

/// A question drawn: the graph as the model holds it, frozen with the
/// lines given its edges, two sets, a set avoided and what is followed.
struct Case {
    /// The graph, as the model holds it.
    modelled: model::Graph,
    /// The graph frozen.
    snapshot: Snapshot,
    /// The lines that its edges keep.
    lines: Lines,
    /// The first set, the second, and the set avoided.
    sets: [Nodes; 3],
    /// What is followed.
    follows: Follows,
}

impl Case {
    /// Returns the case of `seed`: a tree of certain and possible edges,
    /// grown by certain edges and frozen; two sets drawn as selectors and
    /// named by the model; what is followed; and a set to avoid, none once
    /// in three, one drawn as a selector once in three, and else a step of
    /// the model's witness that avoids nothing, so that a set avoided often
    /// stands on the route that it must turn.
    fn drawn(seed: u64) -> Result<Self, String> {
        let mut random = Random::new(seed);
        let drawn = tree(&mut random, Mix::Mixed);
        let modelled =
            freezable(grown(&mut random, &drawn)).map_err(|fault| format!("{fault:?}"))?;
        let (snapshot, lines) = frozen(&modelled).map_err(|fault| format!("{fault:?}"))?;
        let of = |random: &mut Random| {
            let selector: Drawn = set(random, &modelled, 1, Hand::Nothing);
            Model
                .set(&modelled, &selector)
                .map_or_else(|_| Nodes::new(), |named| named.nodes(&modelled))
        };
        let from = of(&mut random);
        let to = of(&mut random);
        let follows = followed(&mut random);
        let avoided = match random.below(3) {
            0 => Nodes::new(),
            1 => of(&mut random),
            _ => on_route(&modelled, (&from, &to), &follows, &mut random),
        };
        Ok(Self {
            modelled,
            snapshot,
            lines,
            sets: [from, to, avoided],
            follows,
        })
    }

    /// Returns what is followed, in the engine's words.
    fn following(&self) -> Followed {
        let labels: Vec<&str> = self
            .follows
            .mechanisms
            .iter()
            .flatten()
            .map(String::as_str)
            .collect();
        let point = match self.follows.up_to {
            model::graph::Point::AtImport => Point::AtImport,
            model::graph::Point::Loaded => Point::Loaded,
            model::graph::Point::Mentioned => Point::Mentioned,
        };
        Followed::naming(point, &labels)
    }

    /// Returns the witness of each side, as both write it.
    fn witnesses(&self, graph: &Graph<'_, Head>) -> [Option<(Named, Vec<Written>)>; 2] {
        let [from, to, avoided] = &self.sets;
        let by_model = Model.witness(&self.modelled, from, to, &self.follows, avoided);
        let [from, to, avoided] = self.sets.each_ref().map(|nodes| engine_set(graph, nodes));
        let by_engine = graph.witness(&from, &to, &self.following(), &avoided);
        [
            by_engine.map(|chain| (named(graph, chain.start), engine_hops(graph, &chain.hops))),
            by_model.map(|chain| (chain.start.clone(), model_hops(&self.lines, &chain.hops))),
        ]
    }

    /// Returns whether the set avoided turns the model's witness: whether
    /// the witness avoiding it differs from the one avoiding nothing.
    fn turned(&self) -> bool {
        let [from, to, avoided] = &self.sets;
        !avoided.is_empty()
            && Model.witness(&self.modelled, from, to, &self.follows, avoided)
                != Model.witness(&self.modelled, from, to, &self.follows, &Nodes::new())
    }

    /// Returns what the reach of the first set and the dependents of the
    /// second hold, by the model and by the engine.
    fn reached(&self, graph: &Graph<'_, Head>) -> [Both; 2] {
        let [from, to, avoided] = &self.sets;
        let avoided_set = engine_set(graph, avoided);
        [
            (Way::Reach, Direction::Reach, from),
            (Way::Dependents, Direction::Dependents, to),
        ]
        .map(|(way, direction, nodes)| {
            let model: Vec<(Named, Sure)> = Model
                .reached(&self.modelled, nodes, &self.follows, avoided, way)
                .into_iter()
                .collect();
            let engine = graph.reached(
                &engine_set(graph, nodes),
                &self.following(),
                &avoided_set,
                direction,
            );
            let mut engine: Vec<(Named, Sure)> = engine
                .files
                .iter()
                .map(|(file, certainty)| (named(graph, Node::File(*file)), sure(*certainty)))
                .chain(engine.externals.iter().map(|(package, certainty)| {
                    (named(graph, Node::External(*package)), sure(*certainty))
                }))
                .collect();
            engine.sort();
            (model, engine)
        })
    }
}

/// What a set holds by the model, and by the engine: each member with how surely.
type Both = (Vec<(Named, Sure)>, Vec<(Named, Sure)>);

/// Asks the drawn question of each of `seeds` of the engine and of the
/// model, asserts that both answer alike, and returns how many have a
/// witness of a hop or more, one that is possible, one that ends at a
/// package, a reach that holds a possible member, and a set avoided that
/// turns the witness; the fault of a graph drawn that does not freeze.
fn asked_over(seeds: std::ops::Range<u64>) -> Result<[usize; 5], String> {
    let mut held = [0_usize; 5];
    for seed in seeds {
        let case = Case::drawn(seed)?;
        let graph: Graph<'_, Head> = Graph::of(&case.snapshot);

        let [by_engine, by_model] = case.witnesses(&graph);
        let reached = case.reached(&graph);

        assert_eq!(by_engine, by_model, "{seed}");
        for (model, engine) in &reached {
            assert_eq!(engine, model, "{seed}");
        }
        if let Some((_, hops)) = &by_model
            && !hops.is_empty()
        {
            held[0] += 1;
            held[1] += usize::from(hops.iter().any(|hop| hop.2 == Sure::Possible));
            held[2] += usize::from(
                hops.last()
                    .is_some_and(|hop| matches!(hop.1, Named::External(_))),
            );
        }
        held[3] += usize::from(reached[0].0.iter().any(|(_, sure)| *sure == Sure::Possible));
        held[4] += usize::from(case.turned());
    }
    Ok(held)
}

/// Returns whether `held`, what [`asked_over`] counts over 2,500 seeds,
/// holds enough of each sort of question to fail where the engine is wrong.
fn enough(held: [usize; 5]) -> bool {
    let least = [180, 15, 60, 280, 15];
    held.iter().zip(least).all(|(held, least)| *held >= least)
}

/// A drawn question's witness, and what its reach and its dependents hold, are the model's, hop by hop with each hop's manner and line, over the first quarter of the seeds.
///
/// Scenario: over the seeds 0 to 2,499, a tree of certain and possible edges is drawn and grown by certain edges, so that some pairs of files are joined by edges of several manners, and frozen, each edge given a line; two sets are drawn as selectors and named by the model; what is followed is drawn, up to each point and of some mechanisms; and a set to avoid: none, one drawn as a selector, or a step of the witness that avoids nothing, a third of the time each. The engine and the model each give the witness from the first set to the second, and the reach of the first and the dependents of the second.
///
/// Expected behavior:
/// - the engine's witness is the model's: the same start, and each hop from the same file to the same node with the same certainty, hop word and mechanism; or neither gives one;
/// - each hop's line is the least line that the drawn graph gave its edge as it is kept, by its certainty;
/// - the engine's reach and dependents hold the model's files and packages, each with the model's certainty;
/// - of the 2,500 questions, 180 or more have a witness of a hop or more, 15 or more a witness that is possible, 60 or more one that ends at a package, 280 or more a reach that holds a possible member, and 15 or more a set avoided that turns the witness from the route that it takes avoiding nothing.
#[test]
fn a_drawn_question_answers_what_the_model_answers() {
    let held = asked_over(0..2500).unwrap();

    assert!(enough(held), "{held:?}");
}

/// A drawn question answers as the model does over the second quarter of the seeds, the seed 4,246 among them, whose hop's line a key with no certainty misread.
///
/// Scenario: as the first quarter's test, over the seeds 2,500 to 4,999.
///
/// Expected behavior:
/// - each engine's answer is the model's, as in the first quarter;
/// - the questions hold as many of each sort as in the first quarter.
#[test]
fn a_drawn_question_of_the_second_quarter_answers_what_the_model_answers() {
    let held = asked_over(2500..5000).unwrap();

    assert!(enough(held), "{held:?}");
}

/// A drawn question answers as the model does over the third quarter of the seeds.
///
/// Scenario: as the first quarter's test, over the seeds 5,000 to 7,499.
///
/// Expected behavior:
/// - each engine's answer is the model's, as in the first quarter;
/// - the questions hold as many of each sort as in the first quarter.
#[test]
fn a_drawn_question_of_the_third_quarter_answers_what_the_model_answers() {
    let held = asked_over(5000..7500).unwrap();

    assert!(enough(held), "{held:?}");
}

/// A drawn question answers as the model does over the last quarter of the seeds.
///
/// Scenario: as the first quarter's test, over the seeds 7,500 to 9,999.
///
/// Expected behavior:
/// - each engine's answer is the model's, as in the first quarter;
/// - the questions hold as many of each sort as in the first quarter.
#[test]
fn a_drawn_question_of_the_last_quarter_answers_what_the_model_answers() {
    let held = asked_over(7500..10_000).unwrap();

    assert!(enough(held), "{held:?}");
}
