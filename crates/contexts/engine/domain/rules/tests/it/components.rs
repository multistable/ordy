// SPDX-License-Identifier: MIT OR Apache-2.0
//! An acyclic rule at the grain of files on graphs whose components hold many files, judged by the engine as the reference model judges it (1.6, 2.1, 3.1 and section 5 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use model::Selector;
use model::graph::{Graph, Malformed};
use model::laws::{self, Case, Implementation, Mix, Model, Outcome, Random, check};
use model::rules::{Form, Grain, Rule, Subject, Universe};

use crate::engine::Engine;

/// Returns a graph of twelve to thirty files, `p00.py` on, whose edges make
/// large components: a ring through a third of the files or more, a second
/// ring once in two, and an edge between two distinct files once in as
/// many times as there are files, each drawn as `laws::edge` draws one, so
/// that a rule that follows some edges alone sees a ring broken or split.
pub(crate) fn tangled(random: &mut Random) -> Result<Graph, Malformed> {
    let files: Vec<String> = (0..12 + random.below(19))
        .map(|at| format!("p{at:02}.py"))
        .collect();
    let mut pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
    for _ in 0..=usize::from(random.one_in(2)) {
        let mut order: Vec<usize> = (0..files.len()).collect();
        random.shuffle(&mut order);
        order.truncate(files.len() / 3 + random.below(files.len() * 2 / 3));
        for (at, from) in order.iter().enumerate() {
            if let Some(to) = order.get(at + 1).or_else(|| order.first())
                && from != to
            {
                pairs.insert((*from, *to));
            }
        }
    }
    for from in 0..files.len() {
        for to in 0..files.len() {
            if from != to && random.one_in(files.len()) {
                pairs.insert((from, to));
            }
        }
    }
    let edges = pairs
        .into_iter()
        .filter_map(|(from, to)| Some((files.get(from)?, files.get(to)?)))
        .map(|(from, to)| laws::edge(random, from, to, Mix::Mixed))
        .collect();
    Graph::new(files, edges, Vec::new())
}

/// Returns an acyclic rule at the grain of files over `graph`: of every
/// source file once in three, and otherwise of each file once in two,
/// following what `laws::followed` draws, in the source files.
pub(crate) fn acyclic(random: &mut Random, graph: &Graph) -> Rule {
    let set = if random.one_in(3) {
        Selector::Kind(model::graph::Kind::Source)
    } else {
        let paths: Vec<&str> = graph
            .files()
            .iter()
            .filter(|_| random.one_in(2))
            .map(String::as_str)
            .collect();
        Selector::paths(&paths)
    };
    Rule {
        id: "acyclic".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set,
                grain: Grain::Files,
            },
            avoiding: None,
        },
        followed: laws::followed(random),
        universe: Universe::Sources,
    }
}

/// The engine lists each pair of members in one large component as the model does, each with the model's certainty and cycle, and gives the model's verdict.
///
/// Scenario: over the seeds 0 to 199, a graph of `tangled`, of twelve to thirty files with one or two rings and many more edges of each certainty, hop word and mechanism, and an acyclic rule at the grain of files over some of its files or all, following what `laws::followed` draws, are judged by the engine and by the model.
///
/// Expected behavior:
/// - each judgment is the model's: the same breaches, each with its certainty and its chain there and back, and the same verdict;
/// - the property holds on enough cases able to fail, those with three breaches or more.
#[test]
fn the_engine_lists_the_pairs_of_a_large_component_as_the_model_does() {
    let outcome = check(0..200, |random| {
        let graph = tangled(random).map_err(|malformed| format!("{malformed:?}"))?;
        let rule = acyclic(random, &graph);
        let judged = Engine
            .judge(&graph, &rule)
            .map_err(|_| "refused".to_owned())?;
        let model = Model
            .judge(&graph, &rule)
            .map_err(|_| "refused".to_owned())?;
        if judged != model {
            return Err(format!(
                "rules 1.6, 2.1 and 3.1 do not hold: {rule:?} on {graph:?}: {judged:?} against {model:?}"
            ));
        }
        Ok(Case {
            met: !model.breaches.is_empty(),
            could_fail: model.breaches.len() > 2,
        })
    });

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}
