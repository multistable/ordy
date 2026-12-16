// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the lookups of a codebase read, kept: what was read before they were kept, shared and only read by every lookups that read through it, and what each read since, numbered on from it.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::super::lookup::Taken;
use super::super::order::{self, Renumbered};
use super::{After, Lookups, Start, State, Way};

/// What the lookups of a codebase read: each prefix, by how it was started
/// and the parts after it, and what was asked on the way.
#[derive(Clone, Default)]
pub(super) struct Memo {
    /// The prefixes read, numbered on from those of the memo below.
    pub(super) states: Vec<State>,
    /// The name of no part, by how it is started.
    pub(super) starts: BTreeMap<Start, usize>,
    /// What each first part is in the roots.
    pub(super) firsts: BTreeMap<Box<str>, Taken>,
    /// Each name read after each way of a prefix, apart for each of
    /// them, by the prefix and the name.
    pub(super) afters: BTreeMap<(usize, Box<str>), After>,
    /// Whether several roots hold an `__init__.py` of each prefix asked,
    /// which several projects give (2.59).
    pub(super) through: BTreeMap<Box<str>, bool>,
    /// Each prefix of the memo below with one more part, read here, by
    /// that prefix and the part: none in a memo that is kept below, whose
    /// prefixes hold their longer ones themselves.
    pub(super) nexts: BTreeMap<usize, BTreeMap<Box<str>, usize>>,
}

/// What one lookups read beyond what was kept below them, with how many
/// prefixes were kept when they began: what [`Lookups::fold`] keeps.
pub(in crate::link) struct Learnt {
    /// How many prefixes were kept when the lookups began.
    kept: usize,
    /// What they read beyond.
    memo: Memo,
    /// What they assumed beyond.
    assumed: order::Learnt,
}

impl Learnt {
    /// Returns whether the lookups read and assumed nothing beyond what was
    /// kept below them.
    #[cfg(test)]
    pub(in crate::link) fn nothing(&self) -> bool {
        let Memo {
            states,
            starts,
            firsts,
            afters,
            through,
            nexts,
        } = &self.memo;
        states.is_empty()
            && starts.is_empty()
            && firsts.is_empty()
            && afters.is_empty()
            && through.is_empty()
            && nexts.is_empty()
            && self.assumed.nothing()
    }
}

/// Where a prefix that one lookups read stands: started, or read after a
/// prefix with one more part.
#[derive(Clone)]
enum Parent {
    /// Started as the start says.
    Started(Start),
    /// Read after the prefix at the place, by the part.
    After(usize, Box<str>),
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
            if let Some(state) = self.states.get_mut(from) {
                state.next.extend(nexts);
            }
        }
    }

    /// Keeps what `learnt` read beyond this memo, which was kept below the
    /// lookups that read it: each prefix that it read and this memo did
    /// not hold, numbered on from those held, its ways' groups as
    /// `groups` numbers them, and each that this memo held read again
    /// taken as held.
    fn fold(&mut self, (kept, memo): (usize, Memo), groups: &Renumbered) {
        let Memo {
            states,
            starts,
            firsts,
            afters,
            through,
            nexts,
        } = memo;
        let mut parents: Vec<Option<Parent>> = vec![None; states.len()];
        let mut place = |at: usize, parent: Parent| {
            let slot = at.checked_sub(kept).and_then(|own| parents.get_mut(own));
            if let Some(slot) = slot {
                *slot = Some(parent);
            }
        };
        for (start, at) in starts {
            place(at, Parent::Started(start));
        }
        for (from, parts) in nexts {
            for (part, at) in parts {
                place(at, Parent::After(from, part));
            }
        }
        for (own, state) in states.iter().enumerate() {
            for (part, at) in &state.next {
                place(*at, Parent::After(kept + own, part.clone()));
            }
        }
        let mut numbers: Vec<usize> = Vec::with_capacity(states.len());
        for (state, parent) in states.into_iter().zip(parents) {
            let at = self.held(parent, (kept, &numbers), (state, groups));
            numbers.push(at);
        }
        for ((state, name), after) in afters {
            let state = numbered(state, kept, &numbers);
            let after: After = if after.iter().all(|(_, way)| kept_group(way, groups)) {
                after
            } else {
                let regrouped = after
                    .iter()
                    .map(|(file, way)| (*file, regrouped(way, groups)));
                regrouped.collect()
            };
            self.afters.entry((state, name)).or_insert(after);
        }
        for (part, taken) in firsts {
            self.firsts.entry(part).or_insert(taken);
        }
        for (prefix, through) in through {
            self.through.entry(prefix).or_insert(through);
        }
    }

    /// Returns where this memo holds `state`, read after `parent`: where
    /// the memo held it already, or kept anew; `numbers` gives where each
    /// prefix above `kept` that was read before it is held.
    fn held(
        &mut self,
        parent: Option<Parent>,
        (kept, numbers): (usize, &[usize]),
        (state, groups): (State, &Renumbered),
    ) -> usize {
        let fresh = self.states.len();
        let at = match parent {
            Some(Parent::Started((first, group, kept_as, basedir))) => {
                let start = (first, groups.group(group), kept_as, basedir);
                *self.starts.entry(start).or_insert(fresh)
            }
            Some(Parent::After(from, part)) => {
                let from = numbered(from, kept, numbers);
                let above = self.states.get_mut(from);
                above.map_or(fresh, |above| *above.next.entry(part).or_insert(fresh))
            }
            None => fresh,
        };
        if at == fresh {
            let ways: Arc<[Way]> = if state.ways.iter().all(|way| kept_group(way, groups)) {
                Arc::clone(&state.ways)
            } else {
                state
                    .ways
                    .iter()
                    .map(|way| regrouped(way, groups))
                    .collect()
            };
            self.states.push(State {
                group: groups.group(state.group),
                ways,
                next: BTreeMap::new(),
                ..state
            });
        }
        at
    }
}

