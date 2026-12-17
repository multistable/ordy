// SPDX-License-Identifier: MIT OR Apache-2.0
//! The external packages of a base and a head paired: by the same name, or by a name that one graph extends by whole parts where the other names it shorter (7.10 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use crate::graph::Graph;
use crate::selector::holds_package;

/// The pairs of an external package of the base and one of the head, each
/// by its dotted name, the base's first (7.10).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Paired(BTreeSet<(String, String)>);

impl Paired {
    /// Returns whether the base's package `base` and the head's package
    /// `head` are paired.
    #[must_use]
    pub fn pairs(&self, base: &str, head: &str) -> bool {
        self.0.contains(&(base.to_owned(), head.to_owned()))
    }

    /// Returns the head's packages paired with the base's package `base`,
    /// in the order of their names.
    #[must_use]
    pub fn heads(&self, base: &str) -> Vec<&str> {
        self.0
            .iter()
            .filter(|(one, _)| one == base)
            .map(|(_, other)| other.as_str())
            .collect()
    }

    /// Returns the base's packages paired with the head's package `head`,
    /// in the order of their names.
    #[must_use]
    pub fn bases(&self, head: &str) -> Vec<&str> {
        self.0
            .iter()
            .filter(|(_, other)| other == head)
            .map(|(one, _)| one.as_str())
            .collect()
    }

    /// Returns whether no package of either graph is paired with two of the
    /// other's (7.7).
    #[must_use]
    pub fn one_to_one(&self) -> bool {
        self.0
            .iter()
            .all(|(base, head)| self.heads(base).len() == 1 && self.bases(head).len() == 1)
    }
}

/// Returns the external packages of `base` and `head` paired (7.10): where
/// their names are the same; and where the name of one extends the other's
/// by whole dotted parts, the graph of the longer name names no package of
/// the shorter name, and the graph of the shorter names none of the
/// longer, as a head whose codebase gains the namespace package `google`
/// names `google.cloud` where its base names `google` (2.26 of
/// `docs/spec/graph.md`).
#[must_use]
pub fn paired(base: &Graph, head: &Graph) -> Paired {
    let names = |graph: &Graph| -> BTreeSet<String> {
        graph
            .externals()
            .iter()
            .map(|edge| edge.package.clone())
            .collect()
    };
    let (olds, news) = (names(base), names(head));
    let mut pairs = BTreeSet::new();
    for old in &olds {
        for new in &news {
            let extends = old != new && (holds_package(old, new) || holds_package(new, old));
            let apart = !news.contains(old) && !olds.contains(new);
            #[cfg(test)]
            let extends = extends
                && !super::super::fault::carries(super::super::fault::Fault::PairsNoPackage);
            if old == new || (extends && apart) {
                pairs.insert((old.clone(), new.clone()));
            }
        }
    }
    Paired(pairs)
}
