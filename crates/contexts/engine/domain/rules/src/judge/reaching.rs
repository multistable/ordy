// SPDX-License-Identifier: MIT OR Apache-2.0
//! A group of forbids and acyclic rules that follow one view, judged on one closure of it, an acyclic rule at the grain of files from the view's components instead: a column for each distinct second set, for each member's own second set, and for each member of an acyclic rule at the grain of units; a member is hit where its files' components have the column, and each breach of a hit member is proved by its chain, from one search for each member's files, whatever rules ask them (1.5, 1.6, 3.1 and 3.2 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Closure, ExternalId, FileId, Node, Role, Set, View, Witness};

use super::asked::{Asked, Held, Subjected};
use super::plan::{Ask, Target};
use super::{cycles, units};
use crate::breach::{Forbidden, Identity, Proof};
use crate::rule::Rule;
use crate::verdict::Found;

/// Where an ask's columns stand among the closure's.
enum Placed {
    /// One column for every member.
    Static(usize),
    /// One column for each member, from this one on, in their order.
    Each(usize),
}

/// Returns what the view `view` finds of each rule of `asks`, by the
/// rule's place in `rules`: an acyclic rule at the grain of files from the
/// view's components, and the others on its closure; first, where that
/// closure on files would take more than `pays` words, the rules that the
/// unit graph shows kept are found to have no breach and are taken out of
/// the closure.
pub(super) fn found<R: Role>(
    asked: &Asked<'_, R>,
    rules: &[Rule],
    view: &View<'_, R>,
    asks: Vec<Ask<R>>,
    pays: usize,
) -> Vec<(usize, Found<R>)> {
    let (by_components, asks): (Vec<Ask<R>>, Vec<Ask<R>>) =
        asks.into_iter().partition(|ask| cycles::judged(rules, ask));
    let by_files = cycles::found(rules, view, &by_components);
    let (mut found, asks) = sifted(asked, view, asks, pays);
    found.extend(by_files);
    if asks.is_empty() {
        return found;
    }
    let (columns, placed) = placed(asked, &asks);
    let closure = view.closure(&columns);
    let judged = Judged {
        view,
        closure: &closure,
        columns: &columns,
    };
    let hits: Vec<(&Held<R>, usize)> = asks
        .iter()
        .zip(&placed)
        .filter(|(ask, _)| !matches!(ask.target, Target::Members))
        .flat_map(|(ask, placed)| {
            let members = ask.members.iter().enumerate();
            members.map(move |(member, held)| (held, placed.column(member)))
        })
        .filter(|(held, column)| judged.hit(held, *column))
        .collect();
    let chains = judged.searched(&hits);
    for (ask, placed) in asks.iter().zip(placed) {
        let id = rules.get(ask.rule).map_or("", |rule| rule.id.as_str());
        let one = match (&ask.target, &placed) {
            (Target::Members, Placed::Each(first)) => judged.acyclic(id, &ask.members, *first),
            (Target::Static(_), Placed::Static(_)) | (Target::PerMember(_), Placed::Each(_)) => {
                judged.forbid(id, &ask.members, &placed, &chains)
            }
            (Target::Static(_) | Target::PerMember(_) | Target::Members, _) => Found::new(),
        };
        found.push((ask.rule, one));
    }
    found
}

/// Returns those of `asks`, forbids that follow `view` but for a set that
/// they avoid or a cut, that may be broken: of which a member reaches its
/// second set on `view`, read from one closure of it with no chain
/// searched. Each other is kept, since a set to avoid and a cut add no
/// breach (1.32 and 1.36 of `docs/spec/rules.md`). The unit graph is asked
/// first where that closure would take more than `pays` words, as
/// [`found`] asks it.
pub(super) fn hit<R: Role>(
    asked: &Asked<'_, R>,
    view: &View<'_, R>,
    asks: Vec<Ask<R>>,
    pays: usize,
) -> Vec<Ask<R>> {
    let (_, asks) = sifted(asked, view, asks, pays);
    if asks.is_empty() {
        return asks;
    }
    let (columns, placed) = placed(asked, &asks);
    let closure = view.closure(&columns);
    let judged = Judged {
        view,
        closure: &closure,
        columns: &columns,
    };
    let mut reached: BTreeMap<Subjected, Vec<bool>> = BTreeMap::new();
    asks.into_iter()
        .zip(placed)
        .filter(|(ask, placed)| match placed {
            Placed::Static(column) => reached
                .entry(ask.subject)
                .or_insert_with(|| judged.reached_by(&ask.members))
                .get(*column)
                .copied()
                .unwrap_or(false),
            Placed::Each(_) => {
                let mut members = ask.members.iter().enumerate();
                members.any(|(member, held)| judged.hit(held, placed.column(member)))
            }
        })
        .map(|(ask, _)| ask)
        .collect()
}

