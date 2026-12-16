// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a dotted name gives, looked up part by part as a tree of choices, with no order of the roots gone over: each way carries what it assumes of the order, and the ways that came to one place are one way, with the files that each of them met and those that some met (2.19, 2.20, 2.36, 2.38, 2.54 and 2.59 of `docs/spec/graph.md`).
//!
//! `walk/way.rs` holds one way and the ways that are alike made one;
//! `walk/imported.rs` an import as the orders of a group take its name.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::lookup::{Lookup, Path, Stands, Taken};
use super::order::{Group, NOTHING, Orders, Place};

mod imported;
mod way;

use imported::After;
pub(super) use imported::Outcomes;
pub(super) use way::Way;
use way::{Every, merged};
/// How a name is started: with the project that stands first, or none
/// where the projects stand in any order; on the orders of a group; its
/// ways kept as one or apart; and with the basedir, by its folder's
/// number, that a run's path holds before the roots, where there is one
/// (2.79).
type Start = (Option<u32>, Group, Kept, Option<u32>);

/// How the ways of a prefix are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kept {
    /// Those that are alike as one way, with the files that each of them
    /// met and those that some met.
    AsOne,
    /// Each apart, one for each thing that an order assumes.
    Apart,
}

/// How far a name is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Until {
    /// To its last part.
    TheEnd,
    /// To the first prefix of which a way passes through a namespace
    /// package of which several roots hold an `__init__.py` (2.59).
    ItPasses,
}

/// A prefix of a dotted name, looked up on the orders of one group: each
/// way that they take it, and each longer prefix that was read from it.
#[derive(Clone)]
struct State {
    /// The project that stands first on those orders, or none where the
    /// projects stand in any order.
    first: Option<u32>,
    /// The orders that the name is read on.
    group: Group,
    /// How its ways are kept.
    kept: Kept,
    /// How many parts the prefix holds.
    parts: usize,
    /// The ways.
    ways: Arc<[Way]>,
    /// Whether one of the ways passes through a namespace package of
    /// which several roots hold an `__init__.py` (2.59).
    passes: bool,
    /// The prefix with one more part, by that part.
    next: BTreeMap<Box<str>, usize>,
}

/// What a name is where one way alone gives it, on every order of those
/// that it is read on, and no place but one folder may hold what stands
/// under it.
pub(super) struct Alone {
    /// The file that the name gives, where it gives one.
    pub(super) file: Option<usize>,
    /// The folder under which its longer names stand; none for a module.
    pub(super) place: Option<Place>,
    /// Whether every part of it is a namespace package.
    pub(super) open: bool,
}

/// What the lookups of a codebase read: each prefix, by how it was started
/// and the parts after it, and what was asked on the way.
#[derive(Clone, Default)]
struct Memo {
    /// The prefixes read, numbered on from those of the memo below.
    states: Vec<State>,
    /// The name of no part, by how it is started.
    starts: BTreeMap<Start, usize>,
    /// What each first part is in the roots.
    firsts: BTreeMap<Box<str>, Taken>,
    /// Each name read after each way of a prefix, apart for each of
    /// them, by the prefix and the name.
    afters: BTreeMap<(usize, Box<str>), After>,
    /// Whether several roots hold an `__init__.py` of each prefix asked,
    /// which several projects give (2.59).
    through: BTreeMap<Box<str>, bool>,
    /// Each prefix of the memo below with one more part, read here, by
    /// that prefix and the part.
    nexts: BTreeMap<usize, BTreeMap<Box<str>, usize>>,
}

impl Memo {
    /// Adds what `more`, read after this memo and numbered on from it,
    /// holds.
    fn extend(&mut self, more: Self) {
        self.states.extend(more.states);
        self.starts.extend(more.starts);
        self.firsts.extend(more.firsts);
        self.afters.extend(more.afters);
        self.through.extend(more.through);
        for (from, nexts) in more.nexts {
            self.nexts.entry(from).or_default().extend(nexts);
        }
    }
}

