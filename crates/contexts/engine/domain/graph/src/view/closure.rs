// SPDX-License-Identifier: MIT OR Apache-2.0
//! The closure of a view on some sets given, its columns: for each component, the columns that a file of it reaches, as bits.
//!
//! The components are taken sinks first, so that each one's columns are
//! its own files' and those of the components that it steps to, every one
//! of which is done. A target set is read as a node: the columns of the
//! components of its files are joined once for each target set and kept,
//! save where the target set stands inside the component being done,
//! where they are joined once for that component. So the work grows with
//! the edge rows and the target sets' files, times the columns' words, and
//! never with the files times the files.

use super::condensed::Condensed;
use super::edges::View;
use crate::algo::{Node, Ways};
use crate::graph::Onward;
use crate::id::{ExternalId, FileId, Role};
use crate::select::Set;
use crate::snapshot::{Target, place};

/// How many columns one word holds.
const WORD: usize = u64::BITS as usize;

/// The closure of a view on some sets of files and external packages,
/// its columns: for each file, whether it reaches a node of each column
/// by the edges that the view follows, where every file reaches itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closure<R: Role> {
    /// The view's components, numbered sinks first.
    condensed: Condensed<R>,
    /// How many columns there are.
    columns: usize,
    /// How many words a component's columns take.
    words: usize,
    /// The columns of each component, `words` words each, by its number.
    bits: Vec<u64>,
}

impl<R: Role> Closure<R> {
    /// Returns the view's components, numbered sinks first.
    #[must_use]
    pub const fn condensed(&self) -> &Condensed<R> {
        &self.condensed
    }

    /// Returns how many columns there are.
    #[must_use]
    pub const fn columns(&self) -> usize {
        self.columns
    }

    /// Returns the words of the columns that `file` reaches a file or an
    /// external package of, column `c` the bit `c % 64` of the word
    /// `c / 64`; none where the graph holds no such file.
    #[must_use]
    pub fn row(&self, file: FileId<R>) -> &[u64] {
        self.condensed.of(file).map_or(&[][..], |number| {
            let start = number * self.words;
            self.bits.get(start..start + self.words).unwrap_or_default()
        })
    }

    /// Returns the columns that `file` reaches a file or an external
    /// package of, in their order; none where the graph holds no such
    /// file.
    pub fn reached(&self, file: FileId<R>) -> impl Iterator<Item = usize> + use<'_, R> {
        let row = self.row(file);
        row.iter().enumerate().flat_map(|(at, word)| {
            std::iter::successors(Some(*word).filter(|bits| *bits != 0), |left| {
                Some(left & (left - 1)).filter(|left| *left != 0)
            })
            .map(move |left| at * WORD + place(left.trailing_zeros()))
        })
    }

    /// Returns whether `file` reaches a file or an external package of
    /// the column at `column`; not where the graph holds no such file or
    /// there is no such column.
    #[must_use]
    pub fn reaches(&self, file: FileId<R>, column: usize) -> bool {
        if column >= self.columns {
            return false;
        }
        self.condensed.of(file).is_some_and(|number| {
            let at = number * self.words + column / WORD;
            self.bits
                .get(at)
                .is_some_and(|word| word & (1 << (column % WORD)) != 0)
        })
    }
}

/// The columns that each file and each external package stands in,
/// gathered so that each is read in one run.
pub(super) struct Own {
    /// Where the columns of each file start in `columns`, and where the
    /// last one's end.
    file_starts: Vec<usize>,
    /// Where the columns of each external package start, likewise.
    package_starts: Vec<usize>,
    /// The columns, by their file, then by their external package.
    columns: Vec<u32>,
}

impl Own {
    /// Returns the columns that each file and each external package of
    /// `view`'s graph stands in, of `columns`.
    pub(super) fn of<R: Role>(view: &View<'_, R>, columns: &[Set<R>]) -> Self {
        let graph = view.graph();
        let mut files: Vec<(u32, u32)> = Vec::new();
        let mut packages: Vec<(u32, u32)> = Vec::new();
        for (column, set) in (0_u32..).zip(columns) {
            files.extend(set.files(&graph).map(|file| (file.index(), column)));
            packages.extend(set.externals().map(|package| (package.index(), column)));
        }
        Self::gathered(view, files, packages)
    }

    /// Returns the columns of `view`'s graph that each of `nodes` stands
    /// in alone, a column for each, in their order.
    fn each<R: Role>(view: &View<'_, R>, nodes: &[Node<R>]) -> Self {
        let mut files: Vec<(u32, u32)> = Vec::new();
        let mut packages: Vec<(u32, u32)> = Vec::new();
        for (column, node) in (0_u32..).zip(nodes) {
            match node {
                Node::File(file) => files.push((file.index(), column)),
                Node::External(package) => packages.push((package.index(), column)),
            }
        }
        Self::gathered(view, files, packages)
    }

