// SPDX-License-Identifier: MIT OR Apache-2.0
//! The chains of one pair, which share no import, listed a length of route at a time (5.1 of `docs/spec/compat.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{FileId, Node, Role, View};

/// The imports taken out of a pair's view, each by its two ends.
type Taken<R> = BTreeSet<(FileId<R>, Node<R>)>;

/// Of one length of route, the imports that lie on a route of that length
/// from a file of a pair's importing module to a node of its imported one:
/// for each file on one, the nodes after it on one, in their order.
type Level<R> = BTreeMap<FileId<R>, Vec<Node<R>>>;

/// Returns the nodes that `file` imports on `view`, but those of the
/// imports `taken`.
fn onward<'s, R: Role>(
    view: &'s View<'_, R>,
    file: FileId<R>,
    taken: &'s Taken<R>,
) -> impl Iterator<Item = Node<R>> + use<'s, R> {
    let files = view.edges_from(file).map(|edge| Node::File(edge.to));
    let packages = view
        .externals_from(file)
        .map(|out| Node::External(out.package));
    files
        .chain(packages)
        .filter(move |node| !taken.contains(&(file, *node)))
}

/// Returns, on `view` without the imports `taken`, the length of the
/// shortest route from a file of `from` to a node of `to` that takes no
/// step in `avoided`, and the imports that lie on a route of that length;
/// none where no route is left. One search from the whole of `from` lays
/// the nodes out by how far each is from it, keeping each import from one
/// layer to the next, until a layer holds a node of `to`; those of the
/// imports that lead on to such a node are then read back from it.
fn level<R: Role>(
    view: &View<'_, R>,
    (from, to): (&BTreeSet<FileId<R>>, &BTreeSet<Node<R>>),
    avoided: &BTreeSet<FileId<R>>,
    taken: &Taken<R>,
) -> Option<(usize, Level<R>)> {
    let mut layer_of: BTreeMap<Node<R>, usize> =
        from.iter().map(|file| (Node::File(*file), 0)).collect();
    let mut layers: Vec<Vec<FileId<R>>> = vec![from.iter().copied().collect()];
    let mut forward: BTreeMap<FileId<R>, Vec<Node<R>>> = BTreeMap::new();
    let length = loop {
        let depth = layers.len();
        let mut next = Vec::new();
        let mut ended = false;
        for file in layers.last().into_iter().flatten() {
            if depth > 1 && avoided.contains(file) {
                continue;
            }
            for node in onward(view, *file, taken) {
                let at = *layer_of.entry(node).or_insert_with(|| {
                    ended |= to.contains(&node);
                    if let Node::File(reached) = node {
                        next.push(reached);
                    }
                    depth
                });
                if at == depth {
                    forward.entry(*file).or_default().push(node);
                }
            }
        }
        if ended {
            break depth;
        }
        if next.is_empty() {
            return None;
        }
        layers.push(next);
    };
    let mut leading: BTreeSet<Node<R>> = to
        .iter()
        .filter(|node| layer_of.get(node) == Some(&length))
        .copied()
        .collect();
    let mut level = Level::new();
    for layer in layers.iter().rev() {
        for file in layer {
            let steps: BTreeSet<Node<R>> = forward
                .remove(file)
                .into_iter()
                .flatten()
                .filter(|node| leading.contains(node))
                .collect();
            if !steps.is_empty() {
                level.insert(*file, steps.into_iter().collect());
                leading.insert(Node::File(*file));
            }
        }
    }
    Some((length, level))
}

