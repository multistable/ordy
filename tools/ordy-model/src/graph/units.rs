// SPDX-License-Identifier: MIT OR Apache-2.0
//! The unit graph, read on files (4.3, 4.4 and 4.6 to 4.8 of `docs/spec/graph.md`).

use super::edges::{Edge, External};
use super::given::{File, Graph};

/// Returns the unit graph of `graph`: the same files, kinds and units, each file
/// joined by a certain edge to every file of its own unit, followed at every
/// point and with every set of mechanisms, and each file of one unit, or a
/// file in none, joined to every file of a unit, the same unit included,
/// wherever an edge of `graph` goes from the first to the second, by an edge
/// of that edge's certainty, hop word and mechanism (4.3, 4.6); and each
/// file of one unit, or a file in none, given an edge into an external
/// package wherever a file of it has one, with that edge's hop word (4.8).
#[must_use]
pub fn unit_graph(graph: &Graph) -> Graph {
    let mut edges = Vec::new();
    for edge in graph.edges() {
        for from in node(graph, &edge.from) {
            for to in node(graph, &edge.to) {
                edges.push(Edge::known(
                    &from,
                    &to,
                    edge.certainty,
                    edge.loads,
                    &edge.mechanism,
                ));
            }
        }
    }
    let externals = graph
        .externals()
        .iter()
        .flat_map(|edge| {
            node(graph, &edge.file).into_iter().map(|file| External {
                file,
                package: edge.package.clone(),
                loads: edge.loads,
                means: edge.means,
            })
        })
        .collect();
    Graph::joined(
        graph.files().to_vec(),
        edges,
        graph.units().to_vec(),
        graph.tests().to_vec(),
    )
    .leading_out(externals)
}

/// Returns the files that `file` is merged with: those of its unit, or the
/// file alone where it is in no unit.
fn node(graph: &Graph, file: &File) -> Vec<File> {
    graph
        .units()
        .iter()
        .find(|unit| unit.files.contains(file))
        .map_or_else(|| vec![file.clone()], |unit| unit.files.clone())
}
