// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is known of the order in which a run's path holds a codebase's roots: the projects that give each root, the project that stands first for each file, and what a lookup assumes of the order, kept while an allowed order stands so (2.36 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::codebase::{Codebase, TOP, Written};
use crate::roots::{Found, Rooted};

#[cfg(test)]
pub(super) mod counted;
mod folded;
mod standing;

pub(super) use folded::{Learnt, Renumbered};
pub(super) use standing::admits;

/// One place in which a part is looked up: a root or a package's folder,
/// by its number among the folders, with the root that it stands under,
/// by that root's place among the roots that are given at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Place {
    /// The folder.
    pub(super) folder: u32,
    /// The root that it is or stands under.
    pub(super) root: u32,
}

/// For each root, by its place among those given at all, each project that
/// gives it, by its place among the projects, with the root's place among
/// the roots of that project: a root that two projects give stands where
/// the first of them on a run's path has it (2.36). The roots that a
/// project's roots inferred hold share one place, since they stand in
/// either order (1.18).
pub(super) type Givers = Vec<Vec<(u32, u32)>>;

/// One root standing before another on a run's path, each by its place
/// among the roots.
pub(super) type Before = (u32, u32);

/// What one way of a lookup assumes of the order of the roots, a set of
/// pairs, by its number among those that the lookups of a codebase came
/// to: the choices that the way took, one after the other.
pub(super) type Assumed = usize;

/// The last choice that a way took: one root before each other root that
/// holds a part, after what the way assumed before it. The pairs of an
/// [`Assumed`] are those of its choices, each kept as its root and the
/// holders, so that a way through many holders keeps as many choices as
/// it took and not as many pairs.
#[derive(Clone, Copy, Debug)]
struct Choice {
    /// What the way assumed before the choice.
    before: Assumed,
    /// The root that the choice puts first.
    root: u32,
    /// The roots that hold the part, the one chosen among them, by the
    /// number of their list.
    holders: usize,
}

/// The orders on which something is read, as the sets of pairs that the
/// ways to it assume, each an [`Assumed`]: a group, by its number among
/// those that the lookups of a codebase came to.
pub(super) type Group = usize;

/// The group of every allowed order: its one member assumes nothing.
pub(super) const NOTHING: Group = 0;

/// What the lookups of a codebase assumed of the order of its roots, each
/// thing numbered as they came to it.
#[derive(Clone, Default)]
struct Assumptions {
    /// The last choice of each thing assumed; none for the first, which
    /// assumes nothing.
    assumed: Vec<Option<Choice>>,
    /// Each list of roots that hold a part, in their order.
    holders: Vec<Arc<[u32]>>,
    /// The number of each such list.
    listed: BTreeMap<Arc<[u32]>, usize>,
    /// What each choice asked gave, by the project that stands first,
    /// what was assumed before it, the root chosen and the holders: what
    /// is then assumed, or none where no allowed order stands so.
    chosen: BTreeMap<(Option<u32>, Assumed, u32, usize), Option<Assumed>>,
    /// The number of what is assumed after each choice taken, by what
    /// was assumed before it, the root chosen and the holders.
    numbered: BTreeMap<(Assumed, u32, usize), Assumed>,
    /// The members of each group, in their order.
    groups: Vec<Arc<[Assumed]>>,
    /// The number of each group.
    grouped: BTreeMap<Arc<[Assumed]>, Group>,
}

impl Assumptions {
    /// Adds what `more`, assumed after these and numbered on from them,
    /// holds.
    fn extend(&mut self, more: Self) {
        self.assumed.extend(more.assumed);
        self.holders.extend(more.holders);
        self.listed.extend(more.listed);
        self.chosen.extend(more.chosen);
        self.numbered.extend(more.numbered);
        self.groups.extend(more.groups);
        self.grouped.extend(more.grouped);
    }
}

/// Returns the item at `at` of a list kept in two, `below` and then
/// `own`, numbered on from it.
fn layered<'a, T>(below: Option<&'a [T]>, own: &'a [T], at: usize) -> Option<&'a T> {
    let below = below.unwrap_or_default();
    if let Some(own_at) = at.checked_sub(below.len()) {
        return own.get(own_at);
    }
    below.get(at)
}

/// What is known of the order of a codebase's roots (2.36), and what the
/// lookups of the codebase assume of it: what was kept, shared and only
/// read, and what these lookups assumed since, numbered on from it.
#[derive(Clone)]
pub(super) struct Orders {
    /// Who gives each root.
    givers: Arc<Givers>,
    /// What was assumed before these were kept, shared with every other
    /// lookups of the codebase that read through it.
    below: Option<Arc<Assumptions>>,
    /// What was assumed since.
    own: Assumptions,
}