    /// Returns the columns of `files` and of `packages`, each a place of
    /// `view`'s graph and a column, gathered by their places.
    fn gathered<R: Role>(
        view: &View<'_, R>,
        mut files: Vec<(u32, u32)>,
        mut packages: Vec<(u32, u32)>,
    ) -> Self {
        let graph = view.graph();
        let file_starts = starts(&mut files, graph.files().len());
        let package_starts = starts(&mut packages, graph.externals().len());
        let columns = files
            .into_iter()
            .chain(packages)
            .map(|(_, column)| column)
            .collect();
        Self {
            file_starts,
            package_starts,
            columns,
        }
    }

    /// Returns the columns of `file`.
    fn file(&self, file: FileId<impl Role>) -> &[u32] {
        self.run(&self.file_starts, place(file.index()), 0)
    }

    /// Returns the columns of `package`.
    fn package(&self, package: ExternalId<impl Role>) -> &[u32] {
        let after = self.file_starts.last().copied().unwrap_or_default();
        self.run(&self.package_starts, place(package.index()), after)
    }

    /// Returns the run at `at` of `starts`, which counts from `after`.
    fn run(&self, starts: &[usize], at: usize, after: usize) -> &[u32] {
        let start = starts.get(at).copied().unwrap_or_default() + after;
        let end = starts.get(at + 1).copied().unwrap_or_default() + after;
        self.columns.get(start..end).unwrap_or_default()
    }
}

/// Sorts `pairs`, each a place and a column, by their place, and returns
/// where each of `count` places' columns start among them, and where the
/// last one's end.
fn starts(pairs: &mut [(u32, u32)], count: usize) -> Vec<usize> {
    pairs.sort_unstable();
    let mut starts = Vec::with_capacity(count + 1);
    let mut at = 0;
    for held in 0..count {
        starts.push(at);
        at += pairs
            .get(at..)
            .unwrap_or_default()
            .iter()
            .take_while(|(index, _)| place(*index) == held)
            .count();
    }
    starts.push(at);
    starts
}

/// Sets the bit of each column of `columns` in `row`.
fn mark(row: &mut [u64], columns: &[u32]) {
    for column in columns {
        let column = place(*column);
        if let Some(word) = row.get_mut(column / WORD) {
            *word |= 1 << (column % WORD);
        }
    }
}

/// Joins `more` into `row`.
fn join(row: &mut [u64], more: &[u64]) {
    for (word, other) in row.iter_mut().zip(more) {
        *word |= other;
    }
}

/// The work of one closure: the view, the columns that each node stands
/// in, the rows done, and each target set's columns where they are kept.
struct Work<'w, 'bytes, R: Role> {
    /// The edges followed, into external packages too.
    ways: Ways<'bytes, R>,
    /// The graph's edge rows, read onward.
    rows: Onward<'bytes, R>,
    /// The components.
    condensed: &'w Condensed<R>,
    /// The columns that each node stands in.
    own: Own,
    /// How many words a row takes.
    words: usize,
    /// The rows of the components, by their number; those done so far.
    bits: Vec<u64>,
    /// For each target set, where its row stands in `kept`, from 1; 0 for
    /// none kept.
    kept_at: Vec<usize>,
    /// The rows of the target sets kept.
    kept: Vec<u64>,
    /// For each target set, the number of the component, from 1, that
    /// has joined it as one of its own; 0 for none.
    joined_by: Vec<usize>,
    /// A row to work in.
    scratch: Vec<u64>,
}

impl<R: Role> Work<'_, '_, R> {
    /// Returns the row of the component numbered `number`, done.
    fn row(&self, number: usize) -> &[u64] {
        let start = number * self.words;
        self.bits.get(start..start + self.words).unwrap_or_default()
    }

