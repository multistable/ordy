// SPDX-License-Identifier: MIT OR Apache-2.0
//! The layered search of one view from a set, for one node of a second set or for every one, and the chain that it gives to each node reached (3.5, 3.6, 3.11 and 3.14 to 3.18 of `docs/spec/graph.md`).

use crate::edge::Edge;
use crate::graph::Onward;
use crate::id::{ExternalId, FileId, MechanismId, Role};
use crate::link::IMPORT_STATEMENT;
use crate::row::Row;

use super::chain::{Hop, Node, Witness};
use super::walk::{Nodes, Walked, Ways, counted};

/// When a search ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Until {
    /// At the layer that first holds a node of the second set.
    First,
    /// At the layer after which no node of the second set is left to reach,
    /// or none is left to walk from.
    Every,
}

/// The breadth-first search of one view: for each file the layer at which
/// a route from the first set first reaches it, the layer of each external
/// package so, and the files of each layer.
pub(super) struct Search<'s, 'bytes, R: Role> {
    /// The edges followed.
    ways: &'s Ways<'bytes, R>,
    /// The graph's edge rows, read onward.
    rows: Onward<'bytes, R>,
    /// The target sets read: a target set's files are reached at the layer
    /// after the first file that reads it, so no later layer finds one new.
    walked: Walked,
    /// The second set.
    to: &'s Nodes<R>,
    /// The set avoided.
    avoided: &'s Nodes<R>,
    /// The layer of each file reached, by its index, from 1; 0 for one not
    /// reached.
    file_layer: Vec<u32>,
    /// The layer of each external package reached, by its index, from 1.
    package_layer: Vec<u32>,
    /// The files of each layer, the first set's in the first, each in the
    /// order in which it was reached: no reading of a layer depends on its
    /// order.
    layers: Vec<Vec<FileId<R>>>,
    /// The external packages of the first set.
    packages: Vec<ExternalId<R>>,
    /// For each file reached past the first layer, by its index, the file
    /// of the layer before that first reached it; `u32::MAX` for none.
    file_parents: Vec<u32>,
    /// For each external package reached past the first layer, likewise.
    package_parents: Vec<u32>,
    /// When the search ends.
    until: Until,
    /// How many nodes of the second set are not reached yet.
    left: usize,
    /// Whether the search ends at the layer being walked.
    ended: bool,
}

impl<'s, 'bytes, R: Role> Search<'s, 'bytes, R> {
    /// Returns the search from `from` to `to` on `ways`, avoiding
    /// `avoided`, walked layer by layer until a layer holds a node of `to`,
    /// or until every node of `to` that it reaches is reached, as `until`
    /// says.
    pub(super) fn new(
        ways: &'s Ways<'bytes, R>,
        from: &Nodes<R>,
        to: &'s Nodes<R>,
        avoided: &'s Nodes<R>,
        until: Until,
    ) -> Self {
        let graph = ways.view.graph();
        let mut search = Self {
            ways,
            rows: graph.onward(),
            walked: Walked::default(),
            to,
            avoided,
            file_layer: vec![0; graph.files().len()],
            package_layer: vec![0; graph.externals().len()],
            layers: vec![from.0.iter().collect()],
            packages: from.1.iter().collect(),
            file_parents: vec![u32::MAX; graph.files().len()],
            package_parents: vec![u32::MAX; graph.externals().len()],
            until,
            left: to.0.iter().count() + to.1.iter().count(),
            ended: false,
        };
        for file in from.0.iter() {
            search.mark(Node::File(file), 1, None);
        }
        for package in from.1.iter() {
            search.mark(Node::External(package), 1, None);
        }
        while !search.ended && search.layers.last().is_some_and(|layer| !layer.is_empty()) {
            search.grow();
        }
        search
    }

    /// Marks `node` as reached at `layer`, counted from 1, by `parent`,
    /// where it is not yet, and notes whether it is of the second set;
    /// returns whether it was not reached.
    fn mark(&mut self, node: Node<R>, layer: u32, parent: Option<FileId<R>>) -> bool {
        let (slot, parents) = match node {
            Node::File(file) => (
                self.file_layer.get_mut(at(file.index())),
                self.file_parents.get_mut(at(file.index())),
            ),
            Node::External(package) => (
                self.package_layer.get_mut(at(package.index())),
                self.package_parents.get_mut(at(package.index())),
            ),
        };
        let marked = match slot {
            Some(slot) if *slot == 0 => {
                *slot = layer;
                if let (Some(held), Some(parent)) = (parents, parent) {
                    *held = parent.index();
                }
                true
            }
            Some(_) | None => false,
        };
        if marked && self.ending(node) {
            self.left = self.left.saturating_sub(1);
            self.ended = match self.until {
                Until::First => true,
                Until::Every => self.left == 0,
            };
        }
        marked
    }

