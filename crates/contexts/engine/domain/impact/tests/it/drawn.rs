// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine's one walk held equal to the reference model's two whole walks, on changes drawn from seeds.

use std::collections::BTreeSet;

use graph::{
    Alignment, Base, Builder, Certainty, Edge, Graph, Head, Kind, Loads, Means, Role, Snapshot,
};
use model::graph::{Certainty as Sure, Loads as When, Means as Known};
use model::impact::{self, Chain as Drawn, End};
use model::laws::{Case, Outcome, change, check};
use model::{Hop, Node};
use ordy_impact::{Chain, Chains, Change, Reason, Start, Step, select};

/// Returns `graph`, a model's, given to a builder and frozen, then opened.
#[expect(
    clippy::unwrap_used,
    reason = "a graph that the model draws freezes, as the graph crate's laws hold; a refusal is a crash that the harness reports with its seed"
)]
pub(crate) fn frozen(graph: &model::Graph) -> Snapshot {
    Snapshot::open(given(graph).freeze().unwrap().into_bytes()).unwrap()
}

/// Returns a builder given `graph`, a model's: its files, its edges and its
/// edges into external packages, the first part of a dotted name a package
/// with no file.
pub(crate) fn given(graph: &model::Graph) -> Builder {
    let mut builder = Builder::default();
    for file in graph.files() {
        builder.file(file, Kind::Source);
    }
    for edge in graph.edges() {
        let (certainty, loads) = (certainty(edge.certainty), loads(edge.loads));
        builder.edge(
            &edge.from,
            &edge.to,
            certainty,
            loads,
            &edge.mechanism,
            None,
        );
    }
    let dotted = graph.externals().iter();
    let spaces: BTreeSet<&str> = dotted
        .filter_map(|edge| edge.package.split_once('.').map(|(first, _)| first))
        .collect();
    for space in spaces {
        builder.package(space);
    }
    for edge in graph.externals() {
        let entry = (loads(edge.loads), by(edge.means));
        builder.external_by(&edge.file, &edge.package, entry, None);
    }
    builder
}

/// Returns `certainty` in the engine's words.
pub(crate) const fn certainty(certainty: Sure) -> Certainty {
    match certainty {
        Sure::Certain => Certainty::Certain,
        Sure::Possible => Certainty::Possible,
    }
}

/// Returns `means` in the engine's words.
const fn by(means: Known) -> Means {
    match means {
        Known::Statement => Means::Statement,
        Known::Declaration => Means::Declaration,
        Known::Call => Means::Call,
    }
}

/// Returns `loads` in the engine's words.
const fn loads(loads: When) -> Loads {
    match loads {
        When::AtImport => Loads::AtImport,
        When::Later => Loads::Later,
        When::ForTypes => Loads::ForTypes,
    }
}

/// A hop, by the paths of its files, its certainty, its hop word and its
/// label.
type Told = (String, String, Certainty, Loads, String);

/// Returns the hop that shows `edge` of `graph`.
fn told<R: Role>(graph: &Graph<'_, R>, edge: Edge<R>) -> Told {
    let path = |file| graph.path(file).unwrap_or_default().to_owned();
    let label = graph.label(edge.mechanism).unwrap_or_default().to_owned();
    (
        path(edge.from),
        path(edge.to),
        edge.certainty,
        edge.loads,
        label,
    )
}

/// Returns a hop of the model's.
fn drawn_hop(hop: &Hop) -> Told {
    let to = match &hop.to {
        Node::File(path) | Node::External(path) | Node::Missing(path) => path.clone(),
    };
    let (sure, when) = (certainty(hop.certainty), loads(hop.loads));
    (hop.from.clone(), to, sure, when, hop.mechanism.clone())
}

/// Returns the reason that the model's `chain` gives, as `owed` tells one.
fn reason(chain: &Drawn) -> Reason {
    Reason::Reached {
        certainty: certainty(chain.certainty()),
        hops: chain.hops.len(),
        start: match chain.end.clone() {
            End::Touched(path) => Start::Touched(path),
            End::Differing(path) => Start::Differing(path),
            End::LoadsAny(path) => Start::LoadsAny(path),
        },
    }
}

