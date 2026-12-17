// SPDX-License-Identifier: MIT OR Apache-2.0
//! The acyclic rules, judged by the components of their view, each member taken whole (1.6, 2.1 and 3.1 of `docs/spec/rules.md`; 3.6 and 3.10 of `docs/spec/graph.md`).
//!
//! At the grain of files, two files reach each other exactly where they
//! share a component, so each pair of members in one component is a breach,
//! proved by the chain there and the chain back, each found on the
//! component's files alone by one search from each member. At the grain of
//! units, a route that comes to a file of a member may go on from any of
//! its files that the set to avoid does not hold: [`Acyclic`] joins each
//! member's files so, and reads its pairs from the components of the view
//! joined and split at the set to avoid, or, where a member holds a file of
//! the set, from one closure of it; a pair is proved by the route that
//! passes the fewest members, of those the first by their names.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Components, Cut, FileId, Node, Role, Set, View, Witness};

use super::asked::Held;
use super::chained::{chains_to, own};
use super::plan::{Ask, Target};
use crate::breach::{Identity, Proof, Route};
use crate::rows::Rows;
use crate::rule::{Form, Grain, Rule};
use crate::verdict::Found;

/// A member of an acyclic rule at the grain of files, with its one file.
type Member<'h, R> = (&'h Held<R>, FileId<R>);

/// Returns whether `ask` is judged by the components of its view: an
/// acyclic rule's at the grain of files, each of whose members holds its
/// one file.
pub(super) fn judged<R: Role>(rules: &[Rule], ask: &Ask<R>) -> bool {
    let files = rules.get(ask.rule).is_some_and(
        |rule| matches!(&rule.form, Form::Acyclic { subject, .. } if subject.grain == Grain::Files),
    );
    files && matches!(ask.target, Target::Members)
}

/// Returns what `view` finds of each acyclic rule of `asks`, by the rule's
/// place in `rules`, from the view's components, which are found once
/// for them all and not at all where `asks` is empty.
pub(super) fn found<R: Role>(
    rules: &[Rule],
    view: &View<'_, R>,
    asks: &[Ask<R>],
) -> Vec<(usize, Found<R>)> {
    if asks.is_empty() {
        return Vec::new();
    }
    let components = view.components();
    asks.iter()
        .map(|ask| {
            let id = rules.get(ask.rule).map_or("", |rule| rule.id.as_str());
            (ask.rule, of(id, &ask.members, view, &components))
        })
        .collect()
}

/// Returns the breaches of the acyclic rule `id`, whose members are
/// `members` in the order of their names, each holding its one file, on
/// `view`, whose components are `components`: each pair of members whose
/// files share a component, the one first in `members` first.
fn of<R: Role>(
    id: &str,
    members: &[Held<R>],
    view: &View<'_, R>,
    components: &Components<R>,
) -> Found<R> {
    let mut groups: BTreeMap<FileId<R>, Vec<Member<'_, R>>> = BTreeMap::new();
    for held in members {
        let Some(file) = held.files.first().copied() else {
            continue;
        };
        let component = components.of(file).filter(|files| files.len() > 1);
        if let Some(first) = component.and_then(<[_]>::first) {
            groups.entry(*first).or_default().push((held, file));
        }
    }
    let mut found = Found::new();
    for (first, group) in groups {
        let Some(component) = components.of(first).filter(|_| group.len() > 1) else {
            continue;
        };
        let within = view
            .clone()
            .within(&Set::of_files(component.iter().copied(), []));
        paired(id, &group, &within, &mut found);
    }
    found
}