    /// Returns whether `node` is of the second set.
    fn ending(&self, node: Node<R>) -> bool {
        match node {
            Node::File(file) => self.to.0.contains(file),
            Node::External(package) => self.to.1.contains(package),
        }
    }

    /// Returns the layer, counted from 1, at which `node` was reached; 0
    /// where it was not.
    fn layer(&self, node: Node<R>) -> u32 {
        match node {
            Node::File(file) => self.file_layer.get(at(file.index())),
            Node::External(package) => self.package_layer.get(at(package.index())),
        }
        .copied()
        .unwrap_or(0)
    }

    /// Adds the next layer: the files that a file of the last reaches by
    /// one followed edge and that no layer holds, and marks the external
    /// packages that it has a followed edge into, each with the file that
    /// first reached it. The last layer is walked in its order, and the
    /// files that one file reaches first stand in the order of their paths.
    /// A file avoided goes on only from the first layer.
    fn grow(&mut self) {
        let depth = self.layers.len();
        let next_layer = layer_of(depth);
        let last = self.layers.last().cloned().unwrap_or_default();
        let mut next = Vec::new();
        let (ways, rows) = (self.ways, self.rows);
        let mut walked = std::mem::take(&mut self.walked);
        for file in last {
            if depth > 1 && self.avoided.0.contains(file) {
                continue;
            }
            let first = next.len();
            ways.onward(&rows, file, &mut walked, |to| {
                if self.mark(Node::File(to), next_layer, Some(file)) {
                    next.push(to);
                }
            });
            if let Some(reached) = next.get_mut(first..) {
                reached.sort_unstable();
            }
            ways.outward(file, &mut walked, |package| {
                self.mark(Node::External(package), next_layer, Some(file));
            });
        }
        self.walked = walked;
        self.layers.push(next);
    }

    /// Returns the nodes that `file`, of the layer at `depth`, steps to on
    /// a followed edge and that the next layer holds, each as often as an
    /// edge joins them.
    fn steps(
        &self,
        file: FileId<R>,
        depth: usize,
    ) -> impl Iterator<Item = Node<R>> + use<'_, 's, 'bytes, R> {
        let next = layer_of(depth + 1);
        let files = self.ways.files_after(&self.rows, file).map(Node::File);
        let packages = self.ways.out_of(file).map(Node::External);
        files
            .chain(packages)
            .filter(move |node| self.layer(*node) == next)
    }

    /// Returns the nodes of the second set that the layer at `last`, the
    /// search's last, holds.
    fn ends_at(&self, last: usize) -> Vec<Node<R>> {
        let files = self
            .layers
            .get(last)
            .into_iter()
            .flatten()
            .map(|file| Node::File(*file));
        let packages: Vec<Node<R>> = if last == 0 {
            self.packages
                .iter()
                .map(|package| Node::External(*package))
                .collect()
        } else {
            self.to
                .1
                .iter()
                .filter(|package| self.layer(Node::External(*package)) == layer_of(last))
                .map(Node::External)
                .collect()
        };
        files
            .chain(packages)
            .filter(|node| self.ending(*node))
            .collect()
    }

    /// Returns, back from `ends`, the nodes of the second set in the layer
    /// at `last`, the files that lie on a shortest route, none avoided past
    /// the first layer: one row for the whole search, since each file
    /// stands in one layer alone.
    fn useful(&self, last: usize, ends: &[Node<R>]) -> Useful<R> {
        let mut useful = Useful {
            files: Row::none(),
            packages: Row::none(),
        };
        for node in ends {
            match node {
                Node::File(file) => {
                    useful.files.insert(*file);
                }
                Node::External(package) => {
                    useful.packages.insert(*package);
                }
            }
        }
        for depth in (0..last).rev() {
            let on: Vec<FileId<R>> = self
                .layers
                .get(depth)
                .into_iter()
                .flatten()
                .copied()
                .filter(|file| depth == 0 || !self.avoided.0.contains(*file))
                .filter(|file| self.steps(*file, depth).any(|node| useful.holds(node)))
                .collect();
            for file in on {
                useful.files.insert(file);
            }
        }
        useful
    }

    /// Returns the witness that the search found: from the least node of
    /// the first layer that lies on a shortest route, at each layer the
    /// least that the one before steps to and that lies on one (3.5, 3.6,
    /// 3.18); each hop the edge that it shows (3.11).
    pub(super) fn witness(&self) -> Option<Witness<R>> {
        let last = self.layers.len().checked_sub(1)?;
        let ends = self.ends_at(last);
        if ends.is_empty() {
            return None;
        }
        let useful = self.useful(last, &ends);
        let start = if last == 0 {
            ends.iter().min().copied()?
        } else {
            let first = self.layers.first()?;
            Node::File(
                first
                    .iter()
                    .copied()
                    .filter(|file| useful.files.contains(*file))
                    .min()?,
            )
        };
        let mut hops = Vec::with_capacity(last);
        let mut at = start;
        for depth in 0..last {
            let Node::File(file) = at else {
                return None;
            };
            let next = self
                .steps(file, depth)
                .filter(|node| useful.holds(*node))
                .min()?;
            hops.push(self.shown(file, next)?);
            at = next;
        }
        Some(Witness { start, hops })
    }

    /// Returns the hop from `file` to `next`: of the followed edges that
    /// join them, the first by hop word, at import before later before for
    /// types only, then a certain one before a possible one, then one that
    /// keeps a line before one that keeps none, then one by an import
    /// statement before any other, then by the mechanism's label; into a
    /// package too (3.11, 3.17), of whose certain edges only a statement's
    /// and a declaration's may stand beside each other. On the certain view
    /// every edge is certain.
    fn shown(&self, file: FileId<R>, next: Node<R>) -> Option<Hop<R>> {
        let view = &self.ways.view;
        match next {
            Node::File(to) => {
                if !(view.holds(file) && view.holds(to)) || view.cuts(file, to) {
                    return None;
                }
                let graph = view.graph();
                let statement = graph.mechanism(IMPORT_STATEMENT);
                self.rows
                    .rows(file)
                    .filter(|(manner, target)| {
                        counted();
                        view.reads_manner(*manner) && self.rows.goes_to(*target, to)
                    })
                    .map(|(manner, _)| Edge {
                        from: file,
                        to,
                        mechanism: MechanismId::new(u32::from(manner.mechanism)),
                        loads: manner.loads,
                        certainty: manner.certainty,
                    })
                    .min_by_key(|edge| {
                        let lineless = graph.line(*edge).is_none();
                        let other = Some(edge.mechanism) != statement;
                        let label = edge.mechanism.index();
                        (edge.loads, edge.certainty, lineless, other, label)
                    })
                    .map(Hop::File)
            }
            Node::External(package) => self
                .ways
                .followed_into(file, package)
                .min_by_key(|edge| {
                    let lineless = view.graph().external_line(*edge).is_none();
                    (edge.loads, edge.means.certainty(), lineless, edge.means)
                })
                .map(Hop::External),
        }
    }
}

