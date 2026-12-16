// SPDX-License-Identifier: MIT OR Apache-2.0
//! An import as the orders of a group take the name that it is looked up by: each way of the whole name, or, for `from a.b import c`, each way of `a.b.c` apart for each way of `a.b` (2.21, 2.52, 2.54 and 2.59 of `docs/spec/graph.md`).

use std::sync::Arc;

use super::super::order::Group;
use super::{Kept, Lookups, Start, Until, Way};

/// A name read after each way of a prefix, apart for each of them: with
/// each way of the longer name, the file that the last part of the prefix
/// is on the way that it comes from, where it is one.
pub(in crate::link) type After = Arc<[(Option<usize>, Way)]>;

/// An import as the orders of a group take the name that it is looked up
/// by (2.54): each way of the whole name; or, for `from a.b import c`,
/// each way of `a.b.c` apart for each way of `a.b`.
pub(in crate::link) struct Outcomes {
    /// The project that stands first on those orders, or none where the
    /// projects stand in any order.
    pub(in crate::link) first: Option<u32>,
    /// The ways of the whole name, for an import that is no `from a.b
    /// import c`.
    whole: Arc<[Way]>,
    /// The ways of `a.b.c`, each with the file of `a.b` on it.
    after: After,
}

impl Outcomes {
    /// Returns each way, with the file that it gives for the name less
    /// its last part where the import is `from a.b import c`.
    pub(in crate::link) fn ways(&self) -> impl Iterator<Item = (Option<usize>, &Way)> {
        let whole = self.whole.iter().map(|way| (None, way));
        whole.chain(self.after.iter().map(|(module, way)| (*module, way)))
    }
}

impl Lookups<'_, '_> {
    /// Returns each way in which the orders of the prefix `state` take
    /// `name` after it, the part that ends the dotted `whole`, kept
    /// apart for each way of the prefix: so that `from a.b import c` is
    /// read with the file that each way gives for `a.b` (2.52).
    fn after(&mut self, state: usize, name: &str, whole: &str) -> After {
        let asked = (state, Box::from(name));
        let below = self.below().and_then(|below| below.afters.get(&asked));
        if let Some(known) = below.or_else(|| self.memo.afters.get(&asked)) {
            return Arc::clone(known);
        }
        let read = self.state(state).map(|state| (state.first, state.parts));
        let (first, parts) = read.unwrap_or_default();
        let mut after = Vec::new();
        for way in self.ways(state).iter() {
            let taken = self.taken(first, way, parts, name, whole);
            after.extend(taken.into_iter().map(|taken| (way.file(), taken)));
        }
        let after: After = after.into();
        self.memo.afters.insert(asked, Arc::clone(&after));
        after
    }

    /// Returns the import that is looked up by the dotted `name`, `from`
    /// being the name that it imports where it is `from a.b import c`,
    /// as the orders of `start` take it, read as far as `until` says:
    /// none where a reading until a prefix passes meets one that does.
    fn import(
        &mut self,
        start: Start,
        name: &str,
        from: Option<&str>,
        until: Until,
    ) -> Option<Outcomes> {
        let Some(last) = from else {
            let state = self.read(start, name, until)?;
            return Some(Outcomes {
                first: start.0,
                whole: self.ways(state),
                after: Arc::from([]),
            });
        };
        let module = name.rsplit_once('.').map_or(name, |(module, _)| module);
        let state = self.read(start, module, until)?;
        let after = self.after(state, last, name);
        if until == Until::ItPasses && after.iter().any(|(_, way)| way.passes) {
            return None;
        }
        Some(Outcomes {
            first: start.0,
            whole: Arc::from([]),
            after,
        })
    }

    /// Returns the import that is looked up by the dotted `name`, as the
    /// orders of `group` take it with the project `first` first, or the
    /// projects in any order where there is none, on a path that holds
    /// the basedir numbered `basedir` before the roots, where one is
    /// given (2.79).
    pub(in crate::link) fn imported(
        &mut self,
        (first, group): (Option<u32>, Group),
        basedir: Option<u32>,
        name: &str,
        from: Option<&str>,
    ) -> Outcomes {
        let start = (first, group, Kept::AsOne, basedir);
        let read = self.import(start, name, from, Until::TheEnd);
        read.unwrap_or_else(|| Outcomes {
            first,
            whole: Arc::from([]),
            after: Arc::from([]),
        })
    }

    /// Returns the import that is looked up by the dotted `name`, as the
    /// orders of `group` that have the project `first` first take it;
    /// none where on one of them the name passes through a namespace
    /// package of which several roots hold an `__init__.py`, so that it
    /// is read with the projects in any order (2.59); on a path that
    /// holds the basedir numbered `basedir` before the roots, where one is
    /// given (2.79).
    pub(in crate::link) fn imported_own_first(
        &mut self,
        (first, group): (u32, Group),
        basedir: Option<u32>,
        name: &str,
        from: Option<&str>,
    ) -> Option<Outcomes> {
        let start = (Some(first), group, Kept::AsOne, basedir);
        self.import(start, name, from, Until::ItPasses)
    }
}
