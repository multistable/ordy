// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the engine has the head of a range: its bases built first, each under the head's roots that hold its files and under its own, a graph under each where the two differ, the head's refusal before a base's; written from its base where the base's layer of names answers the change, unless the engine links every head whole; and how many heads it had each way.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use graph::Snapshot;
use ports::{Caches, Changes, Entry, Parser, Projects, ReadThrough, Revisions, Tree, WorkingTrees};

use super::asked::Asked;
use super::building::{Building, through};
use crate::build::{self, Linked, Readers, Said};
use crate::check;
use crate::impact::Unimpacted;
use crate::question::Unanswered;
use crate::resolve::{Side, Unresolved, refused, unbuilt};

#[cfg(test)]
thread_local! {
    /// How many heads this thread's runs wrote from their base.
    static WRITTEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The bytes of the last head that this thread's runs wrote from its
    /// base, and of the last graph that they linked whole.
    static SEEN: std::cell::RefCell<[Vec<u8>; 2]> = const { std::cell::RefCell::new([Vec::new(), Vec::new()]) };
}

/// Returns how many heads this thread's runs wrote from their base, and
/// starts the count again.
#[cfg(test)]
pub(crate) fn written_heads() -> usize {
    WRITTEN.with(std::cell::Cell::take)
}

/// Returns the bytes of the last head that this thread's runs wrote from
/// its base, and of the last graph that they linked whole, and forgets
/// them.
#[cfg(test)]
pub(crate) fn seen_heads() -> [Vec<u8>; 2] {
    SEEN.with(std::cell::RefCell::take)
}

/// Keeps `bytes` as those of the last head that this thread's runs wrote
/// from its base.
#[cfg(test)]
fn saw_written(bytes: &[u8]) {
    SEEN.with(|seen| seen.borrow_mut()[0] = bytes.to_vec());
}

/// Keeps `bytes` as those of the last graph that this thread's runs
/// linked whole.
#[cfg(test)]
pub(super) fn saw_linked(bytes: &[u8]) {
    SEEN.with(|seen| seen.borrow_mut()[1] = bytes.to_vec());
}

/// A base of a change, its tree with its graph, what its codebase says
/// beside its facts and what linking found of it.
type BaseBuilt<T> = (T, (Snapshot, Said, Linked));