/// The names looked up in one codebase, each prefix read once for each
/// project that stands first and each group of orders that it is read
/// on: what was read before these lookups were kept, shared and only read,
/// and what they read since.
pub(super) struct Lookups<'index, 'given> {
    /// What the names are looked up in.
    index: &'index Lookup<'given>,
    /// What is known and assumed of the order of the roots.
    pub(super) orders: Orders,
    /// The roots: where a first part is looked up.
    roots: Path,
    /// What was read before these lookups were kept, shared with every
    /// other lookups of the codebase that read through it.
    below: Option<Arc<Memo>>,
    /// What was read since.
    memo: Memo,
}

impl<'index, 'given> Lookups<'index, 'given> {
    /// Returns the names of `index`, none looked up, with `orders` known
    /// of the order of its roots.
    pub(super) fn new(index: &'index Lookup<'given>, orders: Orders) -> Self {
        Self {
            index,
            orders,
            roots: index.at_the_roots(),
            below: None,
            memo: Memo::default(),
        }
    }

    /// Keeps what these lookups have read and assumed so far below, so
    /// that [`Lookups::over`] shares it.
    pub(super) fn keep(&mut self) {
        let memo = std::mem::take(&mut self.memo);
        let mut below = match self.below.take() {
            Some(below) => Arc::try_unwrap(below).unwrap_or_else(|shared| (*shared).clone()),
            None => Memo::default(),
        };
        below.extend(memo);
        self.below = Some(Arc::new(below));
        self.orders.keep();
    }

    /// Returns lookups of the same codebase that read through what these
    /// kept, nothing read since: each prefix that these kept is read once
    /// for all of them, and what one reads beyond it is its own.
    pub(super) fn over(&self) -> Self {
        Self {
            index: self.index,
            orders: self.orders.over(),
            roots: self.roots.clone(),
            below: self.below.clone(),
            memo: Memo::default(),
        }
    }

    /// Returns what was kept below.
    fn below(&self) -> Option<&Memo> {
        self.below.as_deref()
    }

    /// Returns how many prefixes have been read.
    fn read_count(&self) -> usize {
        self.below().map_or(0, |below| below.states.len()) + self.memo.states.len()
    }

    /// Returns the prefix read at `at`.
    fn state(&self, at: usize) -> Option<&State> {
        let below = self.below().map_or(0, |below| below.states.len());
        if let Some(own) = at.checked_sub(below) {
            return self.memo.states.get(own);
        }
        self.below()?.states.get(at)
    }

    /// Returns the prefix at `from` with `part` after it, where it was
    /// read.
    fn next(&self, from: usize, part: &str) -> Option<usize> {
        let below = self.below().map_or(0, |below| below.states.len());
        if let Some(own) = from.checked_sub(below) {
            return self.memo.states.get(own)?.next.get(part).copied();
        }
        let kept = |memo: &Memo| memo.nexts.get(&from)?.get(part).copied();
        let next = self.below()?.states.get(from)?.next.get(part).copied();
        next.or_else(|| self.below().and_then(kept))
            .or_else(|| kept(&self.memo))
    }

    /// Keeps that the prefix at `from` with `part` after it is read at
    /// `next`.
    fn read_next(&mut self, from: usize, part: &str, next: usize) {
        let below = self.below().map_or(0, |below| below.states.len());
        if let Some(own) = from.checked_sub(below) {
            if let Some(state) = self.memo.states.get_mut(own) {
                state.next.insert(part.into(), next);
            }
            return;
        }
        let nexts = self.memo.nexts.entry(from).or_default();
        nexts.insert(part.into(), next);
    }

    /// Returns what the codebase is looked up in.
    pub(super) const fn index(&self) -> &'index Lookup<'given> {
        self.index
    }

