// SPDX-License-Identifier: MIT OR Apache-2.0
//! Units given to a frozen graph after it is frozen, which may nest: each unit by its name and its files, the unit that holds it, and the smallest unit of each file (4.2 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use super::view::Graph;
use crate::id::{FileId, Role, UnitId};

/// Units that nest, given to a graph of the role `R` by
/// [`Graph::with_units`]: of any two, either they share no file or one
/// holds every file of the other, so that they make a forest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forest<R: Role> {
    /// Each unit's name, in their order.
    names: Vec<String>,
    /// Each unit's files, in the order of their paths.
    files: Vec<Vec<FileId<R>>>,
    /// The smallest other unit that holds each unit, where one does.
    parents: Vec<Option<UnitId<R>>>,
    /// The smallest unit of each file of the graph, by the file's place.
    smallest: Vec<Option<UnitId<R>>>,
}

/// Why units make no forest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tangled {
    /// Two units have this one name.
    SameName(String),
    /// Two units share a file and neither holds every file of the other:
    /// the two names, in their order.
    Overlap(String, String),
}

impl<R: Role> Forest<R> {
    /// Returns the forest of `units` on `graph`, each a name and the files
    /// that the unit holds, given in any order. Where two units hold the
    /// same files, the one whose name comes first holds the other.
    ///
    /// # Errors
    ///
    /// Returns [`Tangled`] where two units have one name, or where two share
    /// a file and neither holds the other.
    pub fn of(
        graph: &Graph<'_, R>,
        units: impl IntoIterator<Item = (String, Vec<FileId<R>>)>,
    ) -> Result<Self, Tangled> {
        let mut by_name: BTreeMap<String, Vec<FileId<R>>> = BTreeMap::new();
        for (name, mut files) in units {
            files.sort_unstable();
            files.dedup();
            if by_name.contains_key(&name) {
                return Err(Tangled::SameName(name));
            }
            by_name.insert(name, files);
        }
        let (names, files): (Vec<String>, Vec<Vec<FileId<R>>>) = by_name.into_iter().unzip();
        let mut order: Vec<usize> = (0..names.len()).collect();
        order.sort_by_key(|&unit| std::cmp::Reverse(files.get(unit).map_or(0, Vec::len)));
        let mut holders: Vec<Vec<usize>> = vec![Vec::new(); graph.files().len()];
        for &unit in &order {
            for file in files.get(unit).into_iter().flatten() {
                if let Some(held) = holders.get_mut(place(*file)) {
                    held.push(unit);
                }
            }
        }
        let mut parents: Vec<Option<UnitId<R>>> = vec![None; names.len()];
        for (unit, parent) in parents.iter_mut().enumerate() {
            let mut first: Option<Option<usize>> = None;
            for file in files.get(unit).into_iter().flatten() {
                let held = holders.get(place(*file)).map_or(&[][..], Vec::as_slice);
                let at = held.iter().position(|other| *other == unit).unwrap_or(0);
                let above = at.checked_sub(1).and_then(|at| held.get(at)).copied();
                match first {
                    None => first = Some(above),
                    Some(seen) if seen == above => {}
                    Some(seen) => {
                        let other = seen.or(above).unwrap_or(unit);
                        return Err(overlap(&names, unit, other));
                    }
                }
            }
            *parent = first.flatten().map(id);
        }
        let smallest = holders
            .iter()
            .map(|held| held.last().copied().map(id))
            .collect();
        Ok(Self {
            names,
            files,
            parents,
            smallest,
        })
    }

    /// Returns the forest that `head`, a forest of another graph, gives
    /// this graph, `graph`: the same units, of the same names and nesting,
    /// each holding the files of `graph` that `paired` gives for its files,
    /// where it gives one, and the files of `graph` that `placed` gives for
    /// its name: those that no file of the other graph is paired with,
    /// placed by their paths (13.1 and 7.11 of `docs/spec/rules.md`).
    #[must_use]
    pub fn carried<H: Role>(
        head: &Forest<H>,
        graph: &Graph<'_, R>,
        paired: impl Fn(FileId<H>) -> Option<FileId<R>>,
        placed: impl Fn(&str) -> Vec<FileId<R>>,
    ) -> Self {
        let files: Vec<Vec<FileId<R>>> = head
            .files
            .iter()
            .zip(&head.names)
            .map(|(files, name)| {
                let mut carried: Vec<FileId<R>> =
                    files.iter().filter_map(|file| paired(*file)).collect();
                carried.extend(placed(name));
                carried.sort_unstable();
                carried.dedup();
                carried
            })
            .collect();
        let mut smallest: Vec<Option<UnitId<R>>> = vec![None; graph.files().len()];
        for (unit, files) in files.iter().enumerate() {
            for file in files {
                let Some(slot) = smallest.get_mut(place(*file)) else {
                    continue;
                };
                let inside = slot.is_none_or(|other| {
                    let other = usize::try_from(other.index()).unwrap_or(usize::MAX);
                    head.is_inside(unit, other)
                });
                if inside {
                    *slot = Some(id(unit));
                }
            }
        }
        Self {
            names: head.names.clone(),
            files,
            parents: head
                .parents
                .iter()
                .map(|parent| parent.map(|parent| UnitId::new(parent.index())))
                .collect(),
            smallest,
        }
    }

    /// Returns whether the unit at `unit` is `other` or lies inside it, by
    /// the parents of the forest.
    fn is_inside(&self, unit: usize, other: usize) -> bool {
        let mut at = Some(unit);
        while let Some(held) = at {
            if held == other {
                return true;
            }
            at = self
                .parents
                .get(held)
                .copied()
                .flatten()
                .and_then(|parent| usize::try_from(parent.index()).ok());
        }
        false
    }

    /// Returns the number of units.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.names.len()
    }

    /// Returns whether the forest holds no unit.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Returns the unit named `name`; none where the forest has none.
    pub(super) fn unit(&self, name: &str) -> Option<UnitId<R>> {
        let at = self.names.binary_search_by(|held| held.as_str().cmp(name));
        at.ok().map(id)
    }

    /// Returns the name of `unit`.
    pub(super) fn name(&self, unit: UnitId<R>) -> Option<&str> {
        self.names.get(place(unit)).map(String::as_str)
    }

    /// Returns the files of `unit`, in the order of their paths.
    pub(super) fn files(&self, unit: UnitId<R>) -> &[FileId<R>] {
        self.files.get(place(unit)).map_or(&[], Vec::as_slice)
    }

    /// Returns the smallest other unit that holds `unit`.
    pub(super) fn parent(&self, unit: UnitId<R>) -> Option<UnitId<R>> {
        self.parents.get(place(unit)).copied().flatten()
    }

    /// Returns the smallest unit that holds `file`.
    pub(super) fn smallest(&self, file: FileId<R>) -> Option<UnitId<R>> {
        self.smallest.get(place(file)).copied().flatten()
    }
}

/// Returns the overlap of the units at `one` and `other` of `names`, the
/// two names in their order.
fn overlap(names: &[String], one: usize, other: usize) -> Tangled {
    let (first, second) = (one.min(other), one.max(other));
    let name = |at: usize| names.get(at).cloned().unwrap_or_default();
    Tangled::Overlap(name(first), name(second))
}

/// Returns the id of the unit at `place`.
fn id<R: Role>(place: usize) -> UnitId<R> {
    UnitId::new(u32::try_from(place).unwrap_or(u32::MAX))
}

/// Returns the place of an id among its list.
fn place<I: crate::id::Id>(id: I) -> usize {
    usize::try_from(id.place()).unwrap_or(usize::MAX)
}
