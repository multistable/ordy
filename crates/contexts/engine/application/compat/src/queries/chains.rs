// SPDX-License-Identifier: MIT OR Apache-2.0
//! The chains of the module graph: the shortest chain from one end to another, whether one is, and the chains that share no import, found by the search of a pair's chains on the module graph's own view (7.9 to 7.11 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

use graph::{Certainty, FileId, Graph, Head, Node, View};

use super::{ModuleGraph, Unqueried};
use crate::chains::{apart, exists, first};
use crate::modules::Scope;

impl ModuleGraph {
    /// Returns the files and the nodes of `modules`, on the module graph's
    /// own graph: a squashed module imports nothing, so it starts no route.
    pub(super) fn nodes_of(
        &self,
        modules: &BTreeSet<&str>,
    ) -> (BTreeSet<FileId<Head>>, BTreeSet<Node<Head>>) {
        let nodes: BTreeSet<Node<Head>> = modules
            .iter()
            .filter_map(|module| self.nodes.get(*module).copied())
            .collect();
        let files = nodes
            .iter()
            .filter_map(|node| match node {
                Node::File(file) => Some(*file),
                Node::External(_) => None,
            })
            .collect();
        (files, nodes)
    }

    /// Returns `route`, its nodes by their modules.
    pub(super) fn named(&self, route: &[Node<Head>]) -> Vec<&str> {
        route
            .iter()
            .filter_map(|node| self.names.get(node).map(String::as_str))
            .collect()
    }

    /// Returns what `search` finds on the view of the imports that the
    /// queries follow, from the files of `from` to the nodes of `to`, with
    /// no step in a file of `avoided`.
    pub(super) fn searched<T>(
        &self,
        (from, to): (&BTreeSet<&str>, &BTreeSet<&str>),
        avoided: &BTreeSet<&str>,
        search: impl FnOnce(
            &View<'_, Head>,
            (&BTreeSet<FileId<Head>>, &BTreeSet<Node<Head>>),
            &BTreeSet<FileId<Head>>,
        ) -> T,
    ) -> T {
        let graph = Graph::<Head>::of(&self.snapshot);
        let view = graph.view(Certainty::Possible, &self.followed);
        let (starts, _) = self.nodes_of(from);
        let (_, ends) = self.nodes_of(to);
        let (avoided, _) = self.nodes_of(avoided);
        search(&view, (&starts, &ends), &avoided)
    }

    /// Returns the chain from the importing end to the imported one: the
    /// shortest route, and of the shortest the first by the paths of its
    /// modules' files (3.5 and 3.6 of `docs/spec/graph.md`), one of those
    /// that grimp may give; none where no route is.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold a module, and
    /// [`Unqueried::Shared`] where the two ends share one.
    pub fn shortest_chain(
        &self,
        (from, to): (&str, &str),
        scope: Scope,
    ) -> Result<Option<Vec<&str>>, Unqueried> {
        let ends = self.ends((from, to), scope)?;
        let route = self.searched((&ends.0, &ends.1), &BTreeSet::new(), first);
        Ok(route.map(|route| self.named(&route)))
    }

    /// Returns whether any chain goes from the importing end to the
    /// imported one.
    ///
    /// # Errors
    ///
    /// As [`ModuleGraph::shortest_chain`].
    pub fn chain_exists(&self, (from, to): (&str, &str), scope: Scope) -> Result<bool, Unqueried> {
        let ends = self.ends((from, to), scope)?;
        Ok(self.searched((&ends.0, &ends.1), &BTreeSet::new(), exists))
    }

    /// Returns the chains from the importing end to the imported one that
    /// share no import, as grimp finds them: the chain, then the chain on
    /// the graph without its imports, until none is left (5.1 of
    /// `docs/spec/compat.md`).
    ///
    /// # Errors
    ///
    /// As [`ModuleGraph::shortest_chain`].
    pub fn shortest_chains(
        &self,
        (from, to): (&str, &str),
        scope: Scope,
    ) -> Result<Vec<Vec<&str>>, Unqueried> {
        let ends = self.ends((from, to), scope)?;
        let routes = self.searched((&ends.0, &ends.1), &BTreeSet::new(), apart);
        Ok(routes.iter().map(|route| self.named(route)).collect())
    }
}
