// SPDX-License-Identifier: MIT OR Apache-2.0
//! A shape of graph that the brute-force reading is given beside those that `strategy::graph` draws, with a rule drawn for it: three units in a ring that only a route passing a unit closes, so that a reading which takes each member's files apart is seen (1.6 and 1.32 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Edge, Graph, IMPORT_STATEMENT, Kind, Loads, Unit};
use crate::laws::{Mix, Random, edge, followed};
use crate::rules::{Form, Grain, Rule, Subject, Universe};
use crate::selector::Selector;

/// Returns a graph of six files, `m0.py` to `m5.py`, in three units of two,
/// `u1` to `u3`: an edge from the second file of each unit to the first of
/// the next, and from the second of `u3` to the first of `u1`, each certain,
/// at import and by an import statement, so that each unit reaches the
/// next directly and the one before only by passing the third, which the
/// route comes to at one file and leaves by the other; and an edge between
/// two other distinct files once in eight, drawn as `strategy::edge` draws
/// one, which may close a cycle more directly.
pub(super) fn ringed(random: &mut Random) -> Graph {
    let files: Vec<String> = (0..6).map(|at| format!("m{at}.py")).collect();
    let name = |at: usize| files.get(at).cloned().unwrap_or_default();
    let ring = [(1, 2), (3, 4), (5, 0)];
    let mut edges = Vec::new();
    for from in 0..6 {
        for to in 0..6 {
            let (one, other) = (name(from), name(to));
            if ring.contains(&(from, to)) {
                let certain = (Certainty::Certain, Loads::AtImport);
                edges.push(Edge::known(
                    &one,
                    &other,
                    certain.0,
                    certain.1,
                    IMPORT_STATEMENT,
                ));
            } else if from != to && random.one_in(8) {
                edges.push(edge(random, &one, &other, Mix::Mixed));
            }
        }
    }
    let units = (0..3)
        .map(|at| Unit {
            name: format!("u{}", at + 1),
            files: vec![name(2 * at), name(2 * at + 1)],
        })
        .collect();
    Graph::unchecked(files, edges, units)
}

/// Returns an acyclic rule of the units that hold a source file, following
/// what `strategy::followed` draws, avoiding one of the six files of
/// [`ringed`] once in three, so that a route may neither come to a unit
/// nor go on from it by that file.
pub(super) fn acyclic(random: &mut Random) -> Rule {
    let avoided = format!("m{}.py", random.below(6));
    let avoiding = random
        .one_in(3)
        .then(|| Selector::paths(&[avoided.as_str()]));
    Rule {
        id: "ring".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set: Selector::Kind(Kind::Source),
                grain: Grain::Units,
            },
            avoiding,
        },
        followed: followed(random),
        universe: Universe::Sources,
    }
}
