// SPDX-License-Identifier: MIT OR Apache-2.0
//! The universes that the strategies give a rule: by kind, or as a set that the rule names, and two universes of which one holds the other.

use crate::graph::{Graph, Kind};
use crate::rules::{Plain, Universe};

use super::super::random::Random;

/// Returns the universe of a rule, by one number below nine: the files of
/// both kinds where three divides it, three times in nine; a set of
/// [`named`] of at most two operators, which the rule names, at one and at
/// two, twice in nine; and the source files alone at the other four.
#[must_use]
pub fn universe(random: &mut Random, graph: &Graph) -> Universe {
    match random.below(9) {
        0 | 3 | 6 => Universe::WithTests,
        1 | 2 => Universe::Named(named(random, graph, 2)),
        _ => Universe::Sources,
    }
}

/// Returns a selector that names a universe on `graph`, of at most `depth`
/// operators: once in two, and at a depth of none, an atom; and otherwise
/// the union, the intersection or the difference of two such selectors,
/// each as likely. An atom is, twice in four, a list of the graph's paths,
/// each three times in four, now and then with a path that the graph lacks;
/// once, a unit, now and then one that the graph lacks; and once, a kind.
#[must_use]
pub fn named(random: &mut Random, graph: &Graph, depth: usize) -> Plain {
    if depth == 0 || random.one_in(2) {
        return match random.below(4) {
            0 | 1 => {
                let mut paths: Vec<String> = graph
                    .files()
                    .iter()
                    .filter(|_| !random.one_in(4))
                    .cloned()
                    .collect();
                if random.one_in(6) {
                    paths.push("absent.py".to_owned());
                }
                Plain::Paths(paths)
            }
            2 => {
                let names: Vec<String> =
                    graph.units().iter().map(|unit| unit.name.clone()).collect();
                let name = if random.one_in(5) {
                    None
                } else {
                    random.pick(&names).cloned()
                };
                Plain::Unit(name.unwrap_or_else(|| "absent".to_owned()))
            }
            _ => Plain::Kind(if random.one_in(2) {
                Kind::Source
            } else {
                Kind::Test
            }),
        };
    }
    let choice = random.below(3);
    let mut part = || Box::new(named(random, graph, depth - 1));
    match choice {
        0 => Plain::Union(part(), part()),
        1 => Plain::Intersection(part(), part()),
        _ => Plain::Difference(part(), part()),
    }
}

/// Returns two universes of `graph`, the second holding every file of the
/// first: once in four the source files and the files of both kinds; once
/// in four a set of [`named`] and the files of both kinds; and otherwise a
/// set of [`named`] and its union with another.
#[must_use]
pub fn nested(random: &mut Random, graph: &Graph) -> (Universe, Universe) {
    match random.below(4) {
        0 => (Universe::Sources, Universe::WithTests),
        1 => (
            Universe::Named(named(random, graph, 2)),
            Universe::WithTests,
        ),
        _ => {
            let set = named(random, graph, 2);
            let more = Box::new(named(random, graph, 2));
            let wider = Plain::Union(Box::new(set.clone()), more);
            (Universe::Named(set), Universe::Named(wider))
        }
    }
}
