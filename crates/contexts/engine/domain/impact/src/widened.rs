// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that may load any file and hold tests owed for that alone, and how many of those tests are left once the first of the files are settled (3.8 of `docs/spec/impact.md`).

use std::cmp::Reverse;
use std::collections::BTreeMap;

use graph::{Base, Certainty, Closure, Edge, FileId, Set, View};

use crate::change::Change;
use crate::owed::{Reason, Start};
use crate::seen::Seen;
use crate::selection::Selection;
use crate::walk::followed;

/// How many bits a word of a row holds.
const WORD: usize = 64;

/// The tests that a change owes only for files that may load any file, and
/// those files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Widened {
    /// How many tests are owed so.
    pub tests: usize,
    /// The files, the one that the most of those tests reach first, then by
    /// path.
    pub files: Vec<Widening>,
    /// How many of `files`, from the first, are to be settled before the
    /// count of those tests falls the furthest at once: the fewest of
    /// several such.
    pub falls: usize,
}

/// A file that may load any file and that a test owed for such files alone
/// reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Widening {
    /// The path of the file.
    pub path: String,
    /// How many of the tests owed for such files alone reach it.
    pub tests: usize,
    /// How many of those tests reach a file that comes after it: how many
    /// stay owed so once it and each file before it are settled.
    pub left: usize,
}

impl Selection {
    /// Returns the tests of this selection that are owed only for files that
    /// may load any file, their chains ending at one, with each such file
    /// that one of them reaches; none where no test is. `changes` are those
    /// that the selection was made of, and a test reaches a file here as
    /// their walks reach it, by the graph's edges and by those that a
    /// recording shows.
    ///
    /// The first change says what such a test reaches against every base: a
    /// test that is owed for a load alone reaches no start against any, so
    /// each file on its way is held by the head and by each base with the
    /// same edges.
    ///
    /// A test that reaches several of the files is held by each of them, so
    /// settling one frees the tests alone that reach no other:
    /// [`Widening::left`] counts them, file by file.
    #[must_use]
    pub fn widened(&self, changes: &[Change<'_, '_, '_>]) -> Option<Widened> {
        let held: Vec<&str> = self
            .tests
            .iter()
            .filter(|test| match &test.reason {
                Reason::Reached { start, .. } | Reason::Recorded { start, .. } => {
                    matches!(start, Start::LoadsAny(_))
                }
                Reason::Changed | Reason::Unrecorded | Reason::Stage { .. } => false,
            })
            .map(|test| test.path.as_str())
            .collect();
        let change = changes.first().filter(|_| !held.is_empty())?;
        let base = change.base();
        let columns: Vec<FileId<Base>> = change.loads_any.iter().copied().collect();
        let reached = Reached::of(change, &columns);
        let holding: Vec<Vec<usize>> = held
            .iter()
            .map(|path| {
                let file = base.file(path);
                file.map_or_else(Vec::new, |file| set(reached.row(file)).collect())
            })
            .collect();
        let paths = columns.iter().map(|file| base.path(*file));
        Some(ordered(
            &paths.map(Option::unwrap_or_default).collect::<Vec<_>>(),
            &holding,
        ))
    }
}

/// Returns the files at `paths` that one test or more reaches, `holding` the
/// places in `paths` of those that each test reaches: in the order of how
/// many tests do, and of their paths, each with how many tests reach one that
/// comes after it, and where that count falls the furthest.
fn ordered(paths: &[&str], holding: &[Vec<usize>]) -> Widened {
    let mut tests = vec![0_usize; paths.len()];
    for place in holding.iter().flatten() {
        if let Some(count) = tests.get_mut(*place) {
            *count += 1;
        }
    }
    let counted = paths.iter().copied().zip(tests).enumerate();
    let mut files: Vec<(usize, (&str, usize))> =
        counted.filter(|(_, (_, tests))| *tests > 0).collect();
    files.sort_by_key(|(_, (path, tests))| (Reverse(*tests), *path));
    let rank: BTreeMap<usize, usize> = files
        .iter()
        .enumerate()
        .map(|(rank, (place, _))| (*place, rank))
        .collect();
    // Settling a file frees each test that it is the last to hold.
    let mut freed = vec![0_usize; files.len()];
    for places in holding {
        let last = places.iter().filter_map(|place| rank.get(place)).max();
        if let Some(count) = last.and_then(|last| freed.get_mut(*last)) {
            *count += 1;
        }
    }
    // Of several that free as many, the first is the greatest reversed.
    let furthest = freed
        .iter()
        .zip(1..)
        .max_by_key(|(freed, settled)| (**freed, Reverse(*settled)));
    let falls = furthest.map_or(0, |(_, settled)| settled);
    let mut left = holding.len();
    let files = files.into_iter().zip(freed).map(|((_, file), freed)| {
        left = left.saturating_sub(freed);
        Widening {
            path: file.0.to_owned(),
            tests: file.1,
            left,
        }
    });
    Widened {
        tests: holding.len(),
        files: files.collect(),
        falls,
    }
}

/// Returns the place of each bit that `row` sets.
fn set(row: &[u64]) -> impl Iterator<Item = usize> + '_ {
    row.iter().enumerate().flat_map(|(at, word)| {
        (0..WORD)
            .filter(move |bit| word & (1 << bit) != 0)
            .map(move |bit| at * WORD + bit)
    })
}