impl Orders {
    /// Returns what is known of the order where `givers` give the roots,
    /// with nothing assumed yet but the empty set, the one member of
    /// [`NOTHING`].
    pub(super) fn of(givers: Givers) -> Self {
        let mut orders = Self {
            givers: Arc::new(givers),
            below: None,
            own: Assumptions {
                assumed: vec![None],
                ..Assumptions::default()
            },
        };
        orders.group(vec![0]);
        orders
    }

    /// Keeps what has been assumed so far below, so that [`Orders::over`]
    /// shares it.
    pub(super) fn keep(&mut self) {
        let own = std::mem::take(&mut self.own);
        let mut below = match self.below.take() {
            Some(below) => Arc::try_unwrap(below).unwrap_or_else(|shared| (*shared).clone()),
            None => Assumptions::default(),
        };
        below.extend(own);
        self.below = Some(Arc::new(below));
    }

    /// Returns what is known of the order, read through what these kept,
    /// and nothing assumed since.
    pub(super) fn over(&self) -> Self {
        Self {
            givers: Arc::clone(&self.givers),
            below: self.below.clone(),
            own: Assumptions::default(),
        }
    }

    /// Returns what was kept below.
    fn below(&self) -> Option<&Assumptions> {
        self.below.as_deref()
    }

    /// Returns the last choice of the thing assumed `assumed`.
    fn choice(&self, assumed: Assumed) -> Option<Choice> {
        let below = self.below().map(|below| below.assumed.as_slice());
        layered(below, &self.own.assumed, assumed)
            .copied()
            .flatten()
    }

    /// Returns how many things have been assumed.
    fn assumed_count(&self) -> usize {
        self.below().map_or(0, |below| below.assumed.len()) + self.own.assumed.len()
    }

    /// Returns how many lists of holders are known.
    fn holders_count(&self) -> usize {
        self.below().map_or(0, |below| below.holders.len()) + self.own.holders.len()
    }

    /// Returns each project that gives the root at the place `root`, with
    /// the root's place among the roots that the project gives.
    fn givers(&self, root: u32) -> &[(u32, u32)] {
        let at = usize::try_from(root).ok();
        let givers = at.and_then(|at| self.givers.get(at));
        givers.map_or(&[], Vec::as_slice)
    }

    /// Returns how many projects give one of `roots` at least.
    pub(super) fn givers_of(&self, roots: &[u32]) -> usize {
        let givers = roots.iter().flat_map(|root| self.givers(*root));
        let projects: BTreeSet<u32> = givers.map(|(project, _)| *project).collect();
        projects.len()
    }

    /// Returns the root of `holders` that stands before each other of them
    /// on every order that has the project `first` first (2.36): the one
    /// that the project gives at its earliest place, since each root that
    /// it does not give stands after all of its own; none where it gives
    /// none of them, so that the order of the others decides, or where it
    /// gives two at that place, its inferred roots, which stand in either
    /// order (1.18), so that each order decides.
    pub(super) fn forced(&self, first: u32, holders: &[u32]) -> Option<u32> {
        let own = holders.iter().filter_map(|root| {
            let mut givers = self.givers(*root).iter();
            let given = givers.find(|(project, _)| *project == first);
            given.map(|(_, place)| (*place, *root))
        });
        let own: Vec<(u32, u32)> = own.collect();
        let (earliest, root) = own.iter().min().copied()?;
        let twice = own.iter().filter(|(place, _)| *place == earliest).nth(1);
        twice.is_none().then_some(root)
    }

    /// Returns each choice that `assumed` holds, the last first.
    fn choices(&self, assumed: Assumed) -> impl Iterator<Item = Choice> {
        let last = self.choice(assumed);
        std::iter::successors(last, |choice| self.choice(choice.before))
    }

    /// Returns the list numbered `holders`.
    fn holders(&self, holders: usize) -> Option<&Arc<[u32]>> {
        let below = self.below().map(|below| below.holders.as_slice());
        layered(below, &self.own.holders, holders)
    }

    /// Returns the roots of the list numbered `holders`.
    fn held(&self, holders: usize) -> &[u32] {
        self.holders(holders).map_or(&[], |held| held)
    }

    /// Returns the pairs that `assumed` holds, in their order, each once.
    fn pairs(&self, assumed: Assumed) -> Vec<Before> {
        let mut pairs = Vec::new();
        for choice in self.choices(assumed) {
            let others = self.held(choice.holders).iter();
            let others = others.filter(|other| **other != choice.root);
            pairs.extend(others.map(|other| (choice.root, *other)));
        }
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }

