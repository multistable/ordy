// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of the forbids on reaching that follow one view and avoid one set, read from one closure of the view split at the set, a column for each node of their second sets, with no chain found; and the forbids that avoid a set and that may be broken, from one closure of their view without it (1.5 and 1.32 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use graph::{Cut, Followed, Graph, Node, Point, Role, Set, View};

use super::Reading;
use super::asked::{Asked, Held};
use super::plan::{Ask, Target};
use super::reaching;
use crate::breach::{Forbidden, Identity};
use crate::rule::Rule;

/// The breaches of one forbid as one closure finds them, each by its
/// identity, with the place of its member and the node that it reaches;
/// and the forbid's members, in their order.
pub(super) type Reached<R> = (BTreeMap<Identity, (usize, Node<R>)>, Rc<[Held<R>]>);

/// What a group of forbids on reaching shares: its universe's number, its
/// point, its labels, and the number of the set that it avoids.
pub(super) type Shared = (usize, Point, Vec<String>, Option<usize>);

/// The view that forbids follow: its universe's number, its point and its
/// labels.
type Viewed = (usize, Point, Vec<String>);

/// Returns `groups`, the forbids on reaching of each view and set to avoid,
/// less those that avoid a set and that one closure of their view without
/// it, shared by every such forbid of the view, shows reaching no node of
/// their second set on `reading`, each of which is kept, since a set to
/// avoid adds no breach (1.32): so that each set to avoid of a forbid that
/// may be broken is split once, and no other. The unit graph is asked first
/// where that closure would take more than `pays` words, as
/// [`reaching::hit`] asks it.
pub(super) fn sifted<R: Role>(
    asked: &Asked<'_, R>,
    groups: BTreeMap<Shared, Vec<Ask<R>>>,
    (reading, pays): (Reading, usize),
) -> BTreeMap<Shared, Vec<Ask<R>>> {
    let mut kept: BTreeMap<Shared, Vec<Ask<R>>> = BTreeMap::new();
    let mut avoiding: BTreeMap<Viewed, Vec<(usize, Ask<R>)>> = BTreeMap::new();
    for ((universe, point, labels, avoided), asks) in groups {
        match avoided {
            Some(set) => {
                let of_view = avoiding.entry((universe, point, labels)).or_default();
                of_view.extend(asks.into_iter().map(|ask| (set, ask)));
            }
            None => {
                kept.insert((universe, point, labels, None), asks);
            }
        }
    }
    for ((universe, point, labels), asks) in avoiding {
        let named: Vec<&str> = labels.iter().map(String::as_str).collect();
        let view = asked.view(
            universe,
            reading.positive(),
            &Followed::naming(point, &named),
        );
        let avoided: BTreeMap<usize, usize> =
            asks.iter().map(|(set, ask)| (ask.rule, *set)).collect();
        let asks = asks.into_iter().map(|(_, ask)| ask).collect();
        for ask in reaching::hit(asked, &view, asks, pays) {
            let set = avoided.get(&ask.rule).copied();
            let shared = (universe, point, labels.clone(), set);
            kept.entry(shared).or_default().push(ask);
        }
    }
    kept
}

/// Returns the files and the external packages of the second sets that
/// `asks` ask, each once, as one set: read before any column is made, so
/// that their count can bound the closure.
pub(super) fn union<R: Role>(asked: &Asked<'_, R>, asks: &[Ask<R>]) -> Set<R> {
    let graph = asked.graph();
    let mut statics: BTreeSet<usize> = BTreeSet::new();
    let mut union = Set::of_files([], []);
    for ask in asks {
        match &ask.target {
            Target::Static(at) => {
                if statics.insert(*at)
                    && let Some(set) = asked.get(*at)
                {
                    union = union.union(set.clone(), graph);
                }
            }
            Target::PerMember(sets) => {
                for set in sets {
                    union = union.union(set.clone(), graph);
                }
            }
            Target::Members => {}
        }
    }
    union
}

/// Returns how many distinct second sets `asks` ask: each set asked for
/// every member once, and each member's own, as a closure with a column
/// for each second set takes them.
pub(super) fn distinct<R: Role>(asks: &[Ask<R>]) -> usize {
    let mut statics: BTreeSet<usize> = BTreeSet::new();
    let mut each = 0;
    for ask in asks {
        match &ask.target {
            Target::Static(at) => {
                statics.insert(*at);
            }
            Target::PerMember(sets) => each += sets.len(),
            Target::Members => {}
        }
    }
    statics.len() + each
}