    /// Returns the ways of the prefix `state`.
    pub(super) fn ways(&self, state: usize) -> Arc<[Way]> {
        let ways = self.state(state).map(|state| &state.ways);
        ways.map_or_else(|| Arc::from([]), Arc::clone)
    }

    /// Returns the name of no part, started as `start` says: one way,
    /// which looks the first part up in the roots, or in the basedir that
    /// the start names and then the roots (2.79).
    fn start(&mut self, start: Start) -> usize {
        let below = self.below().and_then(|below| below.starts.get(&start));
        if let Some(state) = below.or_else(|| self.memo.starts.get(&start)) {
            return *state;
        }
        let state = self.read_count();
        self.memo.starts.insert(start, state);
        let (first, group, kept, basedir) = start;
        let path = basedir.map_or_else(
            || self.roots.clone(),
            |folder| self.index.before_the_roots(folder),
        );
        let way = Way {
            path,
            part: None,
            lacks: None,
            open: true,
            passes: false,
            every: Every::default(),
            some: Arc::from([]),
            group,
        };
        #[cfg(test)]
        super::order::counted::read();
        self.memo.states.push(State {
            first,
            group,
            kept,
            parts: 0,
            ways: Arc::from([way]),
            passes: false,
            next: BTreeMap::new(),
        });
        state
    }

    /// Returns whether the dotted `prefix` is one of which at least two
    /// roots hold an `__init__.py` at its path under them, and at least
    /// two projects each give one of those roots (2.59).
    fn through(&mut self, prefix: &str) -> bool {
        let below = self.below().and_then(|below| below.through.get(prefix));
        if let Some(known) = below.or_else(|| self.memo.through.get(prefix)) {
            return *known;
        }
        let roots = self.index.bearing(prefix);
        let through = roots.len() > 1 && self.orders.givers_of(&roots) > 1;
        self.memo.through.insert(prefix.into(), through);
        through
    }

    /// Returns whether a name passes, at the part that `stands` after
    /// `way`, the part that ends the dotted `prefix`, through a namespace
    /// package of which several roots hold an `__init__.py` (2.59): the
    /// part is an `__init__.py` that extends its path, every part before
    /// it is a namespace package, and several roots that several projects
    /// give hold an `__init__.py` of the prefix.
    fn passes_at(&mut self, way: &Way, stands: Stands, prefix: &str) -> bool {
        matches!(stands, Stands::Extends(_)) && way.open && self.through(prefix)
    }

    /// Returns what `part` is in the places of `path`, the roots read
    /// once for each part.
    fn part_in(&mut self, path: &Path, part: &str) -> Taken {
        if !path.same(&self.roots) {
            return self.index.part_in(path, part);
        }
        let below = self.below().and_then(|below| below.firsts.get(part));
        if let Some(known) = below.or_else(|| self.memo.firsts.get(part)) {
            return known.clone();
        }
        let taken = self.index.part_in(path, part);
        self.memo.firsts.insert(part.into(), taken.clone());
        taken
    }

    /// Returns `way` with `part`, what its next part is and where the one
    /// after it is looked up, taken on the orders of `group`, where
    /// `prefix` is the dotted prefix that the part ends. The way keeps
    /// whether it passed at an earlier part as well: no reading tells this
    /// from marking the part alone, since a prefix one of whose ways
    /// passes is marked so, and every longer prefix read from it, and the
    /// mark of a way only keeps it apart from a way alike in all else,
    /// which gives the same files on the same orders.
    fn with_the_part(
        &mut self,
        way: &Way,
        part: (Stands, Path),
        group: Group,
        prefix: &str,
    ) -> Way {
        let (stands, path) = part;
        let mut taken = way.taking(stands, path, group);
        taken.passes |= self.passes_at(way, stands, prefix);
        taken
    }

