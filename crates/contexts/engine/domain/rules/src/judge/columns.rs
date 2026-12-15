// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of the forbids on reaching that follow one view and avoid one set, read from one closure of the view split at the set, a column for each node of their second sets, with no chain found; and the forbids that avoid a set and that may be broken, from one closure of their view without it (1.5 and 1.32 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use graph::{Cut, ExternalId, Followed, Graph, Node, Point, Role, Set, View};

use super::Reading;
use super::asked::{Asked, Held};
use super::plan::{Ask, Target};
use super::reaching;
use super::whole::UNIT_GRAPH_PAYS;
use crate::breach::{Forbidden, Identity};
use crate::rule::Rule;

/// The breaches of one forbid as one closure finds them, each by its
/// identity, with the place of its member and the node that it reaches;
/// and the forbid's members, in their order.
pub(super) type Reached<R> = (BTreeMap<Identity, (usize, Node<R>)>, Rc<[Held<R>]>);

/// What a group of forbids on reaching shares: its universe's number, its
/// point, its labels, and the number of the set that it avoids.
pub(super) type Shared = (usize, Point, Vec<String>, usize);

/// The view that forbids follow: its universe's number, its point and its
/// labels.
type Viewed = (usize, Point, Vec<String>);

/// Returns `groups`, the forbids on reaching of each view and set to avoid,
/// less those that one closure of their view without their set, shared by
/// every such forbid of the view, shows reaching no node of their second
/// set on `reading`, each of which is kept, since a set to
/// avoid adds no breach (1.32): so that each set to avoid of a forbid that
/// may be broken is split once, and no other. The unit graph is asked first
/// where that closure would take more than `pays` words, as
/// [`reaching::hit`] asks it.
pub(super) fn sifted<R: Role>(
    asked: &Asked<'_, R>,
    groups: BTreeMap<Shared, Vec<Ask<R>>>,
    (reading, pays): (Reading, usize),
) -> BTreeMap<Shared, Vec<Ask<R>>> {
    let mut of_views: BTreeMap<Viewed, Vec<(usize, Ask<R>)>> = BTreeMap::new();
    for ((universe, point, labels, avoided), asks) in groups {
        let of_view = of_views.entry((universe, point, labels)).or_default();
        of_view.extend(asks.into_iter().map(|ask| (avoided, ask)));
    }
    let mut kept: BTreeMap<Shared, Vec<Ask<R>>> = BTreeMap::new();
    for ((universe, point, labels), asks) in of_views {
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
            let Some(set) = avoided.get(&ask.rule).copied() else {
                continue;
            };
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
/// read from what its own edges reach. A member's row is read a word at a
/// time, joined over its files, and met with the words of its forbid's
/// second set, so that only the nodes that are breaches are named.
pub(super) fn counted<R: Role>(
    asked: &Asked<'_, R>,
    rules: &[Rule],
    (view, avoided): (&View<'_, R>, &Set<R>),
    (asks, nodes): (Vec<Ask<R>>, &[Node<R>]),
) -> Vec<(usize, Reached<R>)> {
    let graph = asked.graph();
    let split = split(view, avoided);
    let closure = split.closure_on(nodes);
    let words = nodes.len().div_ceil(WORD);
    let column = |node: Node<R>| nodes.binary_search(&node).ok();
    let mut masks: BTreeMap<usize, Vec<u64>> = BTreeMap::new();
    let mut row = vec![0_u64; words];
    let mut found = Vec::new();
    for ask in asks {
        let Some(rule) = rules.get(ask.rule) else {
            continue;
        };
        let mut breaches: BTreeMap<Identity, (usize, Node<R>)> = BTreeMap::new();
        for (member, held) in ask.members.iter().enumerate() {
            let own;
            let mask = match &ask.target {
                Target::Static(at) => {
                    let set = asked.get(*at);
                    masks
                        .entry(*at)
                        .or_insert_with(|| mask(graph, set, nodes))
                        .as_slice()
                }
                Target::PerMember(sets) => {
                    own = mask(graph, sets.get(member), nodes);
                    own.as_slice()
                }
                Target::Members => continue,
            };
            row.fill(0);
            for file in &held.files {
                join(&mut row, closure.row(*file));
                if avoided.holds_file(graph, *file) {
                    for edge in view.edges_from(*file) {
                        join(&mut row, closure.row(edge.to));
                    }
                    let out = view.externals_from(*file);
                    for at in out.filter_map(|edge| column(Node::External(edge.package))) {
                        if let Some(word) = row.get_mut(at / WORD) {
                            *word |= 1 << (at % WORD);
                        }
                    }
                }
            }
            for (at, (word, wanted)) in row.iter().zip(mask).enumerate() {
                let mut hits = word & wanted;
                while hits != 0 {
                    let place = at * WORD + hits.trailing_zeros() as usize;
                    hits &= hits - 1;
                    let Some(node) = nodes.get(place).copied() else {
                        continue;
                    };
                    let Some(forbidden) = forbidden(graph, node) else {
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
        }
        found.push((ask.rule, (breaches, Rc::clone(&ask.members))));
    }
    found
}

/// How many columns, or members, one word of bits holds.
pub(crate) const WORD: usize = u64::BITS as usize;

/// Joins `more` into `row`.
fn join(row: &mut [u64], more: &[u64]) {
    for (word, other) in row.iter_mut().zip(more) {
        *word |= other;
    }
}

/// Returns the words of the columns of `nodes` that `set` holds, a file or
/// an external package of it; none where there is no set.
fn mask<R: Role>(graph: &Graph<'_, R>, set: Option<&Set<R>>, nodes: &[Node<R>]) -> Vec<u64> {
    let mut words = vec![0_u64; nodes.len().div_ceil(WORD)];
    let Some(set) = set else {
        return words;
    };
    let packages: BTreeSet<ExternalId<R>> = set.externals().collect();
    for (at, node) in nodes.iter().enumerate() {
        let held = match node {
            Node::File(file) => set.holds_file(graph, *file),
            Node::External(package) => packages.contains(package),
        };
        if let (true, Some(word)) = (held, words.get_mut(at / WORD)) {
            *word |= 1 << (at % WORD);
        }
    }
    words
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

/// Returns `node`, a node of a second set, as a breach names what it
/// reaches: a file by its path, an external package by its dotted name.
fn forbidden<R: Role>(graph: &Graph<'_, R>, node: Node<R>) -> Option<Forbidden> {
    match node {
        Node::File(file) => Some(Forbidden::File(graph.path(file)?.to_owned())),
        Node::External(package) => {
            Some(Forbidden::Package(graph.external_name(package)?.to_owned()))
        }
    }
}

/// The way that a check judges a forbid on reaching (7.16 of
/// `docs/spec/rules.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// One closure of the view split at the set, with a column for each
    /// node of their second sets.
    Closure,
    /// Each forbid walked back from alone, as a rule set judged alone
    /// judges a forbid that avoids a set.
    Walks,
    /// Judged with the rest of the rule set, one closure with a column for
    /// each distinct second set: the way of forbids that avoid no set.
    Listed,
}

/// Returns the way that the forbids of `asks`, which share a set to
/// avoid, and whose second sets are `union`, are judged: one closure split
/// at the set where [`Costed`] says that it costs no more than walking back
/// from each, and holds no more than its bound; else each walked back from.
pub(super) fn way<R: Role>(asked: &Asked<'_, R>, asks: &[Ask<R>], union: &Set<R>) -> Way {
    let graph = asked.graph();
    let columns = union.file_count(graph) + union.externals().count();
    let read = asks.iter().flat_map(|ask| {
        let own = match &ask.target {
            Target::PerMember(_) => WORD,
            Target::Static(_) | Target::Members => 0,
        };
        ask.members
            .iter()
            .map(move |held| held.files.len() + 1 + own)
    });
    let sets: BTreeSet<usize> = asks
        .iter()
        .filter_map(|ask| match &ask.target {
            Target::Static(at) => Some(*at),
            Target::PerMember(_) | Target::Members => None,
        })
        .collect();
    let costed = Costed {
        files: graph.files().len(),
        each: columns.div_ceil(WORD),
        forbids: asks.len(),
        read: read.sum(),
        sets: sets.len(),
    };
    if costed.pays() {
        Way::Closure
    } else {
        Way::Walks
    }
}

/// What the two ways of judging forbids that share a set to avoid cost, in
/// words of 64 bits, the time that a way takes and the memory that it
/// holds counted together (7.16 of `docs/spec/rules.md`). One closure split
/// at the set, with a column for each node of their second sets, takes a
/// pass over the view's files for its components and one for each word of
/// its columns, holds those words, and then reads, for each member of each
/// forbid, those words for each of its files and once more to meet its
/// forbid's second set, and, where the member has a second set of its own,
/// the 64 columns of each word to read that set; and it holds the words of
/// each distinct second set that serves every member, made by testing each
/// column: `files * (1 + 2 * each) + read * each + sets * 65 * each`.
/// Walking back from the second set of each forbid takes a pass over the
/// view's files for each and holds one: `files * (forbids + 1)`. No closure
/// may hold, with those sets' words, more than `UNIT_GRAPH_PAYS` words, 128
/// MiB, the most memory that the choice may spend.
pub(super) struct Costed {
    /// How many files the view's graph holds.
    pub(super) files: usize,
    /// The words of a column for each node of the second sets.
    pub(super) each: usize,
    /// How many forbids share the set.
    pub(super) forbids: usize,
    /// For each member of each forbid, how many files it holds and one
    /// more, and 64 where it has a second set of its own, summed.
    pub(super) read: usize,
    /// How many distinct second sets serve every member of their forbid.
    pub(super) sets: usize,
}

impl Costed {
    /// Returns whether the closure costs no more than the walks and holds,
    /// with the words of its second sets, no more than `UNIT_GRAPH_PAYS`
    /// words: so never for one forbid, whose one walk costs two passes where
    /// the closure costs three at least.
    pub(super) fn pays(&self) -> bool {
        let closure = self
            .files
            .saturating_mul(1 + 2 * self.each)
            .saturating_add(self.read.saturating_mul(self.each))
            .saturating_add(self.sets.saturating_mul(65).saturating_mul(self.each));
        let walks = self.files.saturating_mul(self.forbids + 1);
        let held = self
            .files
            .saturating_add(self.sets)
            .saturating_mul(self.each);
        closure <= walks && held <= UNIT_GRAPH_PAYS
    }
}
