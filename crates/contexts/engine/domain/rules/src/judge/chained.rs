// SPDX-License-Identifier: MIT OR Apache-2.0
//! The chain from one member's files to another's, the shortest and of the shortest the first by its route, each found for many members by one search (3.1 and 3.2 of `docs/spec/rules.md`; 3.6 and 3.16 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use graph::{FileId, Node, Role, Set, View, Witness};

use super::asked::Held;

/// Returns the set of the files of `held`.
pub(crate) fn own<R: Role>(held: &Held<R>) -> Set<R> {
    Set::of_files(held.files.iter().copied(), [])
}

/// Returns the nodes of `chain`, its first and each that a hop reaches.
fn route<R: Role>(chain: &Witness<R>) -> Vec<Node<R>> {
    std::iter::once(chain.start)
        .chain(chain.hops.iter().filter_map(graph::Hop::to))
        .collect()
}

/// Returns the chain on `view` from the files of `from` to those of each
/// member of `to`, by its place, taking no step in `avoided`: of the chains
/// to a member's files, the shortest, and of the shortest the first by its
/// route. One search serves every member, since the chain to a node is the
/// one that a search for it alone finds; a file that several members hold
/// ends a chain to each of them, as members that nest do (1.3 of
/// `docs/spec/rules.md`).
pub(crate) fn chains_to<'h, R: Role + 'h>(
    view: &View<'_, R>,
    from: &Held<R>,
    to: impl IntoIterator<Item = (usize, &'h Held<R>)>,
    avoided: &Set<R>,
) -> BTreeMap<usize, Witness<R>> {
    let mut owners: BTreeMap<FileId<R>, Vec<usize>> = BTreeMap::new();
    for (place, held) in to {
        for file in &held.files {
            owners.entry(*file).or_default().push(place);
        }
    }
    let mut chains: BTreeMap<usize, Witness<R>> = BTreeMap::new();
    if owners.is_empty() {
        return chains;
    }
    let targets = Set::of_files(owners.keys().copied(), []);
    for chain in view.chains(&own(from), &targets, avoided) {
        let Node::File(end) = chain.end() else {
            continue;
        };
        for place in owners.get(&end).into_iter().flatten() {
            let shorter = chains.get(place).is_none_or(|held| {
                (chain.hops.len(), route(&chain)) < (held.hops.len(), route(held))
            });
            if shorter {
                chains.insert(*place, chain.clone());
            }
        }
    }
    chains
}