/// Returns each of `built`, the graphs of the base `commit` of `history`,
/// with its tree: `at_base`, that commit's tree, for the first, and the
/// tree read again for each other, so that each graph of a base is judged
/// as a base of its own (2.8 and 2.9 of `docs/spec/check.md`).
///
/// # Errors
///
/// The base's refusal, where its tree cannot be read again.
pub(super) fn with_trees<R: Revisions, G>(
    folder: &str,
    (history, commit): (&R, &str),
    at_base: R::Tree,
    built: Vec<G>,
) -> Result<Vec<(R::Tree, G)>, Unresolved> {
    let again = (1..built.len()).map(|_| history.tree(commit).map_err(refused(folder, Side::Base)));
    let trees = std::iter::once(Ok(at_base)).chain(again);
    let trees = trees.collect::<Result<Vec<_>, _>>()?;
    Ok(trees.into_iter().zip(built).collect())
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
    /// base` for the working tree or several merge bases, `change unread`
    /// where the change from the base could not be read, and else why the
    /// base's layer did not answer the change (`no layer`, `links`,
    /// `projects`, `roots`, `unread`, `refused`).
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
    /// Returns the head `tree`, listed as `listed` through `through`,
    /// written from `base` and the change from it, its files read through
    /// `cache` on `readers`, under the roots `given`; none where the base's
    /// layer of names does not answer the change. Counts the head as it was
    /// had.
    pub(super) fn written_from<T: Tree + Sync>(
        &self,
        (tree, listed, through): (&T, &build::Listed<'_>, &ReadThrough<'_>),
        (base, changes): (&build::Base<'_>, &Changes),
        (cache, readers): (Option<&C::Cache>, &Readers),
        given: &[String],
    ) -> Option<(Snapshot, Said, Linked)> {
        let outside = self.outside();
        let reading = (&outside.parser, cache, readers);
        let heads = (tree, listed, through);
        match build::overlaid(heads, base, changes, reading, (&outside.projects, given)) {
            Ok(head) => {
                #[cfg(test)]
                WRITTEN.with(|written| written.set(written.get() + 1));
                #[cfg(test)]
                saw_written(head.0.as_bytes());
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

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the graphs of `at_base`, a base's tree of the folder at
    /// `folder`, listed as [`Building::built`] lists it: one under the
    /// head's `roots` that hold a file of the base's codebase, in their
    /// order, so that a change which adds the key reads its base's
    /// breaches as owed; and one under the base's own, those that its key
    /// `roots` gives, or else those that its projects root it at, so that a
    /// root folder that the change renames keeps its debt, and a change
    /// that drops a root or turns two around reads no chain that neither
    /// list gives (2.9 of `docs/spec/check.md`). Where the head's roots
    /// hold no file of the base, or are the base's own key's, in their
    /// order, the base is one graph, under its own. Where the question
    /// `asked` its roots, they are every revision's, and the base is one
    /// graph, under those that hold a file of it.
    ///
    /// # Errors
    ///
    /// Those of [`Building::built_through`] and of its listing.
    pub(super) fn base_built<T: Tree + Sync>(
        &self,
        folder: &str,
        at_base: &T,
        (roots, asked): (&[String], &[String]),
    ) -> Result<Vec<(Snapshot, Said, Linked)>, Unanswered> {
        let entries = self.entries_of(folder, at_base)?;
        let through = through(folder, &entries)?;
        let listed = (&entries[..], &through);
        let held = check::holding(roots, &through);
        if !asked.is_empty() {
            return Ok(vec![self.built_through(folder, at_base, listed, &held)?]);
        }
        let own = self.own_roots((at_base, &through), folder)?;
        let under_own = self.built_through(folder, at_base, listed, &own)?;
        if held.is_empty() || held == own {
            return Ok(vec![under_own]);
        }
        let under_held = self.built_through(folder, at_base, listed, &held)?;
        Ok(vec![under_held, under_own])
    }

    /// Returns each base of `commits`, its tree in `history` with each of
    /// its graphs, under the head's `roots` that hold a file of it and
    /// under its own, or under the roots `asked` alone, as
    /// [`Building::base_built`] builds them; where one is refused, the head `tree`, linked under `roots`, whose
    /// entries are `entries` read through their links as `through`, is
    /// linked whole first, and its refusal, where it has one, comes before
    /// the base's (1.4 of `docs/spec/impact.md`).
    ///
    /// # Errors
    ///
    /// The head's refusal, or the base's.
    pub(super) fn bases_of<T: Tree + Sync>(
        &self,
        folder: &str,
        (tree, history): (&T, &W::History),
        (entries, through): (&[Entry], &ReadThrough<'_>),
        (roots, asked, commits): (&[String], &[String], &[String]),
    ) -> Result<Vec<BaseBuilt<<W::History as Revisions>::Tree>>, Unimpacted> {
        let bases = commits
            .iter()
            .map(|commit| {
                let at_base = history.tree(commit).map_err(refused(folder, Side::Base))?;
                let built = self
                    .base_built(folder, &at_base, (roots, asked))
                    .map_err(unbuilt(Side::Base))?;
                with_trees(folder, (history, commit), at_base, built)
            })
            .collect::<Result<Vec<_>, Unresolved>>()
            .map(|each| each.into_iter().flatten().collect());
        bases.or_else(|base| {
            self.built_through(folder, tree, (entries, through), roots)
                .map_err(unbuilt(Side::Head))?;
            Err(base.into())
        })
    }

    /// Returns the graph of the head `tree`, whose entries are `entries`,
    /// read through their links as `through`, under the roots `roots`: the
    /// one kept, where the last
    /// run kept it; else written from its one base of `bases`, where the
    /// head is a revision that `asked` names and has one merge base, the
    /// base's layer of names answers the change and the engine does not
    /// link every head whole; else linked whole. Each head is counted as it
    /// was had.
    ///
    /// # Errors
    ///
    /// Those of [`Building::built`], save those of its listing.
    pub(super) fn head_of<T: Tree + Sync>(
        &self,
        folder: &str,
        tree: &T,
        (entries, through): (&[Entry], &ReadThrough<'_>),
        (asked, roots): (&Asked, &[String]),
        bases: &[BaseBuilt<<W::History as Revisions>::Tree>],
    ) -> Result<(Snapshot, Said, Linked), Unanswered> {
        if self.heads_whole() {
            self.had("linked whole");
            return self.built_through(folder, tree, (entries, through), roots);
        }
        let ([(at_base, (snapshot, said, linked))], Some(_)) = (bases, asked.revision()) else {
            self.had("not one base");
            return self.built_through(folder, tree, (entries, through), roots);
        };
        let Ok(changes) = tree.changed_since(at_base) else {
            self.had("change unread");
            return self.built_through(folder, tree, (entries, through), roots);
        };
        let base = build::Base {
            snapshot,
            said,
            linked,
        };
        self.built_or_written(
            folder,
            tree,
            (entries, through),
            roots,
            Some((&base, &changes)),
        )
    }
}