/// Returns the nodes of `union`, the second sets of a group, in their
/// order: a file before an external package, each by its id.
pub(super) fn nodes<R: Role>(graph: &Graph<'_, R>, union: &Set<R>) -> Vec<Node<R>> {
    let files = union.files(graph).map(Node::File);
    files.chain(union.externals().map(Node::External)).collect()
}

/// Returns the breaches of each forbid of `asks`, which follow `view` and
/// avoid `avoided`, by its place in `rules`, with its members: each member and
/// node of its second set that a file of the member reaches by a route
/// that takes no step in the set, read from one closure of the view split
/// at the set, a column for each of `nodes`. Each file of the set stands
/// as two there (1.32): the file of the split view, which ends routes and
/// follows no edge out; and, where it is a member's, one that starts them,
/// read from what its own edges reach.
pub(super) fn counted<R: Role>(
    asked: &Asked<'_, R>,
    rules: &[Rule],
    (view, avoided): (&View<'_, R>, &Set<R>),
    (asks, nodes): (Vec<Ask<R>>, &[Node<R>]),
) -> Vec<(usize, Reached<R>)> {
    let graph = asked.graph();
    let split = split(view, avoided);
    let closure = split.closure_on(nodes);
    let column = |node: Node<R>| nodes.binary_search(&node).ok();
    let mut found = Vec::new();
    for ask in asks {
        let Some(rule) = rules.get(ask.rule) else {
            continue;
        };
        let mut breaches: BTreeMap<Identity, (usize, Node<R>)> = BTreeMap::new();
        for (member, held) in ask.members.iter().enumerate() {
            let to = match &ask.target {
                Target::Static(at) => asked.get(*at),
                Target::PerMember(sets) => sets.get(member),
                Target::Members => None,
            };
            let Some(to) = to else {
                continue;
            };
            let mut reached: BTreeSet<usize> = BTreeSet::new();
            for file in &held.files {
                reached.extend(closure.reached(*file));
                if avoided.holds_file(graph, *file) {
                    for edge in view.edges_from(*file) {
                        reached.extend(closure.reached(edge.to));
                    }
                    let out = view.externals_from(*file);
                    reached.extend(out.filter_map(|edge| column(Node::External(edge.package))));
                }
            }
            for node in reached.into_iter().filter_map(|at| nodes.get(at).copied()) {
                let Some(forbidden) = forbidden(graph, to, node) else {
                    continue;
                };
                let identity = Identity::Forbid {
                    rule: rule.id.clone(),
                    member: held.member.clone(),
                    reached: forbidden,
                };
                breaches.insert(identity, (member, node));
            }
        }
        found.push((ask.rule, (breaches, Rc::clone(&ask.members))));
    }
    found
}

/// Returns `view` split at `avoided`, as [`counted`] reads it: with no
/// edge out of a file of the set, into a file or an external package.
fn split<'a, R: Role>(view: &View<'a, R>, avoided: &Set<R>) -> View<'a, R> {
    let graph = view.graph();
    let mut out = Vec::new();
    for file in avoided.files(&graph) {
        out.extend(
            view.edges_from(file)
                .map(|edge| (file, Node::File(edge.to))),
        );
        let packages = view.externals_from(file);
        out.extend(packages.map(|edge| (file, Node::External(edge.package))));
    }
    if out.is_empty() {
        return view.clone();
    }
    view.clone().without(&Cut::of(out))
}

/// Returns what of the second set `to` the node `node` is, where it is one
/// of its files or its external packages.
fn forbidden<R: Role>(graph: &Graph<'_, R>, to: &Set<R>, node: Node<R>) -> Option<Forbidden> {
    match node {
        Node::File(file) if to.holds_file(graph, file) => {
            Some(Forbidden::File(graph.path(file)?.to_owned()))
        }
        Node::External(package) if to.externals().any(|held| held == package) => {
            Some(Forbidden::Package(graph.external_name(package)?.to_owned()))
        }
        Node::File(_) | Node::External(_) => None,
    }
}
