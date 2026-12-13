// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every dotted name that gives some file of a codebase something, with every file that it gives one of them: each name read as each file reads it, on the orders that count for that file (2.19, 2.20, 2.56 and 2.59 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::changed::Within;
use super::order::{Group, NOTHING, Place};
use super::walk::{Lookups, Way};

/// One file that asks names: the project that stands first for it, its
/// place in the codebase's list, its module name, and the orders that
/// count for it among those that have that project first (2.56).
pub(super) struct Asker {
    /// The project that stands first, or none for a file of no project.
    pub(super) first: Option<u32>,
    /// The file.
    pub(super) file: usize,
    /// Its module name, where it has one.
    pub(super) module: Option<String>,
    /// The orders that count for it.
    pub(super) own: Group,
}

/// One name read, whose longer names are still to read.
struct Visit {
    /// The dotted name; empty for the name of no part.
    name: String,
    /// The name as the orders that it is read on take it.
    state: usize,
    /// The orders that it is read on with the projects in any order
    /// (2.59); none where it is read with a project first.
    any: Option<Group>,
}

/// What one walk under one folder is known by: the name that it is at,
/// and each folder that the name is there, with whether a folder
/// outside the codebase may hold a part that it lacks.
type Under = (String, Vec<(Option<Place>, bool)>);

/// The names read so far, for the files that ask alike.
#[derive(Default)]
struct Table<'w> {
    /// Which names are read: a name that it does not hold is never read,
    /// and nor is any name beneath it.
    within: Within<'w>,
    /// Each name that gives something, with the files that it gives.
    given: BTreeMap<String, BTreeSet<usize>>,
    /// The names read, as the orders that each was read on take it.
    seen: BTreeSet<usize>,
    /// Each walk under one folder made, with a project first or with the
    /// projects in any order, by what it is known by: what stands under
    /// one folder alone is the same on every order, and is walked once,
    /// which the count of names walked in `tests/counted.rs` holds. A
    /// name beneath it that passes through a namespace package of which
    /// several roots hold an `__init__.py` is read in any order by the
    /// walk that first meets it: a name that is one folder, with every
    /// part above it a namespace package, is a module in each other
    /// place that holds it, so what stands beneath it is on every order
    /// what that one folder gives, or nothing.
    walked: BTreeSet<Under>,
    /// The names read on every order, with the projects in any order:
    /// what such a name gives, and each longer name, holds whatever any
    /// fewer orders give.
    on_every_order: BTreeSet<String>,
    /// The names whose longer names are still to read.
    pending: Vec<Visit>,
    /// The orders that count, with the projects in any order, for the
    /// files that ask now; none until one of their names is read so.
    any: Option<BTreeSet<Group>>,
    /// The parts below the roots, read with a project first, that one
    /// way alone does not give under one folder; none until the first
    /// files that ask with a project first read the roots. Every project
    /// that stands first reads the roots on one way, through the roots'
    /// one path, so each part there is the same thing for each of them:
    /// a part that one folder alone holds was read by the first, is
    /// walked, and gives each of the others the file that it gave the
    /// first. Those that ask later read the rest alone, so a codebase of
    /// projects that share no name asks each name below the roots once,
    /// and not once for each project that stands first, which the count
    /// of names asked whether one way alone gives them in
    /// `tests/counted.rs` holds.
    top: Option<Vec<String>>,
}