/// Returns the proof of the breach that the files `first` and `second` are,
/// of one component of `view` whose files are `component`: the chain there
/// and the chain back, as [`found`] proves it, with one search for each.
pub(crate) fn cycle<R: Role>(
    view: &View<'_, R>,
    component: &[FileId<R>],
    (first, second): (FileId<R>, FileId<R>),
) -> Option<Proof<R>> {
    let within = view
        .clone()
        .within(&Set::of_files(component.iter().copied(), []));
    let none = Set::of_files([], []);
    let chain = |from, to| {
        let (from, to) = (Set::of_files([from], []), Set::of_files([to], []));
        within.chains(&from, &to, &none).into_iter().next()
    };
    Some(Proof::Cycle {
        there: Route::direct(chain(first, second)?),
        back: Route::direct(chain(second, first)?),
    })
}

/// Puts into `found` each pair of `group`, members of the acyclic rule `id`
/// with their files, which share one component, the one first in `group`
/// first, proved by the chain from its file to the other's and the chain
/// back on `within`, the view of that component's files alone: every route
/// between two files of one component passes its files alone, so the
/// chains are those of the whole view. One search from each member's file
/// finds its chain to every other member's.
fn paired<R: Role>(id: &str, group: &[Member<'_, R>], within: &View<'_, R>, found: &mut Found<R>) {
    let none = Set::of_files([], []);
    let mut ahead: Vec<BTreeMap<FileId<R>, Witness<R>>> = Vec::with_capacity(group.len());
    for (held, file) in group {
        let others = group
            .iter()
            .map(|(_, other)| *other)
            .filter(|other| other != file);
        let mut chains: BTreeMap<FileId<R>, Witness<R>> = within
            .chains(
                &Set::of_files([*file], []),
                &Set::of_files(others, []),
                &none,
            )
            .into_iter()
            .filter_map(|chain| match chain.end() {
                Node::File(end) => Some((end, chain)),
                Node::External(_) => None,
            })
            .collect();
        for ((first, before), there) in group.iter().zip(ahead.iter_mut()) {
            if let (Some(there), Some(back)) = (there.remove(file), chains.remove(before)) {
                let identity = Identity::Acyclic {
                    rule: id.to_owned(),
                    first: first.member.clone(),
                    second: held.member.clone(),
                };
                let (there, back) = (Route::direct(there), Route::direct(back));
                found.insert(identity, Proof::Cycle { there, back });
            }
        }
        ahead.push(chains);
    }
}

/// Returns the breaches of the acyclic rule `id`, whose members are
/// `members` in the order of their names, on `view`, avoiding `avoided`,
/// each member taken whole: each pair of members that reach each other,
/// the one first in `members` first, proved by its route there and its
/// route back, as [`Acyclic`] reads them.
pub(crate) fn joined<R: Role>(
    id: &str,
    members: &[Held<R>],
    view: &View<'_, R>,
    avoided: &Set<R>,
) -> Found<R> {
    let acyclic = Acyclic::new(view, members.iter().map(Some).collect(), avoided);
    let partners = acyclic.partners();
    let mut found = Found::new();
    for (at, held) in members.iter().enumerate() {
        let later: BTreeSet<usize> = partners.ones(at).filter(|other| *other > at).collect();
        if later.is_empty() {
            continue;
        }
        let mut there = acyclic.routes(at, &later);
        for other in later {
            let back = acyclic.routes(other, &BTreeSet::from([at])).remove(&at);
            let (Some(there), Some(back), Some(second)) =
                (there.remove(&other), back, members.get(other))
            else {
                continue;
            };
            let identity = Identity::Acyclic {
                rule: id.to_owned(),
                first: held.member.clone(),
                second: second.member.clone(),
            };
            found.insert(identity, Proof::Cycle { there, back });
        }
    }
    found
}

/// An acyclic rule's members on one view, by their places, each taken
/// whole: a route that comes to a file of a member may go on from any of
/// its files that the set to avoid does not hold, and may start at any
/// file of its first member and end at any file of its last (1.6, 1.32).
pub(crate) struct Acyclic<'h, 'a, R: Role> {
    /// The view.
    view: &'h View<'a, R>,
    /// The members, by their places; none at a place that has no member.
    members: Vec<Option<&'h Held<R>>>,
    /// The set to avoid.
    avoided: &'h Set<R>,
}

impl<'h, 'a, R: Role> Acyclic<'h, 'a, R> {
    /// Returns the members `members`, by their places, on `view`, avoiding
    /// `avoided`.
    pub(crate) const fn new(
        view: &'h View<'a, R>,
        members: Vec<Option<&'h Held<R>>>,
        avoided: &'h Set<R>,
    ) -> Self {
        Self {
            view,
            members,
            avoided,
        }
    }

    /// Returns the member at `at`.
    fn held(&self, at: usize) -> Option<&'h Held<R>> {
        self.members.get(at).copied().flatten()
    }

    /// Returns whether the set to avoid holds `file`.
    fn avoids(&self, file: FileId<R>) -> bool {
        self.avoided.holds_file(&self.view.graph(), file)
    }

    /// Returns the files of the member at `at` by which a route may come to
    /// it and go on from it: those that the set to avoid does not hold.
    fn passable(&self, at: usize) -> Vec<FileId<R>> {
        let files = self.held(at).map_or(&[][..], |held| held.files.as_slice());
        files
            .iter()
            .copied()
            .filter(|file| !self.avoids(*file))
            .collect()
    }

    /// Returns, for each place, the places of the members that its member
    /// reaches and that reach it. Where no member holds a file of the set
    /// to avoid, two members do so exactly where they share a component of
    /// the view joined and split at the set; else they are read from one
    /// closure of that view with a column for each member, a member's row
    /// read once for each component of its files and, for each of its files
    /// in the set, at which a route may start, for the files that the
    /// file's own edges reach.
    pub(crate) fn partners(&self) -> Rows {
        let names = self.members.len();
        let joins: Vec<Vec<FileId<R>>> = (0..names).map(|at| self.passable(at)).collect();
        let split = self.split();
        let starts = |held: &&Held<R>| held.files.iter().any(|file| self.avoids(*file));
        if !self.members.iter().flatten().any(starts) {
            let condensed = split.joining(joins.iter().cloned()).condensed();
            let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for (at, files) in joins.iter().enumerate() {
                if let Some(number) = files.first().and_then(|file| condensed.of(*file)) {
                    by.entry(number).or_default().push(at);
                }
            }
            let mut partners = Rows::new(names);
            for group in by.values().filter(|group| group.len() > 1) {
                for (one, other) in group
                    .iter()
                    .flat_map(|one| group.iter().map(move |other| (*one, *other)))
                {
                    if one != other {
                        partners.set(one, other);
                    }
                }
            }
            return partners;
        }
        let columns: Vec<Set<R>> = (0..names)
            .map(|at| self.held(at).map_or_else(|| Set::of_files([], []), own))
            .collect();
        let closure = split.joining(joins).closure(&columns);
        let mut reaches = Rows::new(names);
        for at in 0..names {
            let Some(held) = self.held(at) else {
                continue;
            };
            let mut seen: BTreeSet<usize> = BTreeSet::new();
            let mut read = |file: FileId<R>| {
                let number = closure.condensed().of(file);
                if number.is_some_and(|number| seen.insert(number)) {
                    for column in closure.reached(file) {
                        reaches.set(at, column);
                    }
                }
            };
            for file in &held.files {
                read(*file);
                if self.avoids(*file) {
                    self.view.edges_from(*file).for_each(|edge| read(edge.to));
                }
            }
        }
        reaches.mutual()
    }

    /// Returns the view split at the set to avoid: no edge out of a file of
    /// the set, so that a route takes no step in it and may end there; the
    /// view itself where the set holds no file.
    fn split(&self) -> View<'a, R> {
        let graph = self.view.graph();
        let out: Vec<(FileId<R>, Node<R>)> = self
            .avoided
            .files(&graph)
            .flat_map(|file| self.view.edges_from(file))
            .map(|edge| (edge.from, Node::File(edge.to)))
            .collect();
        self.view.clone().without(&Cut::of(out))
    }

    /// Returns the route from the member at `from` to the member at each
    /// of `to` that it reaches: the chain to it, as [`chains_to`] finds it,
    /// taking no step in the set to avoid; else the route that passes the
    /// fewest members, as [`Acyclic::passing`] finds it.
    pub(crate) fn routes(&self, from: usize, to: &BTreeSet<usize>) -> BTreeMap<usize, Route<R>> {
        let Some(held) = self.held(from) else {
            return BTreeMap::new();
        };
        let targets = to.iter().filter_map(|at| Some((*at, self.held(*at)?)));
        let mut routes: BTreeMap<usize, Route<R>> =
            chains_to(self.view, held, targets, self.avoided)
                .into_iter()
                .map(|(at, chain)| (at, Route::direct(chain)))
                .collect();
        for at in to {
            if !routes.contains_key(at)
                && let Some(route) = self.passing(from, *at)
            {
                routes.insert(*at, route);
            }
        }
        routes
    }

    /// Returns the route from the member at `from` to the member at `to`
    /// that passes the fewest members, of those the one whose members come
    /// first by their places, each chain between two as [`chains_to`] finds
    /// it, where no chain joins the two; none where no route does. A member
    /// is passed by its files outside the set to avoid, and one with one
    /// such file at most never is, since the chain to it and the chain on
    /// from it are one chain. The members are put in levels back from
    /// `to`, each those that reach a member of the level before by a chain,
    /// from one walk back for each level, until a level that `from`
    /// reaches; then each member passed is the first of the next level that
    /// a chain reaches.
    fn passing(&self, from: usize, to: usize) -> Option<Route<R>> {
        let (start, end) = (self.held(from)?, self.held(to)?);
        let passed: BTreeMap<usize, Held<R>> = (0..self.members.len())
            .filter(|at| *at != from && *at != to)
            .filter_map(|at| {
                let files = self.passable(at);
                let member = self.held(at)?.member.clone();
                (files.len() > 1).then_some((at, Held { member, files }))
            })
            .collect();
        let graph = self.view.graph();
        let mut left: BTreeMap<usize, usize> = BTreeMap::new();
        let mut targets = own(end);
        let mut fewest = 0;
        loop {
            let reaching = self.view.dependents(&targets, self.avoided);
            let reached = |held: &Held<R>| {
                held.files
                    .iter()
                    .any(|file| reaching.holds_file(&graph, *file))
            };
            if fewest > 0 && reached(start) {
                break;
            }
            let level: Vec<usize> = passed
                .iter()
                .filter(|(at, held)| !left.contains_key(*at) && reached(held))
                .map(|(at, _)| *at)
                .collect();
            if level.is_empty() {
                return None;
            }
            let files = level
                .iter()
                .filter_map(|at| passed.get(at))
                .flat_map(|held| held.files.iter().copied());
            targets = Set::of_files(files, []);
            for at in level {
                left.insert(at, fewest);
            }
            fewest += 1;
        }
        let mut chains: Vec<Witness<R>> = Vec::with_capacity(fewest + 1);
        let mut members = Vec::with_capacity(fewest);
        let mut at = start;
        for more in (0..fewest).rev() {
            let next = passed
                .iter()
                .filter(|(place, _)| left.get(*place) == Some(&more));
            let (place, chain) = chains_to(
                self.view,
                at,
                next.map(|(place, held)| (*place, held)),
                self.avoided,
            )
            .into_iter()
            .next()?;
            let held = passed.get(&place)?;
            chains.push(chain);
            members.push(held.member.clone());
            at = held;
        }
        chains.push(chains_to(self.view, at, [(to, end)], self.avoided).remove(&to)?);
        let mut chains = chains.into_iter();
        Some(Route {
            chain: chains.next()?,
            passed: members.into_iter().zip(chains).collect(),
        })
    }
}
