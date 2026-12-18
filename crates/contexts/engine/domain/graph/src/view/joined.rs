// SPDX-License-Identifier: MIT OR Apache-2.0
//! A view whose given sets of files are each joined: a route that comes to a file of one may go on from any file of it, as an acyclic rule takes each member whole (1.6 of `docs/spec/rules.md`).
//!
//! A joined set stands in the walk that numbers the components as one more
//! node, which each of its files steps to and which steps to each of them,
//! so that its files share a component and the components are numbered
//! sinks first as the joins make them. Its closure is that of the view on
//! those components: a component reaches what its files reach. A joined
//! view offers nothing else, so that no walk of the view is taken for one
//! that respects the joins.

use super::closure::{Closure, Own};
use super::condensed::Condensed;
use super::edges::View;
use crate::id::{FileId, Role};
use crate::select::Set;
use crate::snapshot::place;

/// The sets of files joined, each of two files or more that the view holds,
/// with the sets that hold each file.
pub(super) struct Joins {
    /// The files of each set, by their indices.
    sets: Vec<Vec<u32>>,
    /// Where the sets of each file start in `of`, by the file's index, and
    /// where the last one's end.
    starts: Vec<usize>,
    /// The sets of each file, by their places, the files in their order.
    of: Vec<u32>,
}

impl Joins {
    /// Returns how many sets are joined.
    pub(super) const fn len(&self) -> usize {
        self.sets.len()
    }

    /// Returns the files of the set at `set`, by their indices.
    pub(super) fn files(&self, set: usize) -> &[u32] {
        self.sets.get(set).map_or(&[], Vec::as_slice)
    }

    /// Returns the places of the sets that hold the file of `index`.
    pub(super) fn holding(&self, index: u32) -> &[u32] {
        let at = place(index);
        let (start, end) = (self.starts.get(at), self.starts.get(at + 1));
        match (start, end) {
            (Some(start), Some(end)) => self.of.get(*start..*end).unwrap_or_default(),
            _ => &[],
        }
    }
}

/// A view in which each of some sets of files is joined: a route that
/// comes to a file of a set may go on from any file of it.
pub struct Joined<'v, 'bytes, R: Role> {
    /// The view.
    view: &'v View<'bytes, R>,
    /// The sets joined.
    joins: Joins,
}

impl<'bytes, R: Role> View<'bytes, R> {
    /// Returns the view with each of `sets` joined: a route that comes to
    /// a file of one may go on from any file of it. A set's files that the
    /// view does not hold are left out of it, and a set of one file or none
    /// joins nothing.
    #[must_use]
    pub fn joining(&self, sets: impl IntoIterator<Item = Vec<FileId<R>>>) -> Joined<'_, 'bytes, R> {
        let count = self.graph().files().len();
        let mut joined: Vec<Vec<u32>> = Vec::new();
        for set in sets {
            let mut files: Vec<u32> = set
                .into_iter()
                .filter(|file| self.holds(*file))
                .map(FileId::index)
                .collect();
            files.sort_unstable();
            files.dedup();
            if files.len() > 1 {
                joined.push(files);
            }
        }
        let mut starts = vec![0; count + 1];
        for file in joined.iter().flatten() {
            if let Some(size) = starts.get_mut(place(*file) + 1) {
                *size += 1;
            }
        }
        for at in 1..starts.len() {
            let before = starts.get(at - 1).copied().unwrap_or_default();
            if let Some(start) = starts.get_mut(at) {
                *start += before;
            }
        }
        let mut next = starts.clone();
        let mut of = vec![0; starts.last().copied().unwrap_or_default()];
        for (set, files) in (0_u32..).zip(&joined) {
            for file in files {
                let Some(slot) = next.get_mut(place(*file)) else {
                    continue;
                };
                if let Some(held) = of.get_mut(*slot) {
                    *held = set;
                }
                *slot += 1;
            }
        }
        Joined {
            view: self,
            joins: Joins {
                sets: joined,
                starts,
                of,
            },
        }
    }
}

impl<R: Role> Joined<'_, '_, R> {
    /// Returns the components of the joined view numbered sinks first, as
    /// [`View::condensed`] gives them of the view: the files of each set
    /// joined share a component, and every edge that the view follows goes
    /// to a file of the same component or of a smaller number.
    #[must_use]
    pub fn condensed(&self) -> Condensed<R> {
        self.view.condensed_with(Some(&self.joins))
    }

    /// Returns the closure of the joined view on `columns`, as
    /// [`View::closure`] gives it of the view: for each file, whether a
    /// route from it reaches each column, where a route that comes to a file
    /// of a set joined goes on from any file of it.
    #[must_use]
    pub fn closure(&self, columns: &[Set<R>]) -> Closure<R> {
        let own = Own::of(self.view, columns);
        self.view.closed(self.condensed(), own, columns.len())
    }
}