    /// Joins into `row` what the component numbered `number` reaches by
    /// `file`'s edges: its own columns, those of the external packages
    /// that it has a followed edge into, and the rows of what each followed
    /// edge row goes to, a file of another component or a target set.
    fn step(&mut self, row: &mut [u64], number: usize, file: FileId<R>) {
        mark(row, self.own.file(file));
        for package in self.ways.out_of(file) {
            mark(row, self.own.package(package));
        }
        if !self.ways.view.holds(file) {
            return;
        }
        let cut = self.ways.view.cuts_from(file);
        for (manner, target) in self.rows.rows(file) {
            if !self.ways.view.reads_manner(manner) {
                continue;
            }
            match target {
                Target::File(to) => {
                    let to = FileId::new(u32::try_from(to).unwrap_or(u32::MAX));
                    self.onto(row, number, (file, to));
                }
                // A file with a cut edge joins the rows of its target sets'
                // files one by one, each that the cut leaves.
                Target::Set(set) if cut => {
                    for to in self.rows.files(set) {
                        self.onto(row, number, (file, to));
                    }
                }
                Target::Set(set) => self.through(row, number, set),
            }
        }
    }

    /// Joins into `row`, of the component numbered `number`, the row of the
    /// component of `to`, where the view follows an edge from `file` to it
    /// and it is of another component.
    fn onto(&self, row: &mut [u64], number: usize, (file, to): (FileId<R>, FileId<R>)) {
        let view = &self.ways.view;
        let other = self.condensed.of(to).filter(|other| *other != number);
        if let Some(other) = other.filter(|_| view.holds(to) && !view.cuts(file, to)) {
            join(row, self.row(other));
        }
    }

    /// Joins into `row`, of the component numbered `number`, the rows of
    /// the components of the files of the target set `set` that the view
    /// holds: its row kept, where it is; else joined from its files, and
    /// kept where none of them is of that component, and joined once for
    /// that component where one is.
    fn through(&mut self, row: &mut [u64], number: usize, set: usize) {
        if let Some(at) = self.kept_at.get(set).and_then(|at| at.checked_sub(1)) {
            let start = at * self.words;
            join(
                row,
                self.kept.get(start..start + self.words).unwrap_or_default(),
            );
            return;
        }
        if self.joined_by.get(set) == Some(&(number + 1)) {
            return;
        }
        let mut scratch = std::mem::take(&mut self.scratch);
        scratch.fill(0);
        let mut inside = false;
        for to in self.rows.files(set) {
            if !self.ways.view.holds(to) {
                continue;
            }
            match self.condensed.of(to) {
                Some(other) if other == number => inside = true,
                Some(other) => join(&mut scratch, self.row(other)),
                None => {}
            }
        }
        join(row, &scratch);
        if inside {
            if let Some(joined) = self.joined_by.get_mut(set) {
                *joined = number + 1;
            }
        } else if let Some(at) = self.kept_at.get_mut(set) {
            self.kept.extend_from_slice(&scratch);
            *at = self.kept.len() / self.words.max(1);
        }
        self.scratch = scratch;
    }
}

impl<R: Role> View<'_, R> {
    /// Returns the closure of the view on `columns`: for each file, whether
    /// it reaches a file or an external package of each set of `columns`
    /// by the edges that the view follows, and the edges into external
    /// packages from the files that it holds where it follows those; a
    /// set of units stands for its files.
    ///
    /// Its components are walked once, sinks first, so its work grows with
    /// the edge rows and the target sets' files of the graph times the
    /// columns' words, and its size with the components times the columns.
    #[must_use]
    pub fn closure(&self, columns: &[Set<R>]) -> Closure<R> {
        self.closed(self.condensed(), Own::of(self, columns), columns.len())
    }

    /// Returns the closure of the view on each of `nodes` alone, a column
    /// for each, in their order: for each file, the nodes that it reaches,
    /// as [`View::closure`] gives them of a set of each node, with no set
    /// made.
    #[must_use]
    pub fn closure_on(&self, nodes: &[Node<R>]) -> Closure<R> {
        self.closed(self.condensed(), Own::each(self, nodes), nodes.len())
    }

    /// Returns the closure of the view, whose components are `condensed`,
    /// on `count` columns, in which each node stands as `own` says.
    pub(super) fn closed(&self, condensed: Condensed<R>, own: Own, count: usize) -> Closure<R> {
        let words = count.div_ceil(WORD);
        let sets = self.graph().target_set_count();
        let mut work = Work {
            ways: Ways::of(self.clone()),
            rows: self.graph().onward(),
            condensed: &condensed,
            own,
            words,
            bits: Vec::with_capacity(condensed.len() * words),
            kept_at: vec![0; sets],
            kept: Vec::new(),
            joined_by: vec![0; sets],
            scratch: vec![0; words],
        };
        let mut row = vec![0; words];
        for number in 0..condensed.len() {
            row.fill(0);
            for file in condensed.files(number) {
                work.step(&mut row, number, *file);
            }
            work.bits.extend_from_slice(&row);
        }
        let bits = work.bits;
        Closure {
            condensed,
            columns: count,
            words,
            bits,
        }
    }
}
