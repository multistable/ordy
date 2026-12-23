// SPDX-License-Identifier: MIT OR Apache-2.0
//! A model's graph frozen through a builder, for the engine to judge.

use std::collections::BTreeSet;

use graph::{Builder, Fails, Kind, Snapshot};
use model::graph::{Declared as Declares, Kind as Of};

use super::{by, certainty, loads};

/// Returns `graph` given to a builder and frozen, then opened: the first
/// part of a dotted name of an external package, or of a missing name, a
/// package with no file of the codebase, as a graph that names it holds one
/// (2.26 of `docs/spec/graph.md`); each file that has a module name given
/// one of its own; each missing import with how it fails.
#[expect(
    clippy::unwrap_used,
    reason = "a graph that the model draws freezes, as the graph crate's laws hold; a refusal is a crash that the harness reports with its seed"
)]
pub(crate) fn frozen(graph: &model::Graph) -> Snapshot {
    let mut builder = Builder::default();
    for file in graph.files() {
        let kind = match graph.kind(file) {
            Of::Source => Kind::Source,
            Of::Test => Kind::Test,
        };
        builder.file(file, kind);
    }
    for edge in graph.edges() {
        builder.edge(
            &edge.from,
            &edge.to,
            certainty(edge.certainty),
            loads(edge.loads),
            &edge.mechanism,
            None,
        );
    }
    for unit in graph.units() {
        let files: Vec<&str> = unit.files.iter().map(String::as_str).collect();
        builder.unit(&unit.name, &files);
    }
    let namespaces: BTreeSet<&str> = graph
        .externals()
        .iter()
        .filter_map(|edge| edge.package.split_once('.').map(|(first, _)| first))
        .chain(graph.missing().iter().filter_map(|import| {
            let (first, _) = import.name.split_once('.')?;
            (!first.is_empty()).then_some(first)
        }))
        .collect();
    for namespace in namespaces {
        builder.package(namespace);
    }
    for edge in graph.externals() {
        let entry = (loads(edge.loads), by(edge.means));
        builder.external_by(&edge.file, &edge.package, entry, None);
    }
    for (at, file) in graph.files().iter().enumerate() {
        if graph.named_files().contains(file) {
            builder.module(file, &format!("m{at}"));
        }
    }
    for import in graph.missing() {
        let fails = Fails {
            caught: import.caught,
            in_a_module: import.in_a_module,
            installed: import.installed,
            declared: match import.declared {
                Declares::Nothing => graph::Declared::Nothing,
                Declares::ExtensionModule => graph::Declared::Stub,
            },
            certainty: certainty(import.certainty),
            ..Fails::default()
        };
        builder.missing(&import.file, &import.name, loads(import.loads), None, fails);
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}
