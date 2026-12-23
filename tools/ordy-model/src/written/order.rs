// SPDX-License-Identifier: MIT OR Apache-2.0
//! The orders of a codebase's roots that are allowed for one file, and whether one of them stands as a lookup assumes (2.36 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::codebase::{Codebase, TOP};
use super::names::under;
use super::roots::{Found, Rooted};

/// One root of the codebase, with each project that gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Root {
    /// The root's folder.
    pub(super) folder: String,
    /// Each project that gives it, by its place among the projects, with
    /// the root's place among the roots that the project gives.
    givers: Vec<(usize, usize)>,
}

/// What a lookup assumes of the order of the roots: pairs of roots, each
/// by its place among [`Allowed::roots`], the first of a pair standing
/// before the second.
pub(super) type Assumed = BTreeSet<(usize, usize)>;

/// The orders of the roots that are allowed for one file (2.36): the one
/// order given; or each order in which every project gives its roots
/// together, in its own order, or in either order where they are inferred
/// (1.18), a root that two projects give standing once, where the order
/// first has it, with one project first or with the projects in any
/// order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Allowed {
    /// The roots, each once, in the codebase's order.
    pub(super) roots: Vec<Root>,
    /// How many projects give them: one, where the roots are given.
    projects: usize,
    /// The project that stands first on every allowed order: the file's
    /// own, the one that gives the roots given, or none where the
    /// projects stand in any order.
    first: Option<usize>,
}

/// Returns each root that `rooted` gives, in its order (1.17).
fn given_by(rooted: &Rooted) -> Vec<&String> {
    match rooted {
        Rooted::Stated { root, more, .. } => std::iter::once(root).chain(more).collect(),
        Rooted::Inferred { roots, .. } | Rooted::PassedOver { roots, .. } => roots.iter().collect(),
    }
}

/// Returns whether some order of `projects` things puts the first of
/// each pair of `before` before its second: whether the pairs hold no
/// cycle.
fn ordered(projects: usize, before: &BTreeSet<(usize, usize)>) -> bool {
    let mut waits = vec![0_usize; projects];
    for (_, later) in before {
        if let Some(count) = waits.get_mut(*later) {
            *count += 1;
        }
    }
    let mut free: Vec<usize> = (0..projects)
        .filter(|project| waits.get(*project) == Some(&0))
        .collect();
    let mut placed = 0;
    while let Some(project) = free.pop() {
        placed += 1;
        for (_, later) in before.range((project, 0)..=(project, usize::MAX)) {
            if let Some(count) = waits.get_mut(*later) {
                *count -= 1;
                if *count == 0 {
                    free.push(*later);
                }
            }
        }
    }
    placed == projects
}

impl Root {
    /// Returns the place of this root among the roots that `project`
    /// gives, or `None` where the project does not give it.
    fn place_in(&self, project: usize) -> Option<usize> {
        let given = self.givers.iter().find(|(giver, _)| *giver == project);
        given.map(|(_, place)| *place)
    }
}

impl Allowed {
    /// Returns the orders allowed for the file `from` of `codebase`
    /// (2.36): the order given, read as one project's; or those that have
    /// the file's own project first, the deepest project that it stands
    /// under, and the projects in any order for a file that no project
    /// holds.
    pub(super) fn of(from: &str, codebase: &Codebase) -> Self {
        let mut roots: Vec<Root> = Vec::new();
        let mut give = |folder: &String, project: usize, at: usize| {
            let given = (project, at);
            match roots.iter_mut().find(|root| root.folder == *folder) {
                Some(root) if root.place_in(project).is_none() => root.givers.push(given),
                Some(_) => {}
                None => roots.push(Root {
                    folder: folder.clone(),
                    givers: vec![given],
                }),
            }
        };
        let (projects, first) = match &codebase.found {
            Found::Given(folders) => {
                for (at, folder) in folders.iter().enumerate() {
                    give(folder, 0, at);
                }
                (1, Some(0))
            }
            Found::Projects(projects) => {
                let depth = |folder: &String| if folder == TOP { 0 } else { folder.len() + 1 };
                let holds =
                    |(_, (folder, _)): &(usize, &(String, Rooted))| under(folder, from).is_some();
                let own = projects.iter().enumerate().filter(holds);
                let own = own.max_by_key(|(_, (folder, _))| depth(folder));
                for (project, (_, rooted)) in projects.iter().enumerate() {
                    // A project's inferred roots stand in either order, so
                    // each is given at one place (1.18).
                    let inferred =
                        matches!(rooted, Rooted::Inferred { .. } | Rooted::PassedOver { .. });
                    for (at, root) in given_by(rooted).into_iter().enumerate() {
                        give(root, project, if inferred { 0 } else { at });
                    }
                }
                (projects.len(), own.map(|(at, _)| at))
            }
        };
        Self {
            roots,
            projects,
            first,
        }
    }

