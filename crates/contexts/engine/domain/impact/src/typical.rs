// SPDX-License-Identifier: MIT OR Apache-2.0
//! How many tests a typical change can affect: the last changes of a history that touch a source file, the test modules that each can affect and those that load one of its files as soon as they load, each count of all of them by one closure, their quartiles and their sum; and the same, asked again without what a cut takes (section 13 of `docs/spec/profile.md`).

use std::ops::ControlFlow;

use graph::{Certainty, Cut, Followed, Graph, Head, Kind, Point, Set};

use crate::change::tests;
use crate::taken::taken;

#[cfg(test)]
mod tests;

/// How many changes are read at most: the last that touch a source file (13.1).
pub const CHANGES: usize = 60;

/// How many changes are needed before a typical one is said (13.5).
pub const NEEDED: usize = 10;

/// How many commits are read at most, so that no history makes a profile slow, however few of its commits touch a source file (13.6).
pub const COMMITS: usize = 1_000;

/// The edges by which a change can affect a test: certain ones, followed up to `loaded`, so that a change could affect at least the tests counted (13.3).
const AFFECTED: (Certainty, Point) = (Certainty::Certain, Point::Loaded);

/// The edges by which a test loads a change's file as soon as it loads: certain ones, followed up to `at-import` (13.3).
const AT_IMPORT: (Certainty, Point) = (Certainty::Certain, Point::AtImport);

/// What a profile says of a typical change (section 13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Typical {
    /// How many changes were read.
    pub changes: u64,
    /// How many test modules the head holds.
    pub tests: u64,
    /// How many tests the changes can affect, and how many of them as soon as they load, or why that is not known.
    pub affect: Result<Affected, Unknown>,
}

/// The quartiles and the sum of the two counts of the changes, each of its own counts (13.3, 13.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Affected {
    /// Of how many tests each change can affect.
    pub loaded: Quartiles,
    /// Of how many of them load one of its files as soon as they load.
    pub at_import: Quartiles,
}

/// The quartiles of how many tests each change can affect, each one change's own count, and the sum of every change's count (13.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quartiles {
    /// The count at a quarter of the changes, from the least.
    pub lower: u64,
    /// The count at half of them: of an even number of changes, the lower of the two in the middle.
    pub median: u64,
    /// The count at three quarters of them.
    pub upper: u64,
    /// The counts of all of them, added: their average, once divided by how many changes were read.
    pub sum: u64,
}

/// Why a typical change is not known (13.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unknown {
    /// The head holds no test module.
    NoTests,
    /// The history cannot be read further here, before [`NEEDED`] changes.
    Cut,
    /// Fewer than [`NEEDED`] changes were found.
    Few,
}

/// The changes of a history read back from its head, commit by commit, on the graph of the head.
#[derive(Debug)]
pub struct Changes<'h, 'g> {
    /// The graph of the head.
    head: &'h Graph<'g, Head>,
    /// The files of each change kept that the head holds, in the order read.
    kept: Vec<Set<Head>>,
    /// How many commits were read.
    read: usize,
    /// Whether the history was cut before the reading broke.
    cut: bool,
}

impl<'h, 'g> Changes<'h, 'g> {
    /// Returns no change read yet, on the graph of `head`.
    #[must_use]
    pub const fn new(head: &'h Graph<'g, Head>) -> Self {
        Self {
            head,
            kept: Vec::new(),
            read: 0,
            cut: false,
        }
    }

    /// Marks the history as cut here, before the reading broke: it cannot be read further.
    pub const fn cut(&mut self) {
        self.cut = true;
    }

    /// Reads the next commit back, by the paths of the files that it added or whose bytes it changed: a change, where the head holds one of them as a source file. Breaks once [`CHANGES`] are kept or [`COMMITS`] commits read.
    pub fn read(&mut self, paths: &[String]) -> ControlFlow<()> {
        let held = paths.iter().filter_map(|path| self.head.file(path));
        let files: Vec<_> = held.collect();
        if files
            .iter()
            .any(|file| self.head.kind(*file) == Some(Kind::Source))
        {
            self.kept.push(Set::of_files(files, []));
        }
        self.read = self.read.saturating_add(1);
        if self.kept.len() < CHANGES && self.read < COMMITS {
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(())
        }
    }

    /// Returns, for each change, in the order read, how many test modules of the head reach one of its files on the graph of `certainty`, followed up to `point` and of every mechanism, without the edges that `cut` holds, a test that is one of its files among them. One closure answers every change.
    #[must_use]
    pub fn affected(&self, (certainty, point): (Certainty, Point), cut: &Cut<Head>) -> Vec<u64> {
        let followed = Followed::up_to(point);
        let view = self.head.view(certainty, &followed).without(cut);
        let closure = view.closure(&self.kept);
        let mut affected = vec![0_u64; self.kept.len()];
        for (test, _) in tests(self.head) {
            for column in closure.reached(test) {
                if let Some(count) = affected.get_mut(column) {
                    *count += 1;
                }
            }
        }
        affected
    }

    /// Returns what a profile says of a typical change: why it is not known, where the head holds no test module, or fewer than [`NEEDED`] changes were read, the history cut or not; and the quartiles and the sum of both counts otherwise.
    #[must_use]
    pub fn typical(&self) -> Typical {
        let none = Cut::of([]);
        self.told([&none, &none])
    }

    /// Returns what a profile says of a typical change, as [`Changes::typical`] does, once no file of `from` loads a file of `to` by its name: the same changes and the same tests, each count asked again without what [`taken`] takes at its own point (13.8, 13.9).
    #[must_use]
    pub fn assumed(&self, from: &Set<Head>, to: &Set<Head>) -> Typical {
        let loaded = taken(self.head, from, to, AFFECTED.1);
        let at_import = taken(self.head, from, to, AT_IMPORT.1);
        self.told([&loaded, &at_import])
    }

    /// Returns what [`Changes::typical`] says, the first count without the edges of the first of `cuts` and the second without those of the second.
    fn told(&self, [loaded, at_import]: [&Cut<Head>; 2]) -> Typical {
        let count = |many: usize| u64::try_from(many).unwrap_or(u64::MAX);
        let tests = count(tests(self.head).count());
        let affect = match (tests, self.kept.len() < NEEDED, self.cut) {
            (0, _, _) => Err(Unknown::NoTests),
            (_, true, true) => Err(Unknown::Cut),
            (_, true, false) => Err(Unknown::Few),
            (_, false, _) => Ok(Affected {
                loaded: quartiles(self.affected(AFFECTED, loaded)),
                at_import: quartiles(self.affected(AT_IMPORT, at_import)),
            }),
        };
        Typical {
            changes: count(self.kept.len()),
            tests,
            affect,
        }
    }
}

/// Returns the quartiles of `counts`: of the counts in their order, each the one at the rank of its quarter of them, rounded up; `0` for each, of no count; and their sum.
fn quartiles(mut counts: Vec<u64>) -> Quartiles {
    counts.sort_unstable();
    let sum = counts
        .iter()
        .fold(0_u64, |sum, count| sum.saturating_add(*count));
    let at = |quarter: usize| {
        let rank = quarter.saturating_mul(counts.len()).div_ceil(4);
        counts.get(rank.saturating_sub(1)).copied().unwrap_or(0)
    };
    Quartiles {
        lower: at(1),
        median: at(2),
        upper: at(3),
        sum,
    }
}
