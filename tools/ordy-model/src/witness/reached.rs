// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a question's reach or dependents holds: every node of the possible graph's answer, each certain where certain edges alone join it (section 3 of `docs/spec/questions.md`).

use std::collections::BTreeMap;

use crate::graph::{Certainty, Followed, Graph, dependents_avoiding, reach_avoiding};
use crate::selector::{Node, Nodes};

use super::chain::hops;

/// Which way a question follows the edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// As reach follows them, from a file to what it can load.
    Reach,
    /// As dependents does, from a file to what can load it.
    Dependents,
}

/// What a question's reach or dependents holds: each node, with how surely.
pub type Reached = BTreeMap<Node, Certainty>;

/// Returns the reach, or the dependents, of `asked` on `graph`, following
/// what `followed` follows and avoiding `avoided`: every node that the
/// possible graph so followed gives, so that none that the code could load
/// is missed, each `Certain` where the certain graph so followed gives it
/// too, and `Possible` otherwise (3.1 and 3.2 of `docs/spec/questions.md`).
#[must_use]
pub fn reached(
    graph: &Graph,
    asked: &Nodes,
    followed: &Followed,
    avoided: &Nodes,
    way: Way,
) -> Reached {
    let on = |certainty: Certainty| {
        let edges = hops(graph, certainty, followed);
        match way {
            Way::Reach => reach_avoiding(asked, &edges, avoided),
            Way::Dependents => dependents_avoiding(asked, &edges, avoided),
        }
    };
    let certain = on(Certainty::Certain);
    on(Certainty::Possible)
        .into_iter()
        .map(|node| {
            let certainty = if certain.contains(&node) {
                Certainty::Certain
            } else {
                Certainty::Possible
            };
            (node, certainty)
        })
        .collect()
}
