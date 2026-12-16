// SPDX-License-Identifier: MIT OR Apache-2.0
//! Names in the order of their bytes, each split into its parts once and held as a tree of them, on which a module expression is matched by the parts that it reaches, and not against every name (3.6 of `docs/spec/compat.md`).

use std::collections::{BTreeMap, BTreeSet};

/// One part of a name, below the part before it.
#[derive(Debug, Default)]
struct Node {
    /// The nodes of the parts that follow it, each by its text.
    below: BTreeMap<String, usize>,
    /// The place of the name that ends at it, where one does.
    ends: Option<usize>,
}

/// Names in order, and the tree of their parts: a node for each part
/// below the part before it, the root before every first part, and each
/// name ending at the node of its last part.
#[derive(Debug)]
pub(super) struct Names {
    /// The names, in the order of their bytes, each once.
    listed: Vec<String>,
    /// The tree's nodes, the root first.
    nodes: Vec<Node>,
}

impl Names {
    /// Returns `names`, each split once.
    pub(super) fn of(names: impl IntoIterator<Item = String>) -> Self {
        let mut listed: Vec<String> = names.into_iter().collect();
        listed.sort();
        listed.dedup();
        let mut nodes = vec![Node::default()];
        for (place, name) in listed.iter().enumerate() {
            let mut at = 0;
            for part in name.split('.') {
                let next = nodes.len();
                let Some(node) = nodes.get_mut(at) else {
                    break;
                };
                at = *node.below.entry(part.to_owned()).or_insert(next);
                if at == next {
                    nodes.push(Node::default());
                }
            }
            if let Some(node) = nodes.get_mut(at) {
                node.ends = Some(place);
            }
        }
        Self { listed, nodes }
    }

    /// Returns the place of `name` among the names, where it is one.
    pub(super) fn place(&self, name: &str) -> Option<usize> {
        self.listed
            .binary_search_by(|held| held.as_str().cmp(name))
            .ok()
    }

    /// Returns the name at `place`.
    pub(super) fn get(&self, place: usize) -> Option<&str> {
        self.listed.get(place).map(String::as_str)
    }

    /// Returns the names from the first that is not before `start`, in
    /// order.
    pub(super) fn from(&self, start: &str) -> &[String] {
        let first = self.listed.partition_point(|held| held.as_str() < start);
        self.listed.get(first..).unwrap_or_default()
    }

    /// Returns the places of the names whose parts match `pattern`'s, in
    /// order: `*` one part, `**` one part or more, and any other part
    /// itself. Each node is reached at each part of the pattern once at
    /// most, so that a pattern costs the nodes that its parts reach.
    pub(super) fn matching(&self, pattern: &[&str]) -> BTreeSet<usize> {
        // Before a pattern's first `**`, a node's depth is the part that it
        // is reached at, and after its one `**`, one way leads there; only a
        // second can reach one node at one part twice, and is kept from it.
        let twice = pattern.iter().filter(|part| **part == "**").count() > 1;
        let mut found = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut open = vec![(0, 0)];
        while let Some((at, part)) = open.pop() {
            if twice && !seen.insert((at, part)) {
                continue;
            }
            let Some(node) = self.nodes.get(at) else {
                continue;
            };
            match pattern.get(part).copied() {
                None => found.extend(node.ends),
                Some("**") => {
                    for below in node.below.values() {
                        open.push((*below, part + 1));
                        open.push((*below, part));
                    }
                }
                Some("*") => open.extend(node.below.values().map(|below| (*below, part + 1))),
                Some(text) => open.extend(node.below.get(text).map(|below| (*below, part + 1))),
            }
        }
        found
    }
}