    /// Returns the same roots with their projects in any order.
    pub(super) fn in_any_order(&self) -> Self {
        Self {
            first: None,
            ..self.clone()
        }
    }

    /// Returns how many projects give one of `roots` at least.
    pub(super) fn givers_of(roots: &[&Root]) -> usize {
        let givers = roots.iter().flat_map(|root| root.givers.iter());
        let projects: BTreeSet<usize> = givers.map(|(project, _)| *project).collect();
        projects.len()
    }

    /// Returns whether an allowed order puts the first root of each pair
    /// of `assumed` before its second. A root that several projects give
    /// stands where the first of them stands, so each of them is tried as
    /// the one that brings it.
    pub(super) fn admits(&self, assumed: &Assumed) -> bool {
        #[cfg(test)]
        counted::count();
        let named = assumed
            .iter()
            .flat_map(|(earlier, later)| [*earlier, *later]);
        let several = |root: &usize| self.givers(*root).len() > 1;
        let shared: BTreeSet<usize> = named.filter(several).collect();
        let shared: Vec<usize> = shared.into_iter().collect();
        self.brought(assumed, &shared, &mut BTreeMap::new())
    }

    /// Returns each project that gives the root at the place `root`, with
    /// the root's place among the roots that the project gives.
    fn givers(&self, root: usize) -> &[(usize, usize)] {
        self.roots.get(root).map_or(&[], |root| &root.givers)
    }

    /// Returns whether an allowed order stands as `assumed` with each
    /// root of `brings` brought by its project, and each root of `shared`
    /// by one of the projects that give it.
    fn brought(
        &self,
        assumed: &Assumed,
        shared: &[usize],
        brings: &mut BTreeMap<usize, usize>,
    ) -> bool {
        let Some((root, later)) = shared.split_first() else {
            return self.stands(assumed, brings);
        };
        self.givers(*root).iter().any(|(project, _)| {
            brings.insert(*root, *project);
            self.brought(assumed, later, brings)
        })
    }

    /// Returns whether an allowed order stands as `assumed`, each root of
    /// `brings` brought by its project and every other root by the one
    /// project that gives it. A project brings the roots that no earlier
    /// project gives, together and in its own order: so two roots that
    /// one project brings stand in that project's order, in either order
    /// where they share a place, its inferred roots, and two that
    /// two projects bring stand as those projects do. The projects can
    /// stand so where no cycle is asked of them: the first project before
    /// every other, the one that brings a root before each other that
    /// gives it, and each pair that `assumed` asks.
    fn stands(&self, assumed: &Assumed, brings: &BTreeMap<usize, usize>) -> bool {
        let sole = |root: usize| self.givers(root).first().map(|(project, _)| *project);
        let bringer = |root: usize| brings.get(&root).copied().or_else(|| sole(root));
        let place = |root: usize, project: usize| self.roots.get(root)?.place_in(project);
        let mut before: BTreeSet<(usize, usize)> = BTreeSet::new();
        if let Some(first) = self.first {
            let others = (0..self.projects).filter(|other| *other != first);
            before.extend(others.map(|other| (first, other)));
        }
        for (root, project) in brings {
            let others = self
                .givers(*root)
                .iter()
                .filter(|(other, _)| other != project);
            before.extend(others.map(|(other, _)| (*project, *other)));
        }
        for (earlier, later) in assumed {
            let (Some(one), Some(other)) = (bringer(*earlier), bringer(*later)) else {
                return false;
            };
            if one != other {
                before.insert((one, other));
                continue;
            }
            match (place(*earlier, one), place(*later, one)) {
                (Some(earlier), Some(later)) if earlier <= later => {}
                _ => return false,
            }
        }
        ordered(self.projects, &before)
    }
}

/// A count of the questions put to [`Allowed::admits`] on this thread, so
/// that a test can hold a lookup to asking few of them.
#[cfg(test)]
pub(super) mod counted {
    use std::cell::Cell;

    thread_local! {
        /// How many questions were put on this thread.
        static ASKED: Cell<usize> = const { Cell::new(0) };
    }

    /// Counts one question.
    pub(super) fn count() {
        ASKED.with(|asked| asked.set(asked.get() + 1));
    }

    /// Returns how many questions were put on this thread, and starts
    /// the count again.
    pub(in crate::written) fn taken() -> usize {
        ASKED.with(Cell::take)
    }
}