/// Returns `at`, the place of a prefix that lookups which began where
/// `kept` prefixes were kept read, where `numbers` keeps those above.
fn numbered(at: usize, kept: usize, numbers: &[usize]) -> usize {
    let own = at.checked_sub(kept);
    own.and_then(|own| numbers.get(own).copied()).unwrap_or(at)
}

/// Returns whether `groups` numbers the group of `way` as it is.
fn kept_group(way: &Way, groups: &Renumbered) -> bool {
    groups.group(way.group) == way.group
}

/// Returns `way` with its group as `groups` numbers it.
fn regrouped(way: &Way, groups: &Renumbered) -> Way {
    Way {
        group: groups.group(way.group),
        ..way.clone()
    }
}

impl Lookups<'_, '_> {
    /// Keeps what these lookups have read and assumed so far below, so
    /// that [`Lookups::over`] shares it.
    pub(in crate::link) fn keep(&mut self) {
        let memo = std::mem::take(&mut self.memo);
        let mut below = match self.below.take() {
            Some(below) => Arc::try_unwrap(below).unwrap_or_else(|shared| (*shared).clone()),
            None => Memo::default(),
        };
        below.extend(memo);
        self.below = Some(Arc::new(below));
        self.orders.keep();
    }

    /// Returns what these lookups read and assumed beyond what was kept
    /// below them, and forgets it.
    pub(in crate::link) fn learnt(&mut self) -> Learnt {
        Learnt {
            kept: self.below().map_or(0, |below| below.states.len()),
            memo: std::mem::take(&mut self.memo),
            assumed: self.orders.learnt(),
        }
    }

    /// Keeps below what `learnt`, read by lookups over these, read and
    /// assumed beyond them, so that lookups over these read none of it
    /// again: each prefix and each thing assumed that these did not keep,
    /// numbered on from those kept, and each that these kept taken as
    /// kept.
    pub(in crate::link) fn fold(&mut self, learnt: Learnt) {
        self.keep();
        let Learnt {
            kept,
            memo,
            assumed,
        } = learnt;
        let groups = self.orders.fold(assumed);
        let below = Arc::make_mut(self.below.get_or_insert_with(Arc::default));
        below.fold((kept, memo), &groups);
    }

    /// Returns lookups of the same codebase that read through what these
    /// kept, nothing read since: each prefix that these kept is read once
    /// for all of them, and what one reads beyond it is its own.
    pub(in crate::link) fn over(&self) -> Self {
        Self {
            index: self.index,
            orders: self.orders.over(),
            roots: self.roots.clone(),
            below: self.below.clone(),
            memo: Memo::default(),
        }
    }

    /// Returns what was kept below.
    pub(super) fn below(&self) -> Option<&Memo> {
        self.below.as_deref()
    }

    /// Returns how many prefixes have been read.
    pub(super) fn read_count(&self) -> usize {
        self.below().map_or(0, |below| below.states.len()) + self.memo.states.len()
    }

    /// Returns the prefix read at `at`.
    pub(super) fn state(&self, at: usize) -> Option<&State> {
        let below = self.below().map_or(0, |below| below.states.len());
        if let Some(own) = at.checked_sub(below) {
            return self.memo.states.get(own);
        }
        self.below()?.states.get(at)
    }

    /// Returns the prefix at `from` with `part` after it, where it was
    /// read.
    pub(super) fn next(&self, from: usize, part: &str) -> Option<usize> {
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
    pub(super) fn read_next(&mut self, from: usize, part: &str, next: usize) {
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
}