/// Returns `asks`, which follow `view`, less those that the unit graph
/// shows kept, each of which is found to have no breach: where their
/// closure on files would take more than `pays` words, and all of them
/// where it would not.
fn sifted<R: Role>(
    asked: &Asked<'_, R>,
    view: &View<'_, R>,
    asks: Vec<Ask<R>>,
    pays: usize,
) -> units::Sifted<R> {
    let files = view.graph().files().len();
    let words = columns_asked(&asks).div_ceil(64).saturating_mul(files);
    if words > pays {
        units::sifted(asked, view, asks)
    } else {
        (Vec::new(), asks)
    }
}

/// Returns the closure's columns that `asks` ask, a second set asked by
/// several once, and where each ask's columns stand among them.
fn placed<R: Role>(asked: &Asked<'_, R>, asks: &[Ask<R>]) -> (Vec<Set<R>>, Vec<Placed>) {
    let mut columns: Vec<Set<R>> = Vec::new();
    let mut statics: BTreeMap<usize, usize> = BTreeMap::new();
    let placed = asks
        .iter()
        .map(|ask| match &ask.target {
            Target::Static(set) => Placed::Static(*statics.entry(*set).or_insert_with(|| {
                columns.push(
                    asked
                        .get(*set)
                        .cloned()
                        .unwrap_or_else(|| Set::of_files([], [])),
                );
                columns.len() - 1
            })),
            Target::PerMember(sets) => {
                let first = columns.len();
                columns.extend(sets.iter().cloned());
                Placed::Each(first)
            }
            Target::Members => {
                let first = columns.len();
                let own = ask
                    .members
                    .iter()
                    .map(|held| Set::of_files(held.files.iter().copied(), []));
                columns.extend(own);
                Placed::Each(first)
            }
        })
        .collect();
    (columns, placed)
}

impl Placed {
    /// Returns the column of the second set of the member at `member`.
    const fn column(&self, member: usize) -> usize {
        match self {
            Self::Static(column) => *column,
            Self::Each(first) => *first + member,
        }
    }
}

/// The chains from each member's files that the closure says reach a
/// column, to each file and each external package of those columns that
/// they reach.
type Searched<'a, R> = BTreeMap<&'a [FileId<R>], Vec<Witness<R>>>;

/// Returns how many columns `asks` ask of a closure, a second set asked
/// by several once.
fn columns_asked<R: Role>(asks: &[Ask<R>]) -> usize {
    let mut statics: BTreeSet<usize> = BTreeSet::new();
    asks.iter()
        .map(|ask| match &ask.target {
            Target::Static(set) => usize::from(statics.insert(*set)),
            Target::PerMember(sets) => sets.len(),
            Target::Members => ask.members.len(),
        })
        .sum()
}

/// A view, its closure on some columns, and the columns.
struct Judged<'j, 'bytes, R: Role> {
    /// The view.
    view: &'j View<'bytes, R>,
    /// Its closure.
    closure: &'j Closure<R>,
    /// The columns, each a set of files and external packages.
    columns: &'j [Set<R>],
}

impl<R: Role> Judged<'_, '_, R> {
    /// Returns whether a file of `held` reaches the column `column`.
    fn hit(&self, held: &Held<R>, column: usize) -> bool {
        held.files
            .iter()
            .any(|file| self.closure.reaches(*file, column))
    }

    /// Returns, for each column, whether a file of `members` reaches a node
    /// of it: read once for the members of a subject, whatever rules ask
    /// them.
    fn reached_by(&self, members: &[Held<R>]) -> Vec<bool> {
        let mut reached = vec![false; self.columns.len()];
        for file in members.iter().flat_map(|held| &held.files) {
            for column in self.closure.reached(*file) {
                if let Some(slot) = reached.get_mut(column) {
                    *slot = true;
                }
            }
        }
        reached
    }