/// Lists the routes of `length` that `level` holds from the files of
/// `from`, each taking no import of `taken` and the next taking none of
/// those before it, in the order of their nodes, each route's imports
/// added to `taken`: walked depth first, each file's nodes after it in
/// their order, a node passed over once its import is taken or no route is
/// left through it, and each route walked again from its first file.
fn walk<R: Role>(
    (length, level): (usize, &Level<R>),
    from: &BTreeSet<FileId<R>>,
    taken: &mut Taken<R>,
    listed: &mut Vec<Vec<Node<R>>>,
) {
    let mut next: BTreeMap<FileId<R>, usize> = BTreeMap::new();
    let mut passed: BTreeSet<FileId<R>> = BTreeSet::new();
    for start in from.iter().filter(|file| level.contains_key(file)) {
        let mut route = vec![*start];
        while let Some(&file) = route.last() {
            let steps = level.get(&file).map_or(&[][..], Vec::as_slice);
            let at = next.entry(file).or_insert(0);
            let step = loop {
                match steps.get(*at) {
                    Some(node)
                        if taken.contains(&(file, *node))
                            || matches!(node, Node::File(after) if passed.contains(after)) =>
                    {
                        *at += 1;
                    }
                    step => break step.copied(),
                }
            };
            match step {
                Some(end) if route.len() == length => {
                    let mut chain: Vec<Node<R>> = route.iter().map(|on| Node::File(*on)).collect();
                    chain.push(end);
                    taken.extend(chain.windows(2).filter_map(|hop| match hop {
                        [Node::File(one), other] => Some((*one, *other)),
                        _ => None,
                    }));
                    listed.push(chain);
                    route.truncate(1);
                }
                Some(Node::File(after)) => route.push(after),
                // A package ends a route, so a step into one is its last.
                Some(Node::External(_)) | None => {
                    passed.insert(file);
                    route.pop();
                }
            }
        }
    }
}

/// Returns the chains of one pair that share no import, each by its nodes
/// (5.1 of `docs/spec/compat.md`): on `view`, the shortest route from a file
/// of `from` to a node of `to` that takes no step in `avoided`, and of the
/// shortest the first, by the order of their nodes; then the same on the
/// view without that route's imports; and so on until none is left. So the
/// first is the pair's shortest chain, and each takes an import out of the
/// importing side that no other takes.
///
/// The routes of one length are found together, from one search: a route
/// of the shortest length left on the view without the imports taken holds
/// each of its files at the place that the search gave it, since none could
/// be nearer `from` without a shorter route, so the routes of that length
/// are walks of the imports that [`level`] keeps, and [`walk`] lists them
/// in the order that one search for each would. Once none of that length
/// is left, the search is made again.
pub(crate) fn apart<R: Role>(
    view: &View<'_, R>,
    ends: (&BTreeSet<FileId<R>>, &BTreeSet<Node<R>>),
    avoided: &BTreeSet<FileId<R>>,
) -> Vec<Vec<Node<R>>> {
    let mut taken = Taken::new();
    let mut listed = Vec::new();
    while let Some((length, level)) = level(view, ends, avoided, &taken) {
        walk((length, &level), ends.0, &mut taken, &mut listed);
    }
    listed
}

/// Returns the first of the shortest routes on `view` from a file of
/// `from` to a node of `to` that takes no step in `avoided`, by the order
/// of their nodes (3.5 and 3.6 of `docs/spec/graph.md`): the first that
/// [`apart`] lists; none where no route is.
pub(crate) fn first<R: Role>(
    view: &View<'_, R>,
    ends: (&BTreeSet<FileId<R>>, &BTreeSet<Node<R>>),
    avoided: &BTreeSet<FileId<R>>,
) -> Option<Vec<Node<R>>> {
    let (length, level) = level(view, ends, avoided, &Taken::new())?;
    let mut listed = Vec::new();
    walk((length, &level), ends.0, &mut Taken::new(), &mut listed);
    listed.into_iter().next()
}

/// Returns whether any route on `view` goes from a file of `from` to a
/// node of `to` with no step in `avoided`.
pub(crate) fn exists<R: Role>(
    view: &View<'_, R>,
    ends: (&BTreeSet<FileId<R>>, &BTreeSet<Node<R>>),
    avoided: &BTreeSet<FileId<R>>,
) -> bool {
    level(view, ends, avoided, &Taken::new()).is_some()
}