    /// Returns each way in which the orders of `way`, which took `parts`
    /// parts, take `part` after them, the part that ends the dotted
    /// `prefix`: one where one holder decides, one for each holder that
    /// some of its orders may take first, and the way itself, lacking the
    /// part, where nothing holds it (2.20, 2.36). Where the project
    /// `first` gives one of several holders, its own earliest decides on
    /// every order that has it first: the way keeps its orders, nothing
    /// is asked of them, and nothing more is assumed, since what would be
    /// holds on each of them already.
    fn taken(
        &mut self,
        first: Option<u32>,
        way: &Way,
        parts: usize,
        part: &str,
        prefix: &str,
    ) -> Vec<Way> {
        if way.lacks.is_some() {
            return vec![way.clone()];
        }
        match self.part_in(&way.path, part) {
            // The way keeps the places in which the part was looked up,
            // where its file would stand (2.68).
            Taken::Nothing => vec![Way {
                lacks: Some(parts),
                ..way.clone()
            }],
            Taken::One(stands, path) => {
                vec![self.with_the_part(way, (stands, path), way.group, prefix)]
            }
            Taken::Choices(choices) => {
                let mut holders: Vec<u32> = choices.iter().map(|(root, _, _)| *root).collect();
                holders.sort_unstable();
                let forced = first.and_then(|first| self.orders.forced(first, &holders));
                if let Some((_, stands, path)) =
                    choices.iter().find(|(root, _, _)| Some(*root) == forced)
                {
                    let part = (*stands, path.clone());
                    return vec![self.with_the_part(way, part, way.group, prefix)];
                }
                let mut ways = Vec::new();
                for (root, stands, path) in choices {
                    let chosen = self.orders.choose(first, way.group, root, &holders);
                    let Some(group) = chosen else {
                        continue;
                    };
                    ways.push(self.with_the_part(way, (stands, path), group, prefix));
                }
                ways
            }
        }
    }

    /// Returns the prefix `prefix`, which is the one at `from` and then
    /// `part`, read: each way that lacks a part stays as it is, and each
    /// other takes the part in its places.
    fn step(&mut self, from: usize, part: &str, prefix: &str) -> usize {
        if let Some(next) = self.next(from, part) {
            return next;
        }
        let Some(state) = self.state(from) else {
            return from;
        };
        let (first, kept, parts) = (state.first, state.kept, state.parts);
        let group = state.group;
        let before = Arc::clone(&state.ways);
        let passes = state.passes;
        let ways = if before.iter().all(|way| way.lacks.is_some()) {
            before
        } else {
            let mut ways = Vec::new();
            for way in before.iter() {
                ways.extend(self.taken(first, way, parts, part, prefix));
            }
            if kept == Kept::AsOne {
                ways = merged(ways, &mut self.orders);
            }
            // The ways of a prefix part the orders that it is read on
            // among them: one way alone is taken on every one of them.
            if let [only] = ways.as_mut_slice() {
                only.group = group;
            }
            ways.into()
        };
        let read = State {
            first,
            group,
            kept,
            parts: parts + 1,
            passes: passes || ways.iter().any(|way| way.passes),
            ways,
            next: BTreeMap::new(),
        };
        let next = self.read_count();
        #[cfg(test)]
        super::order::counted::read();
        self.memo.states.push(read);
        self.read_next(from, part, next);
        next
    }

    /// Returns the dotted `name` read on the orders of `group`, with the
    /// project `first` first, or the projects in any order where there
    /// is none: its first part looked up in the roots, and each later
    /// part where the part before it says (2.19, 2.20). The ways are
    /// kept as `start` says; a reading until a prefix passes ends there,
    /// with none.
    fn read(&mut self, start: Start, name: &str, until: Until) -> Option<usize> {
        let mut state = self.start(start);
        let mut end = 0;
        for part in name.split('.') {
            end += part.len();
            state = self.step(state, part, name.get(..end).unwrap_or(name));
            end += 1;
            let passes = self.state(state).is_some_and(|state| state.passes);
            if until == Until::ItPasses && passes {
                return None;
            }
        }
        Some(state)
    }

