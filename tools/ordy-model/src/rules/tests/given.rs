// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graphs, sets and subjects that the tests of the rules are given.

use crate::graph::{Certainty, EVERY, Edge, File, Graph, Unit};
use crate::rules::{Form, Grain, Plain, Rule, Subject, Universe};
use crate::selector::Selector;

/// Returns the graph of `files`, the edges `edges` and `units`, which the
/// test knows to make one.
pub(super) fn graph(
    files: &[&str],
    edges: &[(&str, &str, Certainty)],
    units: &[(&str, &[&str])],
) -> Graph {
    Graph::new(
        files.iter().map(|&file| file.to_owned()).collect(),
        edges
            .iter()
            .map(|&(from, to, certainty)| Edge::new(from, to, certainty))
            .collect(),
        units
            .iter()
            .map(|&(name, files)| Unit::new(name, files))
            .collect(),
    )
    .unwrap()
}

/// Returns the list of `files`.
pub(super) fn files(files: &[&str]) -> Vec<File> {
    files.iter().map(|&file| file.to_owned()).collect()
}

/// Returns the subject of the paths `paths`, at the grain of files.
pub(super) fn of_files(paths: &[&str]) -> Subject {
    Subject {
        set: Selector::paths(paths),
        grain: Grain::Files,
    }
}

/// Returns the subject of the paths `paths`, at the grain of units.
pub(super) fn of_units(paths: &[&str]) -> Subject {
    Subject {
        set: Selector::paths(paths),
        grain: Grain::Units,
    }
}

/// Returns the rule `rule` of `form`, following every edge, of `universe`.
pub(super) fn rule(form: Form, universe: Universe) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form,
        followed: EVERY.clone(),
        universe,
    }
}

/// Returns the rule `rule` of `form`, following every edge, that names as
/// its universe the files at `paths`.
pub(super) fn naming(form: Form, paths: &[&str]) -> Rule {
    rule(form, Universe::Named(Plain::paths(paths)))
}
