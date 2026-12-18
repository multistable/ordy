// SPDX-License-Identifier: MIT OR Apache-2.0
//! The walks that tell whether an import is a step of a breach: from a file along the edges, or back along them, by routes that take no step in the rule's set to avoid, and, of an acyclic rule, that go on from any file of a member that they come to, but of the members that the caller bars (1.6 and 1.32 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use graph::{FileId, Node, Role, Set, View};

use crate::judge::asked::Held;
use crate::rule::Form;

/// Which way a walk goes along the edges.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    /// From a file to what it imports.
    Forward,
    /// From a file to what imports it.
    Back,
}

/// What the walks of one rule read: its view, its set to avoid, where it
/// has one, the members that hold each file, by their places, and the files
/// that a route may go on from at each member.
pub(super) struct Walks<'v, 'bytes, R: Role> {
    /// The view, with no cut.
    pub(super) view: &'v View<'bytes, R>,
    /// The set to avoid.
    pub(super) avoided: Option<&'v Set<R>>,
    /// The places of the members that hold each file, by the file's place.
    owners: BTreeMap<FileId<R>, Vec<usize>>,
    /// Of each member by its place, the files that a route that comes to one
    /// of them may go on from: of an acyclic rule, its files outside the set
    /// to avoid, where they are two or more; none of a forbid.
    pub(super) joins: Vec<Vec<FileId<R>>>,
    /// How many files the graph holds.
    pub(super) files: usize,
}

impl<'v, 'bytes, R: Role> Walks<'v, 'bytes, R> {
    /// Returns the walks of `members` of a rule of the form `form` on
    /// `view`, avoiding `avoided` where it is given, a route going on from
    /// any file of a member that it comes to where the rule is acyclic
    /// (1.6).
    pub(super) fn new(
        view: &'v View<'bytes, R>,
        avoided: Option<&'v Set<R>>,
        members: &[Held<R>],
        form: &Form,
    ) -> Self {
        let mut walks = Self {
            view,
            avoided,
            owners: owners(members),
            joins: Vec::new(),
            files: view.graph().files().len(),
        };
        if matches!(form, Form::Acyclic { .. }) {
            let passable = |held: &Held<R>| -> Vec<FileId<R>> {
                let files = held.files.iter().copied();
                let files: Vec<FileId<R>> = files.filter(|file| walks.passes(*file)).collect();
                if files.len() > 1 { files } else { Vec::new() }
            };
            let joins = members.iter().map(passable).collect();
            walks.joins = joins;
        }
        walks
    }

    /// Returns whether a route may take a step through `file`: one outside
    /// the set to avoid (1.32).
    pub(super) fn passes(&self, file: FileId<R>) -> bool {
        let graph = self.view.graph();
        self.avoided.is_none_or(|set| !set.holds_file(&graph, file))
    }

    /// Returns the places of the members that hold `file`.
    pub(super) fn owners(&self, file: FileId<R>) -> &[usize] {
        self.owners.get(&file).map_or(&[][..], Vec::as_slice)
    }

    /// Returns the files that a route that comes to a file of the member at
    /// `member` may go on from, as [`Walks::joins`] holds them.
    pub(super) fn joins(&self, member: usize) -> &[FileId<R>] {
        self.joins.get(member).map_or(&[][..], Vec::as_slice)
    }

    /// Walks from `start` along the edges the way `way` says, by routes
    /// that take no step in the set to avoid and go on from the files that
    /// [`Walks::joins`] holds of a member that they come to, each member's
    /// once, and returns whether `found` holds of a node that they reach,
    /// `start` aside; the walk stops at the first.
    pub(super) fn finds(
        &self,
        start: FileId<R>,
        way: Way,
        found: impl FnMut(Node<R>) -> bool,
    ) -> bool {
        self.finds_barring(start, way, &BTreeSet::new(), found)
    }

    /// Returns what [`Walks::finds`] returns, the routes going on from the
    /// files of no member whose place `barred` holds.
    fn finds_barring(
        &self,
        start: FileId<R>,
        way: Way,
        barred: &BTreeSet<usize>,
        mut found: impl FnMut(Node<R>) -> bool,
    ) -> bool {
        let mut seen = vec![false; self.files];
        let mut entered = vec![false; self.joins.len()];
        if let Some(seen) = seen.get_mut(place(start)) {
            *seen = true;
        }
        let mut next: VecDeque<FileId<R>> = VecDeque::from([start]);
        while let Some(file) = next.pop_front() {
            if file != start && !self.passes(file) {
                continue;
            }
            if way == Way::Forward
                && self
                    .view
                    .externals_from(file)
                    .any(|external| found(Node::External(external.package)))
            {
                return true;
            }
            let mut step = |step: FileId<R>| {
                let seen = seen.get_mut(place(step));
                if seen.is_some_and(|seen| !std::mem::replace(seen, true)) {
                    if found(Node::File(step)) {
                        return true;
                    }
                    next.push_back(step);
                }
                false
            };
            let stepped = if way == Way::Forward {
                self.view.edges_from(file).any(|edge| step(edge.to))
            } else {
                self.view.edges_to(file).any(|edge| step(edge.from))
            };
            if stepped {
                return true;
            }
            let members = if self.passes(file) {
                self.owners(file)
            } else {
                &[]
            };
            for member in members.iter().filter(|member| !barred.contains(*member)) {
                let fresh = entered
                    .get_mut(*member)
                    .is_some_and(|entered| !std::mem::replace(entered, true));
                if fresh && self.joins(*member).iter().any(|other| step(*other)) {
                    return true;
                }
            }
        }
        false
    }

    /// Returns the places of the members that `file` reaches, or that reach
    /// it, the way `way` says, by routes that take no step
    /// in the set to avoid and go on from the files of no member whose place
    /// `barred` holds: of a file that a route may take no step
    /// through, those that hold it alone.
    pub(super) fn members(
        &self,
        file: FileId<R>,
        way: Way,
        barred: &BTreeSet<usize>,
    ) -> BTreeSet<usize> {
        let mut members: BTreeSet<usize> = self.owners(file).iter().copied().collect();
        if self.passes(file) {
            self.finds_barring(file, way, barred, |node| {
                if let Node::File(file) = node {
                    members.extend(self.owners(file));
                }
                false
            });
        }
        members
    }
}

/// Returns the place of `file` among its graph's files.
pub(super) fn place<R: Role>(file: FileId<R>) -> usize {
    usize::try_from(file.index()).unwrap_or(usize::MAX)
}

/// Returns the places of the members that hold each file, as `members` hold
/// them.
fn owners<R: Role>(members: &[Held<R>]) -> BTreeMap<FileId<R>, Vec<usize>> {
    let mut owners: BTreeMap<FileId<R>, Vec<usize>> = BTreeMap::new();
    for (at, held) in members.iter().enumerate() {
        for file in &held.files {
            owners.entry(*file).or_default().push(at);
        }
    }
    owners
}