    /// Returns the number of the group of `members`.
    fn group(&mut self, mut members: Vec<Assumed>) -> Group {
        members.sort_unstable();
        members.dedup();
        let members: Arc<[Assumed]> = members.into();
        let below = self.below().and_then(|below| below.grouped.get(&members));
        if let Some(known) = below.or_else(|| self.own.grouped.get(&members)) {
            return *known;
        }
        let number = self.below().map_or(0, |below| below.groups.len()) + self.own.groups.len();
        self.own.groups.push(Arc::clone(&members));
        self.own.grouped.insert(members, number);
        number
    }

    /// Returns the members of `group`, in their order.
    pub(super) fn members(&self, group: Group) -> Arc<[Assumed]> {
        let below = self.below().map(|below| below.groups.as_slice());
        let members = layered(below, &self.own.groups, group);
        members.map_or_else(|| Arc::from([]), Arc::clone)
    }

    /// Returns the group whose one member is `assumed`.
    pub(super) fn only(&mut self, assumed: Assumed) -> Group {
        self.group(vec![assumed])
    }

    /// Returns the group that holds each member of each of `groups`, and
    /// [`NOTHING`] where there is none.
    pub(super) fn union(&mut self, groups: &[Group]) -> Group {
        match groups {
            [] => NOTHING,
            [one] => *one,
            _ => {
                let members = |group: &Group| self.members(*group).to_vec();
                let members = groups.iter().flat_map(members).collect();
                self.group(members)
            }
        }
    }

    /// Returns the orders of `group` on which the root `root` stands
    /// before each other of `holders`, which stand in their order, as a
    /// group: each member with that choice after it, where an allowed
    /// order that has the project `first` first, or the projects in any
    /// order where there is none, stands so; and none where no member
    /// does.
    pub(super) fn choose(
        &mut self,
        first: Option<u32>,
        group: Group,
        root: u32,
        holders: &[u32],
    ) -> Option<Group> {
        let fresh = self.holders_count();
        let below = self.below().and_then(|below| below.listed.get(holders));
        let known = below.or_else(|| self.own.listed.get(holders)).copied();
        let list = known.unwrap_or_else(|| {
            let held: Arc<[u32]> = holders.into();
            self.own.holders.push(Arc::clone(&held));
            self.own.listed.insert(held, fresh);
            fresh
        });
        let mut chosen = Vec::new();
        for assumed in self.members(group).iter() {
            #[cfg(test)]
            counted::count();
            let asked = (first, *assumed, root, list);
            let below = self.below().and_then(|below| below.chosen.get(&asked));
            let known = below.or_else(|| self.own.chosen.get(&asked)).copied();
            let with = known.unwrap_or_else(|| {
                let with = self.with(first, *assumed, root, list);
                self.own.chosen.insert(asked, with);
                with
            });
            chosen.extend(with);
        }
        (!chosen.is_empty()).then(|| self.group(chosen))
    }

    /// Returns `assumed` with the root `root` before each other of the
    /// holders numbered `list`, where an allowed order stands so. What
    /// has one of them before the root stands so on none, and what holds
    /// each of those pairs already is itself.
    fn with(
        &mut self,
        first: Option<u32>,
        assumed: Assumed,
        root: u32,
        list: usize,
    ) -> Option<Assumed> {
        let holders = self.holders(list).map(Arc::clone)?;
        let holds = |held: &[u32], root: u32| held.binary_search(&root).is_ok();
        let mut lacking: Vec<u32> = holders
            .iter()
            .copied()
            .filter(|other| *other != root)
            .collect();
        for choice in self.choices(assumed) {
            let held = self.held(choice.holders);
            if choice.root == root {
                lacking.retain(|other| !holds(held, *other));
            } else if holds(&holders, choice.root) && holds(held, root) {
                return None;
            }
        }
        if lacking.is_empty() {
            return Some(assumed);
        }
        let mut all = self.pairs(assumed);
        all.extend(lacking.into_iter().map(|other| (root, other)));
        if !admits(&self.givers, first, &all) {
            return None;
        }
        let asked = (assumed, root, list);
        let below = self.below().and_then(|below| below.numbered.get(&asked));
        if let Some(number) = below.or_else(|| self.own.numbered.get(&asked)) {
            return Some(*number);
        }
        let fresh = self.assumed_count();
        self.own.numbered.insert(asked, fresh);
        self.own.assumed.push(Some(Choice {
            before: assumed,
            root,
            holders: list,
        }));
        Some(fresh)
    }
}