/// The tests that one walk on the base's graph owes are those that two whole walks owe, each with the same reason and the same chain, and so are the files that no test reaches.
///
/// Scenario: over the seeds 0 to 3999, a change drawn by `laws::change`, files added, removed and edited and files left alone whose edges differ, its two graphs frozen and aligned; and the model's answer, from a walk of the base's graph and one of the head's.
///
/// Expected behavior:
/// - the selection holds the model's tests, in the order of their paths, each with the model's reason: its end, its hops and its certainty;
/// - the chain asked of each test has the model's hops, each by its files, certainty, hop word and label, and the selection's end and certainty;
/// - it counts the head's test modules, and its causes count each test once;
/// - its files that no test reaches are the model's;
/// - the outcome holds, so one change in ten or more owes a test by a chain.
#[test]
fn one_walk_owes_what_two_whole_walks_owe() {
    let outcome = check(0..4000, |random| {
        let drawn = change(random);
        let (old, new) = (frozen(&drawn.base), frozen(&drawn.head));
        let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
        let aligned = Alignment::of(base, head);
        let paths = |files: &'_ model::Files| -> Vec<String> { files.iter().cloned().collect() };
        let (touched, any) = (paths(&drawn.touched), paths(&drawn.loads_any));
        let asked = Change::new(
            &aligned,
            touched.iter().map(String::as_str),
            any.iter().map(String::as_str),
        );
        let selection = select(&head, std::slice::from_ref(&asked), Chains::Left);
        let expected = impact::owed(&drawn);

        let given: Vec<(String, Reason)> = selection
            .tests
            .iter()
            .map(|owed| (owed.path.clone(), owed.reason.clone()))
            .collect();
        let modelled: Vec<(String, Reason)> = expected
            .iter()
            .map(|(path, why)| match why {
                impact::Reason::Changed => (path.clone(), Reason::Changed),
                impact::Reason::Reached(chain) => (path.clone(), reason(chain)),
            })
            .collect();
        if given != modelled {
            return Err(format!("{given:?}, {modelled:?} of {drawn:?}"));
        }
        let mut telling = false;
        for (path, why) in &expected {
            let chain = asked.chain(path);
            let steps = |chain: &Chain| -> Option<Vec<Told>> {
                let steps = chain.steps.iter();
                steps
                    .map(|step| match step {
                        Step::Base(edge) => Some(told(&base, *edge)),
                        Step::Head(edge) => Some(told(&head, *edge)),
                        Step::Recorded { .. } => None,
                    })
                    .collect()
            };
            let agrees = match (why, &chain) {
                (impact::Reason::Changed, None) => true,
                (impact::Reason::Reached(model), Some(chain)) => {
                    let hops: Vec<Told> = model.hops.iter().map(drawn_hop).collect();
                    telling |= !hops.is_empty();
                    let said = Reason::Reached {
                        certainty: chain.certainty(),
                        hops: chain.steps.len(),
                        start: chain.start.clone(),
                    };
                    steps(chain) == Some(hops) && said == reason(model)
                }
                (impact::Reason::Changed, Some(_)) | (impact::Reason::Reached(_), None) => false,
            };
            if !agrees {
                return Err(format!("{path}: {chain:?}, {why:?} of {drawn:?}"));
            }
        }
        let counted: usize = selection.causes.iter().map(|cause| cause.tests).sum();
        if (selection.suite, counted) != (drawn.suite().len(), expected.len()) {
            return Err(format!("{selection:?} of {drawn:?}"));
        }
        if selection.untested != paths(&impact::untested(&drawn)) {
            return Err(format!("{:?} untested of {drawn:?}", selection.untested));
        }
        Ok(Case {
            met: !expected.is_empty(),
            could_fail: telling,
        })
    });

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}