    /// Returns the dotted `name` read on the orders of `group`, with the
    /// project `first` first, the ways that are alike as one.
    pub(super) fn look_up(&mut self, first: Option<u32>, group: Group, name: &str) -> usize {
        let read = self.read((first, group, Kept::AsOne, None), name, Until::TheEnd);
        read.unwrap_or_default()
    }

    /// Returns the dotted `name` read on the orders of `group`, with the
    /// project `first` first, each way of it kept apart: one for each
    /// thing that an order assumes.
    pub(super) fn each_way(&mut self, first: Option<u32>, group: Group, name: &str) -> usize {
        let read = self.read((first, group, Kept::Apart, None), name, Until::TheEnd);
        read.unwrap_or_default()
    }

    /// Returns the orders that count for the file at `file` in the
    /// codebase's list, whose module name is `module`, among those that
    /// have the project `first` first, or the projects in any order
    /// (2.56): those on which the lookup gives the file for that name;
    /// and every one for a file that has no module name.
    pub(super) fn counted(
        &mut self,
        first: Option<u32>,
        file: usize,
        module: Option<&str>,
    ) -> Group {
        let Some(module) = module else {
            return NOTHING;
        };
        let state = self.look_up(first, NOTHING, module);
        let ways = self.ways(state);
        // The ways part the allowed orders among them: where each gives
        // the file, every allowed order counts.
        if ways.iter().all(|way| way.gives() == Some(file)) {
            return NOTHING;
        }
        let gives = ways.iter().filter(|way| way.gives() == Some(file));
        let groups: Vec<Group> = gives.map(|way| way.group).collect();
        self.orders.union(&groups)
    }

    /// Returns each part that a place of a way of `state` holds, where
    /// the way lacks no part: what a longer name may give something by.
    pub(super) fn held_below(&self, state: usize) -> BTreeSet<&'given str> {
        let ways = self.ways(state);
        let live = ways.iter().filter(|way| way.lacks.is_none());
        live.flat_map(|way| self.index.held_in(&way.path)).collect()
    }

    /// Returns what the prefix at `state`, which passes through no
    /// namespace package of which several roots hold an `__init__.py`,
    /// gives with `part` after it, where `name` is the dotted name that
    /// it ends and one way alone gives it: the one way of the prefix that
    /// lacks no part takes the part as one thing on every order, with one
    /// folder at most below it. None where it is taken in another way;
    /// where nothing holds the part; and where the name passes there
    /// through such a package (2.59). The longer prefix is not kept as
    /// read.
    pub(super) fn alone(&mut self, state: usize, part: &str, name: &str) -> Option<Alone> {
        #[cfg(test)]
        super::order::counted::ask_alone();
        let ways = self.ways(state);
        let mut live = ways.iter().filter(|way| way.lacks.is_none());
        let (Some(way), None) = (live.next(), live.next()) else {
            return None;
        };
        let Taken::One(stands, path) = self.part_in(&way.path, part) else {
            return None;
        };
        let passes = self.passes_at(way, stands, name);
        (path.closed() && !passes).then(|| Alone {
            file: stands.file(),
            place: path.places().next().copied(),
            open: way.open && stands.namespace(),
        })
    }

    /// Returns the prefix at `state` with `part` after it, read, where
    /// `name` is the dotted name that it ends; with whether one of its
    /// ways passes through a namespace package of which several roots
    /// hold an `__init__.py` (2.59).
    pub(super) fn longer(&mut self, state: usize, part: &str, name: &str) -> (usize, bool) {
        let next = self.step(state, part, name);
        let passes = self.state(next).is_some_and(|state| state.passes);
        (next, passes)
    }

    /// Returns the name of no part as the orders of `group` read it with
    /// the project `first` first.
    pub(super) fn top(&mut self, first: Option<u32>, group: Group) -> usize {
        self.start((first, group, Kept::AsOne, None))
    }
}
