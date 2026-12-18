// SPDX-License-Identifier: MIT OR Apache-2.0
//! The components of a view numbered sinks first: an edge between two components goes to the smaller number, so that a pass from the first number to the last meets every component after those that it reaches.
//!
//! One walk finds them, over the files and the target sets as the nodes
//! of one graph: a file steps to each file that an edge row into one file
//! goes to and to each target set that a row goes to, and a target set to
//! each of its files. Each node's steps are read once, so the work grows
//! with the files, the edge rows and the target sets' files, and not with
//! the edges, which on a graph whose files share their targets are many
//! more.

use super::edges::View;
use super::joined::Joins;
use crate::graph::Onward;
use crate::id::{FileId, Role};
use crate::snapshot::{Target, place};

/// The components of a view, numbered sinks first: every edge that the
/// view follows goes from a file to a file of the same component or of a
/// smaller number.
///
/// The components are those of [`View::components`]: every file is in
/// one, and a file that no other both reaches and is reached by is one
/// alone. Their numbers are an order in which each comes after those that
/// it reaches, which the edges' order may choose among; the files of each
/// stand in the order of their paths. What is read from the numbers as an
/// order, and not as sets, depends on the order of the edges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condensed<R: Role> {
    /// For each file, in the order of the paths, its component's number.
    of: Vec<u32>,
    /// Where each component's files start in `files`, and where the last
    /// one's end.
    starts: Vec<usize>,
    /// The files, by their component's number and then in their own order.
    files: Vec<FileId<R>>,
}

