// SPDX-License-Identifier: MIT OR Apache-2.0
//! One way in which the orders of a group take a prefix of a dotted name, and the ways that are alike made one (2.54 of `docs/spec/graph.md`).

use std::collections::BTreeMap;
use std::sync::Arc;

use super::super::lookup::{Path, Stands};
#[cfg(test)]
use super::super::order::counted;
use super::super::order::{Group, Orders};

mod every;

pub(in crate::link) use every::Every;

/// One way in which the orders of a group take a prefix of a dotted name
/// (2.54): what the last part taken is, where the next is looked up, and
/// what was met on the way.
#[derive(Clone, Debug)]
pub(in crate::link) struct Way {
    /// Where the part after the last one taken is looked up: where a part
    /// gave nothing, where that part was looked up.
    pub(in crate::link) path: Path,
    /// What the last part taken is; none before any is taken.
    pub(in crate::link) part: Option<Stands>,
    /// How many parts were taken, where the part after them gave
    /// nothing; none while every part gives something.
    pub(in crate::link) lacks: Option<usize>,
    /// Whether every part taken is a namespace package, so that a folder
    /// outside the codebase may hold a part that the last one lacks
    /// (2.26, 2.55).
    pub(in crate::link) open: bool,
    /// Whether the name passes through a namespace package of which
    /// several roots hold an `__init__.py`, which several projects give
    /// (2.59).
    pub(in crate::link) passes: bool,
    /// The files that every order of the way loads, in their order: one
    /// for each prefix that gives a file on every order, so that a file
    /// that two prefixes give stands twice. Read only through
    /// [`Every::files`], which a test counts.
    pub(in crate::link) every: Every,
    /// The files that some of its orders load and others do not, or
    /// load for one prefix more than the others.
    pub(in crate::link) some: Arc<[usize]>,
    /// The orders of the way: what each assumes.
    pub(in crate::link) group: Group,
}

/// What tells two ways of one prefix apart: all but the files met and
/// the orders.
type Alike = (Option<usize>, Path, Option<Stands>, (bool, bool));

impl Way {
    /// Returns the file that the last part taken is, where it is one:
    /// also where the part after it gave nothing.
    pub(in crate::link) fn file(&self) -> Option<usize> {
        self.part.and_then(Stands::file)
    }

    /// Returns the file that the last part taken is, where the name gives
    /// one on this way: none where a part gave nothing.
    pub(in crate::link) fn gives(&self) -> Option<usize> {
        self.file().filter(|_| self.lacks.is_none())
    }

    /// Returns whether every order of the way loads `file`.
    pub(in crate::link) fn loads(&self, file: usize) -> bool {
        self.every.files().binary_search(&file).is_ok()
    }

    /// Returns whether every order of the way loads `file` before the
    /// last part of the name: for a part other than the one that the
    /// whole name gives.
    pub(in crate::link) fn loads_before_the_last(&self, file: usize) -> bool {
        let given = usize::from(self.gives() == Some(file));
        let times = self.every.files().iter().filter(|loaded| **loaded == file);
        times.count() > given
    }

    /// Returns what tells this way from another of its prefix.
    fn alike(&self) -> Alike {
        let known = (self.open, self.passes);
        let path = self.path.clone();
        (self.lacks, path, self.part, known)
    }

    /// Returns this way with the part that `stands` taken on the orders
    /// of `group`, the next looked up in `path`.
    pub(super) fn taking(&self, stands: Stands, path: Path, group: Group) -> Self {
        let file = stands.file();
        let mut every = self.every.files().to_vec();
        every.extend(file);
        every.sort_unstable();
        Self {
            path,
            part: Some(stands),
            lacks: None,
            open: self.open && stands.namespace(),
            passes: self.passes,
            every: every.into(),
            some: Arc::clone(&self.some),
            group,
        }
    }
}

/// How the ways that are made one met one file.
#[derive(Clone, Copy, Debug, Default)]
struct Met {
    /// How many of them every order of which loads it.
    ways: usize,
    /// The fewest times that one of those loads it; none before one is
    /// found.
    least: Option<usize>,
    /// The most times that one of those loads it.
    most: usize,
    /// Whether some orders of one of them load it, or load it once more.
    some: bool,
}

/// Returns the files that each of `ways` loads on every order, each as
/// many times as the fewest of them, and those that some of them load,
/// or load once more, each once: both in their order, by one visit of
/// each file that each way met.
fn files_met(ways: &[Way]) -> (Vec<usize>, Vec<usize>) {
    let mut files: BTreeMap<usize, Met> = BTreeMap::new();
    for way in ways {
        for loads in way.every.files().chunk_by(|one, next| one == next) {
            #[cfg(test)]
            counted::visit(loads.len());
            let Some(file) = loads.first() else {
                continue;
            };
            let met = files.entry(*file).or_default();
            met.ways += 1;
            let least = met.least.unwrap_or(loads.len());
            met.least = Some(least.min(loads.len()));
            met.most = met.most.max(loads.len());
        }
        for file in way.some.iter() {
            #[cfg(test)]
            counted::visit(1);
            files.entry(*file).or_default().some = true;
        }
    }
    let (mut every, mut some) = (Vec::new(), Vec::new());
    for (file, met) in files {
        let each = met.ways == ways.len();
        let least = met.least.filter(|_| each).unwrap_or_default();
        every.extend(std::iter::repeat_n(file, least));
        some.extend((met.some || met.most > least).then_some(file));
    }
    (every, some)
}

/// Returns the ways of `ways` that are alike as one way each: with the
/// files that each of them loads on every order, each as many times as
/// the fewest of them, those that some of them load, or load once more,
/// and the orders of them all.
pub(super) fn merged(ways: Vec<Way>, orders: &mut Orders) -> Vec<Way> {
    if ways.len() < 2 {
        return ways;
    }
    let mut alike: BTreeMap<Alike, Vec<Way>> = BTreeMap::new();
    for way in ways {
        alike.entry(way.alike()).or_default().push(way);
    }
    let one = |same: Vec<Way>| {
        let mut ways = same.iter();
        let first = ways.next()?;
        if same.len() == 1 {
            return Some(first.clone());
        }
        let (every, some) = files_met(&same);
        let groups: Vec<Group> = same.iter().map(|way| way.group).collect();
        Some(Way {
            every: every.into(),
            some: some.into(),
            group: orders.union(&groups),
            ..first.clone()
        })
    };
    alike.into_values().filter_map(one).collect()
}

#[cfg(test)]
mod tests;
