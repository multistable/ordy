// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the lookups of a codebase read, kept: what was read before they were kept, shared and only read by every lookups that read through it, and what each read since, numbered on from it.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::super::lookup::Taken;
use super::{After, Lookups, Start, State};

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
    /// that prefix and the part.
    pub(super) nexts: BTreeMap<usize, BTreeMap<Box<str>, usize>>,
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