impl<R: Role> Condensed<R> {
    /// Returns how many components there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.starts.len().saturating_sub(1)
    }

    /// Returns whether there is no component: the graph holds no file.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the number of the component of `file`; none where the
    /// graph holds no such file.
    #[must_use]
    pub fn of(&self, file: FileId<R>) -> Option<usize> {
        self.of
            .get(place(file.index()))
            .map(|number| place(*number))
    }

    /// Returns how many files the graph holds, each in one component.
    pub(crate) fn files_held(&self) -> usize {
        self.of.len()
    }

    /// Returns the files of the component numbered `number`, in the order
    /// of their paths; none past the last number.
    #[must_use]
    pub fn files(&self, number: usize) -> &[FileId<R>] {
        let start = self.starts.get(number).copied().unwrap_or_default();
        let end = self.starts.get(number + 1).copied().unwrap_or_default();
        self.files.get(start..end).unwrap_or_default()
    }

    /// Returns each component's files in the order of their paths, the
    /// components in the order of their numbers.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &[FileId<R>]> {
        (0..self.len()).map(|number| self.files(number))
    }

    /// Returns the numbers of the components where `raw` gives each file
    /// its number, and each one's files gathered in their order.
    fn gathered(raw: Vec<u32>, count: usize) -> Self {
        let mut starts = vec![0; count + 1];
        for number in &raw {
            if let Some(size) = starts.get_mut(place(*number) + 1) {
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
        let mut files = vec![FileId::new(0); raw.len()];
        for (index, number) in (0_u32..).zip(&raw) {
            let Some(slot) = next.get_mut(place(*number)) else {
                continue;
            };
            if let Some(held) = files.get_mut(*slot) {
                *held = FileId::new(index);
            }
            *slot += 1;
        }
        Self {
            of: raw,
            starts,
            files,
        }
    }
}

/// A node of the walk: a file, by its index, a target set, by its index
/// after every file's, or a set joined, by its place after every target
/// set's.
type Step = u32;

/// What the walk keeps of a node on its way: the node, and where its
/// steps stand in the steps read.
#[derive(Clone, Copy)]
struct Frame {
    /// The node.
    node: Step,
    /// Where its steps start among the steps read.
    start: usize,
    /// The next of its steps to take.
    next: usize,
    /// Where its steps end.
    end: usize,
}

/// The walk that finds the components: Tarjan's, kept on a list of frames
/// and not on the call stack, so that no graph is too deep for it.
struct Walk<'v, 'bytes, R: Role> {
    /// The view.
    view: &'v View<'bytes, R>,
    /// The graph's edge rows, read onward.
    rows: Onward<'bytes, R>,
    /// How many files the graph holds.
    count: u32,
    /// How many target sets the graph holds.
    sets: u32,
    /// The sets joined, where the view's are.
    joins: Option<&'v Joins>,
    /// For each node, the place at which the walk first met it; `u32::MAX`
    /// for one not met.
    met: Vec<u32>,
    /// For each node, the least place that it is known to reach back to.
    low: Vec<u32>,
    /// Whether each node is on the stack of those whose component is open.
    open: Vec<bool>,
    /// The nodes whose component is open, in the order met.
    stack: Vec<Step>,
    /// The nodes being walked from, each with its steps.
    frames: Vec<Frame>,
    /// The steps read of each node being walked from, one run each.
    steps: Vec<Step>,
    /// For each file, its component's number; `u32::MAX` for none yet.
    of: Vec<u32>,
    /// How many components hold a file.
    numbered: u32,
    /// How many nodes have been met.
    places: u32,
}

impl<'v, 'bytes, R: Role> Walk<'v, 'bytes, R> {
    /// Returns the walk of `view` with `joins`, no node met.
    fn new(view: &'v View<'bytes, R>, joins: Option<&'v Joins>) -> Self {
        let graph = view.graph();
        let count = u32::try_from(graph.files().len()).unwrap_or(u32::MAX);
        let sets = u32::try_from(graph.target_set_count()).unwrap_or(u32::MAX);
        let joined = u32::try_from(joins.map_or(0, Joins::len)).unwrap_or(u32::MAX);
        let nodes = place(count.saturating_add(sets).saturating_add(joined));
        Self {
            view,
            rows: graph.onward(),
            count,
            sets,
            joins,
            met: vec![u32::MAX; nodes],
            low: vec![0; nodes],
            open: vec![false; nodes],
            stack: Vec::new(),
            frames: Vec::new(),
            steps: Vec::new(),
            of: vec![u32::MAX; place(count)],
            numbered: 0,
            places: 0,
        }
    }

    /// Reads the steps of `node` onto the steps read: of a file that the
    /// view holds, the file of each followed edge row into one file that it
    /// holds and the target set of each other followed row, and each set
    /// joined that holds it; of a target set, each of its files that the
    /// view holds; of a set joined, each of its files.
    fn read(&mut self, node: Step) {
        let (view, rows, count) = (self.view, self.rows, self.count);
        if let Some(set) = node.checked_sub(count) {
            if let (Some(joined), Some(joins)) = (set.checked_sub(self.sets), self.joins) {
                self.steps.extend_from_slice(joins.files(place(joined)));
                return;
            }
            let files = rows.files(place(set)).filter(|file| view.holds(*file));
            self.steps.extend(files.map(FileId::index));
            return;
        }
        let file = FileId::new(node);
        if !view.holds(file) {
            return;
        }
        if let Some(joins) = self.joins {
            let first = count.saturating_add(self.sets);
            let held = joins.holding(node).iter();
            self.steps
                .extend(held.map(|set| first.saturating_add(*set)));
        }
        let cut = view.cuts_from(file);
        for (manner, target) in rows.rows(file) {
            if !view.reads_manner(manner) {
                continue;
            }
            match target {
                Target::File(to) => {
                    let to = u32::try_from(to).unwrap_or(u32::MAX);
                    if view.holds(FileId::new(to)) && !view.cuts(file, FileId::new(to)) {
                        self.steps.push(to);
                    }
                }
                // A file with a cut edge steps to the files of its target
                // sets, each that the cut leaves, and to no set.
                Target::Set(set) if cut => {
                    let files = rows
                        .files(set)
                        .filter(|to| view.holds(*to) && !view.cuts(file, *to));
                    self.steps.extend(files.map(FileId::index));
                }
                Target::Set(set) => {
                    let set = u32::try_from(set).unwrap_or(u32::MAX);
                    self.steps.push(count.saturating_add(set));
                }
            }
        }
    }

    /// Meets `node`: gives it its place, opens its component and starts
    /// walking from it.
    fn meet(&mut self, node: Step) {
        let at = place(node);
        if let (Some(met), Some(low), Some(open)) = (
            self.met.get_mut(at),
            self.low.get_mut(at),
            self.open.get_mut(at),
        ) {
            *met = self.places;
            *low = self.places;
            *open = true;
        }
        self.places += 1;
        self.stack.push(node);
        let start = self.steps.len();
        self.read(node);
        let end = self.steps.len();
        self.frames.push(Frame {
            node,
            start,
            next: start,
            end,
        });
    }

    /// Walks from the file `root` until every node that it reaches is
    /// closed, each component given its number as it closes.
    fn from(&mut self, root: Step) {
        if self.met.get(place(root)).is_none_or(|met| *met != u32::MAX) {
            return;
        }
        self.meet(root);
        while let Some(frame) = self.frames.last().copied() {
            let node = frame.node;
            if frame.next < frame.end {
                if let Some(taken) = self.frames.last_mut() {
                    taken.next += 1;
                }
                let step = self.steps.get(frame.next).copied().unwrap_or(node);
                match self.met.get(place(step)).copied() {
                    Some(u32::MAX) => self.meet(step),
                    Some(met) if self.open.get(place(step)).copied().unwrap_or(false) => {
                        self.lower(node, met);
                    }
                    Some(_) | None => {}
                }
                continue;
            }
            self.frames.pop();
            self.steps.truncate(frame.start);
            let low = self.low.get(place(node)).copied().unwrap_or(0);
            if let Some(parent) = self.frames.last() {
                let parent = parent.node;
                self.lower(parent, low);
            }
            if self.met.get(place(node)).copied() == Some(low) {
                self.close(node);
            }
        }
    }

    /// Lowers what `node` is known to reach back to, to `place` where that
    /// is less.
    fn lower(&mut self, node: Step, to: u32) {
        if let Some(low) = self.low.get_mut(place(node)) {
            *low = (*low).min(to);
        }
    }

    /// Closes the component whose first node met is `node`: takes its
    /// nodes off the stack, and gives its files the next number, where it
    /// holds a file.
    fn close(&mut self, node: Step) {
        let mut holds_a_file = false;
        while let Some(member) = self.stack.pop() {
            if let Some(open) = self.open.get_mut(place(member)) {
                *open = false;
            }
            if let Some(of) = self.of.get_mut(place(member)) {
                *of = self.numbered;
                holds_a_file = true;
            }
            if member == node {
                break;
            }
        }
        if holds_a_file {
            self.numbered += 1;
        }
    }
}

impl<R: Role> View<'_, R> {
    /// Returns the components of the view numbered sinks first: every edge
    /// that the view follows goes to a file of the same component or of a
    /// smaller number.
    ///
    /// One walk finds them, over the files and the target sets: its work
    /// grows with the files, the edge rows and the target sets' files of
    /// the graph, and not with its edges.
    #[must_use]
    pub fn condensed(&self) -> Condensed<R> {
        self.condensed_with(None)
    }

    /// Returns the components of the view with `joins`, where it is given,
    /// numbered sinks first, as [`View::condensed`] says.
    pub(super) fn condensed_with(&self, joins: Option<&Joins>) -> Condensed<R> {
        let mut walk = Walk::new(self, joins);
        for root in 0..walk.count {
            walk.from(root);
        }
        let count = place(walk.numbered);
        Condensed::gathered(walk.of, count)
    }
}