/// Which files that may load any file each file of a base reaches: by the
/// graph's edges, as its closure says, and by the edges that a recording
/// shows, whose files' rows stand beside it.
struct Reached {
    /// What each file reaches by the graph's edges alone.
    closure: Closure<Base>,
    /// The row of each file that a recording's edge gives more.
    more: BTreeMap<FileId<Base>, Vec<u64>>,
}

impl Reached {
    /// Returns which of `columns` each file of the base of `change` reaches.
    fn of(change: &Change<'_, '_, '_>, columns: &[FileId<Base>]) -> Self {
        let base = change.base();
        let followed = followed();
        let view = base.view(Certainty::Possible, &followed);
        let sets: Vec<Set<Base>> = columns
            .iter()
            .map(|file| Set::of_files([*file], []))
            .collect();
        let mut reached = Self {
            closure: view.closure(&sets),
            more: BTreeMap::new(),
        };
        if let Some(seen) = &change.seen {
            reached.joined(&view, seen);
        }
        reached
    }

    /// Returns the row of `file`: a bit for each column that it reaches.
    fn row(&self, file: FileId<Base>) -> &[u64] {
        let more = self.more.get(&file).map(Vec::as_slice);
        more.unwrap_or_else(|| self.closure.row(file))
    }

    /// Joins the edges of `seen`: each file that made a use reaches what the
    /// file used reaches, and so does each file that reaches it, back over
    /// the edges of `view` and of `seen` alike, until no row grows.
    fn joined(&mut self, view: &View<'_, Base>, seen: &Seen) {
        let mut waiting: Vec<FileId<Base>> = seen.into.keys().copied().collect();
        while let Some(to) = waiting.pop() {
            let row = self.row(to).to_vec();
            if row.iter().all(|word| *word == 0) {
                continue;
            }
            let users = seen.into.get(&to).into_iter().flatten();
            let users = users.flat_map(|by| seen.files_of(by)).copied();
            let edges = view.edges_to(to).map(|edge: Edge<Base>| edge.from);
            for from in edges.chain(users) {
                if self.grows(from, &row) {
                    waiting.push(from);
                }
            }
        }
    }

    /// Adds each bit of `row` to the row of `file`, and returns whether one
    /// was new to it.
    fn grows(&mut self, file: FileId<Base>, row: &[u64]) -> bool {
        let held = self.row(file);
        let lacks = |(at, word): (usize, &u64)| word & !held.get(at).copied().unwrap_or(0) != 0;
        if !row.iter().enumerate().any(lacks) {
            return false;
        }
        let words = held.len().max(row.len());
        let joined = (0..words).map(|at| {
            let word = |row: &[u64]| row.get(at).copied().unwrap_or(0);
            word(held) | word(row)
        });
        let joined = joined.collect();
        self.more.insert(file, joined);
        true
    }
}
