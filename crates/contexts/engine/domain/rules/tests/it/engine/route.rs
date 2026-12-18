// SPDX-License-Identifier: MIT OR Apache-2.0
//! A breach's chains and routes in the model's words.

use graph::{Graph, Hop, Node, Role, Witness};
use model::rules;
use ordy_rules as engine;

use super::member;

/// Returns the paths of the nodes of `chain`, in the route's order.
pub(super) fn route<R: Role>(graph: &Graph<'_, R>, chain: &Witness<R>) -> Vec<String> {
    let path = |node| match node {
        Node::File(file) => graph.path(file).unwrap_or_default().to_owned(),
        Node::External(package) => graph.external_name(package).unwrap_or_default().to_owned(),
    };
    std::iter::once(chain.start)
        .chain(chain.hops.iter().filter_map(Hop::to))
        .map(path)
        .collect()
}

/// Returns `route`, an acyclic rule's route on `graph`, in the model's
/// words: each chain by its files' paths, each member passed by its name.
pub(super) fn passing<R: Role>(graph: &Graph<'_, R>, route: &engine::Route<R>) -> rules::Route {
    rules::Route {
        chain: self::route(graph, &route.chain),
        passed: route
            .passed
            .iter()
            .map(|(passed, chain)| (member(passed), self::route(graph, chain)))
            .collect(),
    }
}
