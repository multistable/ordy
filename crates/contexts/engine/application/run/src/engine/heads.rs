// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the engine has the head of a range: written from its base where the base's layer of names answers the change, unless the engine links every head whole; and how many heads it had each way.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use graph::Snapshot;
use ports::{Caches, Changes, Parser, Projects, Tree, WorkingTrees};

use super::building::Building;
use crate::build::{self, Linked, Said};

#[cfg(test)]
thread_local! {
    /// How many heads this thread's runs wrote from their base.
    static WRITTEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns how many heads this thread's runs wrote from their base, and
/// starts the count again.
#[cfg(test)]
pub(crate) fn written_heads() -> usize {
    WRITTEN.with(std::cell::Cell::take)
}

/// How the engine has the head of a range, and how many heads it had each
/// way: written from the base's graph where its layer of names answers the
/// change, unless every head is to be linked whole.
#[derive(Clone, Debug, Default)]
pub(super) struct Heads {
    /// Whether every head is linked whole.
    whole: bool,
    /// How many heads were had each way, by its word.
    had: Arc<Mutex<BTreeMap<&'static str, usize>>>,
}

impl PartialEq for Heads {
    /// Returns whether the two have heads alike: what they had so far is
    /// no part of an engine's sameness.
    fn eq(&self, other: &Self) -> bool {
        self.whole == other.whole
    }
}

impl Eq for Heads {}

impl<W, P, J, C, R> Building<W, P, J, C, R> {
    /// Returns the engine that links the head of every range whole, as
    /// one that keeps no layer of names would: what a program that holds
    /// a head written from its base to the head linked whole asks of one of
    /// two engines. A host leaves it unset.
    #[must_use]
    pub fn linking_heads_whole(mut self) -> Self {
        self.heads.whole = true;
        self
    }

    /// Returns how many heads of ranges the engine had each way so far, by
    /// its word: `written` from the base, `taken` where a graph was kept,
    /// `linked whole` where the engine links every head whole, `not one
    /// base` for the working tree or several merge bases, and else why the
    /// base's layer did not answer the change (`no layer`, `links`,
    /// `projects`, `roots`, `rules`, `unread`, `refused`).
    #[must_use]
    pub fn heads_had(&self) -> BTreeMap<&'static str, usize> {
        self.heads.had.lock().map_or_default(|had| had.clone())
    }

    /// Counts one head had as `word` says.
    pub(super) fn had(&self, word: &'static str) {
        if let Ok(mut had) = self.heads.had.lock() {
            *had.entry(word).or_default() += 1;
        }
    }

    /// Returns whether the engine links the head of every range whole.
    pub(super) const fn heads_whole(&self) -> bool {
        self.heads.whole
    }
}

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the head `tree`, listed as `listed`, written from `base` and
    /// the change from it, its files read through `cache`, under the roots
    /// `given`; none where the base's layer of names does not answer the
    /// change. Counts the head as it was had.
    pub(super) fn written_from<T: Tree + Sync>(
        &self,
        tree: &T,
        (listed, (base, changes)): (&build::Listed<'_>, (&build::Base<'_>, &Changes)),
        cache: Option<&C::Cache>,
        given: &[String],
    ) -> Option<(Snapshot, Said, Linked)> {
        let outside = self.outside();
        let reading = (&outside.parser, cache, outside.threads);
        match build::overlaid((tree, listed), base, changes, reading, given) {
            Ok(head) => {
                #[cfg(test)]
                WRITTEN.with(|written| written.set(written.get() + 1));
                self.had("written");
                Some(head)
            }
            Err(whole) => {
                self.had(whole.word());
                None
            }
        }
    }
}