impl<R: Role> Search<'_, '_, R> {
    /// Returns whether the search reached `node`.
    pub(super) fn reached(&self, node: Node<R>) -> bool {
        self.layer(node) > 0
    }

    /// Returns whether the search met an edge that it did not follow for its
    /// certainty alone, from a file that it walked from: on a view
    /// of the certain graph, a possible edge that the possible graph would
    /// follow.
    pub(super) fn passed_a_possible_edge(&self) -> bool {
        self.walked.passed
    }

    /// Returns the witness from the first set to `end`, a node that the
    /// search reached: read back from `end` along the file that first
    /// reached each node. The layers are walked each in the order of the
    /// chains that reach their files, a layer's files in that order, and
    /// those that one file reaches first in the order of their paths, so
    /// the file that first reaches a node is the one whose chain comes
    /// first, and the chain read back is the first of the shortest (3.5,
    /// 3.6, 3.18); each hop the edge that it shows (3.11). It is the
    /// witness of a search for `end` alone.
    pub(super) fn witness_to(&self, end: Node<R>) -> Option<Witness<R>> {
        let last = usize::try_from(self.layer(end).checked_sub(1)?).ok()?;
        let mut route = Vec::with_capacity(last + 1);
        route.push(end);
        let mut at = end;
        for _ in 0..last {
            let before = match at {
                Node::File(file) => self.file_parents.get(self::at(file.index())),
                Node::External(package) => self.package_parents.get(self::at(package.index())),
            };
            let before = FileId::new(*before.filter(|before| **before != u32::MAX)?);
            route.push(Node::File(before));
            at = Node::File(before);
        }
        route.reverse();
        let start = *route.first()?;
        let hops = route
            .windows(2)
            .map(|pair| match pair {
                [Node::File(file), next] => self.shown(*file, *next),
                _ => None,
            })
            .collect::<Option<Vec<Hop<R>>>>()?;
        Some(Witness { start, hops })
    }
}

/// The nodes of a search that lie on a shortest route.
struct Useful<R: Role> {
    /// The files, of every layer.
    files: Row<FileId<R>>,
    /// The external packages, each of the last layer.
    packages: Row<ExternalId<R>>,
}

impl<R: Role> Useful<R> {
    /// Returns whether `node`, of the layer that a step reaches, lies on a
    /// shortest route.
    fn holds(&self, node: Node<R>) -> bool {
        match node {
            Node::File(file) => self.files.contains(file),
            Node::External(package) => self.packages.contains(package),
        }
    }
}

/// Returns the layer, counted from 1, of the layer at `depth`, counted
/// from 0.
fn layer_of(depth: usize) -> u32 {
    u32::try_from(depth + 1).unwrap_or(u32::MAX)
}

/// Returns `index` as a place in a list.
fn at(index: u32) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}