impl Table<'_> {
    /// Reads each name that is `visit` and one part more, a part that a
    /// folder of `visit` holds, as `class` reads it.
    fn read_below(&mut self, lookups: &mut Lookups<'_, '_>, class: &[&Asker], visit: &Visit) {
        let at_the_roots = visit.name.is_empty() && visit.any.is_none();
        if at_the_roots && let Some(rest) = self.top.clone() {
            for part in &rest {
                self.read_part(lookups, class, visit, part);
            }
            return;
        }
        let mut rest = Vec::new();
        for part in lookups.held_below(visit.state) {
            if !self.read_part(lookups, class, visit, part) {
                rest.push(part.to_owned());
            }
        }
        if at_the_roots {
            self.top = Some(rest);
        }
    }

    /// Reads the name that is `visit` and `part` after it, as `class`
    /// reads it; returns whether one way alone gives it under one folder
    /// as it is read with a project first.
    fn read_part(
        &mut self,
        lookups: &mut Lookups<'_, '_>,
        class: &[&Asker],
        visit: &Visit,
        part: &str,
    ) -> bool {
        let name = if visit.name.is_empty() {
            part.to_owned()
        } else {
            format!("{}.{part}", visit.name)
        };
        if !self.within.holds(&name) {
            // Not read on any order, as no name beneath it is: nothing is left to do for it.
            return true;
        }
        let alone = if visit.any.is_none() {
            self.alone_again(lookups, visit.state, part, &name)
        } else {
            None
        };
        if alone == Some(true) {
            return true;
        }
        let (state, passes) = lookups.longer(visit.state, part, &name);
        if passes && visit.any.is_none() {
            self.in_any_order(lookups, class, &name);
            return alone.is_some();
        }
        let read = Visit {
            name,
            state,
            any: visit.any,
        };
        self.arrive(lookups, read);
        alone.is_some()
    }

    /// Returns whether `name`, the name of `state` with `part` after it as
    /// it is read with a project first, stands under one folder alone
    /// where a walk made met it, the file that it gives then kept; none
    /// where it stands under no one folder alone.
    /// Nothing else is left to do for it, so that the prefix need not be
    /// read: read as any other, the name would give that file, pass
    /// through no package of several `__init__.py`, and not be walked
    /// again. So a name that one project alone holds is read once, and
    /// not once for each project that stands first, which the count of
    /// prefixes read in `tests/counted.rs` holds. A reading in any order
    /// does not take it, though no table is known that it would change
    /// there: the name would give the same file, and what stands below
    /// the one folder was walked. What it would skip is the mark of a
    /// name read on every order, by which the name is not read again on
    /// fewer; and the shortcut is held, by count and by drawn codebases,
    /// only where a project stands first.
    fn alone_again(
        &mut self,
        lookups: &mut Lookups<'_, '_>,
        state: usize,
        part: &str,
        name: &str,
    ) -> Option<bool> {
        let alone = lookups.alone(state, part, name)?;
        let under = (name.to_owned(), vec![(alone.place, alone.open)]);
        let again = self.walked.contains(&under);
        if again && let Some(given) = self.given.get_mut(name) {
            given.extend(alone.file);
        }
        Some(again)
    }

    /// Reads `name` with the projects in any order, on the orders that
    /// count so for each file of `class` (2.56, 2.59); unless it was
    /// read on every order, which gives whatever fewer orders give.
    fn in_any_order(&mut self, lookups: &mut Lookups<'_, '_>, class: &[&Asker], name: &str) {
        if self.on_every_order.contains(name) {
            return;
        }
        let counted = |asker: &&Asker| lookups.counted(None, asker.file, asker.module.as_deref());
        let groups = match &self.any {
            Some(groups) => groups.clone(),
            None => class.iter().map(counted).collect(),
        };
        for group in &groups {
            let read = Visit {
                name: name.to_owned(),
                state: lookups.look_up(None, *group, name),
                any: Some(*group),
            };
            self.arrive(lookups, read);
        }
        self.any = Some(groups);
    }

    /// Keeps what the name of `visit` gives, and its longer names to
    /// read, unless they were read: as the same orders take it, or under
    /// the one folder that the name is on each of them.
    fn arrive(&mut self, lookups: &Lookups<'_, '_>, visit: Visit) {
        let ways = lookups.ways(visit.state);
        let live: Vec<&Way> = ways.iter().filter(|way| way.lacks.is_none()).collect();
        if live.is_empty() {
            return;
        }
        let files = live.iter().filter_map(|way| way.gives());
        self.given
            .entry(visit.name.clone())
            .or_default()
            .extend(files);
        if visit.any == Some(NOTHING) {
            self.on_every_order.insert(visit.name.clone());
        }
        if !self.seen.insert(visit.state) {
            return;
        }
        if live.iter().all(|way| way.path.closed()) {
            let place = |way: &&Way| (way.path.places().next().copied(), way.open);
            let mut places: Vec<(Option<Place>, bool)> = live.iter().map(place).collect();
            places.sort_unstable();
            places.dedup();
            let under = (visit.name.clone(), places);
            if !self.walked.insert(under) {
                return;
            }
        }
        #[cfg(test)]
        super::order::counted::walk();
        self.pending.push(visit);
    }
}

/// Returns every dotted name that gives one of `askers` something, each
/// once, with every file that it gives one of them: for the files that
/// ask alike, a walk from the roots through each package, which asks
/// each part that one of its folders holds, on the orders that count for
/// them with their own project first; and, from the first name that
/// passes through a namespace package of which several roots hold an
/// `__init__.py`, on those that count with the projects in any order
/// (2.59). The files for which every allowed order counts ask first:
/// a name that they read on every order needs no reading on fewer.
/// A name with no file gives a package with no file. Only the names that
/// `within` holds are read.
pub(super) fn given(
    lookups: &mut Lookups<'_, '_>,
    askers: &[Asker],
    within: Within<'_>,
) -> BTreeMap<String, BTreeSet<usize>> {
    let mut classes: BTreeMap<(Group, Option<u32>), Vec<&Asker>> = BTreeMap::new();
    for asker in askers {
        let class = classes.entry((asker.own, asker.first)).or_default();
        class.push(asker);
    }
    let mut table = Table {
        within,
        ..Table::default()
    };
    for ((own, first), class) in &classes {
        table.any = None;
        let top = Visit {
            name: String::new(),
            state: lookups.top(*first, *own),
            any: first.is_none().then_some(*own),
        };
        table.pending.push(top);
        while let Some(visit) = table.pending.pop() {
            table.read_below(lookups, class, &visit);
        }
    }
    table.given
}