/// What a codebase's roots give its lookups: the roots that hold a file,
/// the project that stands first for each file, and what is known of the
/// order.
pub(super) struct Searched {
    /// The roots that hold a file, each once, in the codebase's order.
    pub(super) places: Arc<[Place]>,
    /// For each file, by its place, the project that stands first on
    /// every order that is allowed for it: its own, the one that gives
    /// the roots given, or none for a file that no project holds.
    pub(super) first: Vec<Option<u32>>,
    /// What is known of the order.
    pub(super) orders: Orders,
}

/// Returns each root that `rooted` gives, in its order (1.17), and
/// whether they are inferred, and so stand in either order (1.18).
fn given_by(rooted: &Rooted) -> (Vec<&str>, bool) {
    match rooted {
        Rooted::Stated { root, more, .. } => {
            let given = std::iter::once(root).chain(more).map(String::as_str);
            (given.collect(), false)
        }
        Rooted::Inferred { roots, .. } | Rooted::PassedOver { roots, .. } => {
            (roots.iter().map(String::as_str).collect(), true)
        }
    }
}

/// Returns the place among the projects of the own project of the file at
/// `path`: the deepest that it stands under, by `deepest`, each project's
/// place by its folder (2.36).
fn own_project(path: &str, deepest: &BTreeMap<&str, u32>) -> Option<u32> {
    let mut folder = path;
    while let Some((above, _)) = folder.rsplit_once('/') {
        if let Some(project) = deepest.get(above) {
            return Some(*project);
        }
        folder = above;
    }
    deepest.get(TOP).copied()
}

/// Returns the place of each root among those that `given` holds, each
/// list one project's roots in its order, with whether they are inferred,
/// and who gives each: a project that gives one root twice gives it at its
/// first place, and a project whose roots are inferred gives each at one
/// place, since they stand in either order (1.18).
fn givers<'given>(given: &[(Vec<&'given str>, bool)]) -> (BTreeMap<&'given str, u32>, Givers) {
    let mut roots: BTreeMap<&str, u32> = BTreeMap::new();
    let mut givers: Givers = Vec::new();
    let number = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    for (project, (own, inferred)) in given.iter().enumerate() {
        for (at, root) in own.iter().enumerate() {
            let at = if *inferred { 0 } else { at };
            let fresh = number(givers.len());
            let place = *roots.entry(root).or_insert(fresh);
            if place == fresh {
                givers.push(Vec::new());
            }
            let listed = usize::try_from(place)
                .ok()
                .and_then(|at| givers.get_mut(at));
            if let Some(listed) = listed
                && listed.iter().all(|(giver, _)| *giver != number(project))
            {
                listed.push((number(project), number(at)));
            }
        }
    }
    (roots, givers)
}

/// Returns what the roots of `codebase` give its lookups (2.36): where
/// roots are given, the order given, read as one project's, which stands
/// first for every file; and else each project with the roots that it
/// gives, a file's own project, the deepest that it stands under,
/// standing first for it. `number` gives a root's folder, where a file
/// stands under it.
pub(super) fn searched(codebase: &Codebase<'_>, number: &dyn Fn(&str) -> Option<u32>) -> Searched {
    let given: Vec<(Vec<&str>, bool)> = match codebase.found {
        Found::Given(folders) => vec![(folders.iter().map(String::as_str).collect(), false)],
        Found::Projects(projects) => projects
            .iter()
            .map(|(_, rooted)| given_by(rooted))
            .collect(),
    };
    let (roots, givers) = givers(&given);
    let mut seen = BTreeSet::new();
    let mut places = Vec::new();
    let each = given.iter().flat_map(|(roots, _)| roots.iter());
    for root in each.filter(|root| seen.insert(**root)) {
        let place = number(root).zip(roots.get(root).copied());
        places.extend(place.map(|(folder, root)| Place { folder, root }));
    }
    let first = match codebase.found {
        Found::Given(_) => vec![Some(0); codebase.files.len()],
        Found::Projects(projects) => {
            let mut deepest = BTreeMap::new();
            for (at, (folder, _)) in projects.iter().enumerate() {
                deepest.insert(folder.as_str(), u32::try_from(at).unwrap_or(u32::MAX));
            }
            let own = |file: &Written<'_>| own_project(file.path, &deepest);
            codebase.files.iter().map(own).collect()
        }
    };
    Searched {
        places: places.into(),
        first,
        orders: Orders::of(givers),
    }
}