    /// Returns the chains of each member of `hits`, by its files: one
    /// search from the files, whatever rules ask them, to every file and
    /// every external package of the columns that they reach (3.2, 1.31).
    fn searched<'a>(&self, hits: &[(&'a Held<R>, usize)]) -> Searched<'a, R> {
        let mut wanted: BTreeMap<&'a [FileId<R>], BTreeSet<usize>> = BTreeMap::new();
        for (held, column) in hits {
            wanted
                .entry(held.files.as_slice())
                .or_default()
                .insert(*column);
        }
        let graph = self.view.graph();
        let none = Set::of_files([], []);
        wanted
            .into_iter()
            .map(|(files, columns)| {
                let sets = || {
                    columns
                        .iter()
                        .filter_map(|column| self.columns.get(*column))
                };
                let to: BTreeSet<FileId<R>> = sets().flat_map(|set| set.files(&graph)).collect();
                let packages: BTreeSet<ExternalId<R>> = sets().flat_map(Set::externals).collect();
                let from = Set::of_files(files.iter().copied(), []);
                (
                    files,
                    self.view.chains(&from, &Set::of_files(to, packages), &none),
                )
            })
            .collect()
    }

    /// Returns the breaches of the forbid `id` on loads, whose members are
    /// `members`, each with its second set's column as `placed` says: each
    /// member whose files reach its column is hit, and each file and each
    /// external package of the column that one of its `chains` ends at is a
    /// breach, proved by that chain.
    fn forbid(
        &self,
        id: &str,
        members: &[Held<R>],
        placed: &Placed,
        chains: &Searched<'_, R>,
    ) -> Found<R> {
        let graph = self.view.graph();
        let mut found = Found::new();
        for (at, held) in members.iter().enumerate() {
            let column = placed.column(at);
            if !self.hit(held, column) {
                continue;
            }
            let (Some(to), Some(chains)) =
                (self.columns.get(column), chains.get(held.files.as_slice()))
            else {
                continue;
            };
            for chain in chains {
                let reached = match chain.end() {
                    Node::File(file) if to.holds_file(&graph, file) => {
                        Forbidden::File(graph.path(file).unwrap_or_default().to_owned())
                    }
                    Node::External(package) if to.externals().any(|held| held == package) => {
                        Forbidden::Package(
                            graph.external_name(package).unwrap_or_default().to_owned(),
                        )
                    }
                    Node::File(_) | Node::External(_) => continue,
                };
                let identity = Identity::Forbid {
                    rule: id.to_owned(),
                    member: held.member.clone(),
                    reached,
                };
                found.insert(identity, Proof::Chain(chain.clone()));
            }
        }
        found
    }

    /// Returns the breaches of the acyclic rule `id`, whose members are
    /// `members`, the closure's columns from `first` standing for them: each
    /// pair that reach each other, proved by the chain there and the chain
    /// back, the shortest of each and of those the first (3.6 of
    /// `docs/spec/graph.md`). One search from each member that has a pair
    /// finds its chains to every member that it pairs with, whatever their
    /// count, so that the work grows with the members in a cycle and not
    /// with their pairs.
    fn acyclic(&self, id: &str, members: &[Held<R>], first: usize) -> Found<R> {
        let reached: Vec<BTreeSet<usize>> = members
            .iter()
            .map(|held| {
                held.files
                    .iter()
                    .flat_map(|file| self.closure.reached(*file))
                    .filter_map(|column| column.checked_sub(first))
                    .filter(|member| *member < members.len())
                    .collect()
            })
            .collect();
        let partners: Vec<Vec<usize>> = reached
            .iter()
            .enumerate()
            .map(|(at, there)| {
                let back = |other: &&usize| {
                    **other != at && reached.get(**other).is_some_and(|set| set.contains(&at))
                };
                there.iter().filter(back).copied().collect()
            })
            .collect();
        let mut owner: BTreeMap<FileId<R>, usize> = BTreeMap::new();
        for (at, held) in members.iter().enumerate() {
            owner.extend(held.files.iter().map(|file| (*file, at)));
        }
        let chains: Vec<BTreeMap<usize, Witness<R>>> = members
            .iter()
            .zip(&partners)
            .map(|(held, partners)| self.chains_to(held, partners, members, &owner))
            .collect();
        let mut found = Found::new();
        for (at, held) in members.iter().enumerate() {
            let later = partners
                .get(at)
                .into_iter()
                .flatten()
                .filter(|other| **other > at);
            for other in later {
                let there = chains.get(at).and_then(|chains| chains.get(other));
                let back = chains.get(*other).and_then(|chains| chains.get(&at));
                let (Some(there), Some(back), Some(back_held)) = (there, back, members.get(*other))
                else {
                    continue;
                };
                let identity = Identity::Acyclic {
                    rule: id.to_owned(),
                    first: held.member.clone(),
                    second: back_held.member.clone(),
                };
                let proof = Proof::Cycle {
                    there: there.clone(),
                    back: back.clone(),
                };
                found.insert(identity, proof);
            }
        }
        found
    }

    /// Returns the chain from the files of `from` to those of each member
    /// of `members` placed at `partners`, by one search on the view: of
    /// the chains to a member's files, the shortest, and of the shortest
    /// the first; `owner` gives each member's file its place.
    fn chains_to(
        &self,
        from: &Held<R>,
        partners: &[usize],
        members: &[Held<R>],
        owner: &BTreeMap<FileId<R>, usize>,
    ) -> BTreeMap<usize, Witness<R>> {
        let mut chains: BTreeMap<usize, Witness<R>> = BTreeMap::new();
        if partners.is_empty() {
            return chains;
        }
        let targets = partners
            .iter()
            .filter_map(|partner| members.get(*partner))
            .flat_map(|held| held.files.iter().copied());
        let route = |chain: &Witness<R>| -> Vec<Node<R>> {
            std::iter::once(chain.start)
                .chain(chain.hops.iter().filter_map(graph::Hop::to))
                .collect()
        };
        let found = self.view.chains(
            &own(from),
            &Set::of_files(targets, []),
            &Set::of_files([], []),
        );
        for chain in found {
            let Node::File(end) = chain.end() else {
                continue;
            };
            let Some(partner) = owner.get(&end).copied() else {
                continue;
            };
            let shorter = chains.get(&partner).is_none_or(|held| {
                (chain.hops.len(), route(&chain)) < (held.hops.len(), route(held))
            });
            if shorter {
                chains.insert(partner, chain);
            }
        }
        chains
    }
}

/// Returns the set of the files of `held`.
fn own<R: Role>(held: &Held<R>) -> Set<R> {
    Set::of_files(held.files.iter().copied(), [])
}
