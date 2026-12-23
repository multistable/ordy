// SPDX-License-Identifier: MIT OR Apache-2.0
//! What takes linking's content of each file, [`Takes`]: a builder, or a piece of a codebase linked apart, which numbers each path as the builder that it will be given to numbers it and keeps what it was given in its order, so that the builder takes it in turn as though linking had given it there, with no path numbered twice.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use super::DeclaredLoad;
use super::builder::{Builder, Drawn, Outside};
use super::declared::{Form, Kept};
use super::intern::Interner;
use super::unresolved::UnresolvedCall;
use crate::edge::{Certainty, Entry, Loads, Means};

/// What takes the content that linking gives of each file: its edges, its
/// edges into external packages, the statements that name the outside,
/// its calls not worked out and what its declarations write that gives no
/// edge, each as [`Builder`]'s method of its name takes it.
pub(crate) trait Takes {
    /// Takes edges, as [`Builder::edges`] does.
    fn edges(
        &mut self,
        from: &str,
        to: &[&str],
        certainty: Certainty,
        loads: Loads,
        mechanism: &str,
        line: Option<NonZeroU32>,
    );

    /// Takes an edge into an external package, as [`Builder::external_by`]
    /// does.
    fn external(&mut self, path: &str, package: &str, entry: Entry, line: Option<NonZeroU32>);

    /// Takes a statement naming an external package, as
    /// [`Builder::statement_entering`] does.
    fn statement_entering(&mut self, path: &str, package: &str, at: (u32, u32));

    /// Takes a statement writing a missing import, as
    /// [`Builder::statement_missing`] does.
    fn statement_missing(&mut self, path: &str, at: (u32, u32));

    /// Takes a call not worked out, as [`Builder::unresolved_call`] does.
    fn unresolved_call(&mut self, path: &str, line: NonZeroU32, called: &str);

    /// Takes a missing name of a declaration, as
    /// [`Builder::declared_missing`] does.
    fn declared_missing(&mut self, path: &str, line: Option<NonZeroU32>, name: &str);

    /// Takes a declaration of another verb, as [`Builder::declared_other`]
    /// does.
    fn declared_other(&mut self, path: &str, line: Option<NonZeroU32>, verb: &str);
}

impl Takes for Builder {
    fn edges(
        &mut self,
        from: &str,
        to: &[&str],
        certainty: Certainty,
        loads: Loads,
        mechanism: &str,
        line: Option<NonZeroU32>,
    ) {
        Self::edges(self, from, to, certainty, loads, mechanism, line);
    }

    fn external(&mut self, path: &str, package: &str, entry: Entry, line: Option<NonZeroU32>) {
        self.external_by(path, package, entry, line);
    }

    fn statement_entering(&mut self, path: &str, package: &str, at: (u32, u32)) {
        Self::statement_entering(self, path, package, at);
    }

    fn statement_missing(&mut self, path: &str, at: (u32, u32)) {
        Self::statement_missing(self, path, at);
    }

    fn unresolved_call(&mut self, path: &str, line: NonZeroU32, called: &str) {
        Self::unresolved_call(self, path, line, called);
    }

    fn declared_missing(&mut self, path: &str, line: Option<NonZeroU32>, name: &str) {
        Self::declared_missing(self, path, line, name);
    }

    fn declared_other(&mut self, path: &str, line: Option<NonZeroU32>, verb: &str) {
        Self::declared_other(self, path, line, verb);
    }
}

/// One group of edges as a piece takes it: the number of the path that it
/// goes from, where its targets stand among the piece's targets, its
/// label among the piece's labels, its certainty, its hop word and its
/// line.
#[derive(Clone, Copy, Debug)]
struct Group {
    /// The path that the edges go from.
    from: u32,
    /// Where their targets stand among the piece's targets.
    targets: (usize, usize),
    /// Its label, by its place among the piece's labels.
    label: usize,
    /// How sure the graph is of them.
    certainty: Certainty,
    /// When their targets load.
    loads: Loads,
    /// The line of the statement that gives them.
    line: Option<NonZeroU32>,
}

/// What a piece of a codebase linked apart gives, each path by the number
/// that the builder it will be given to gives the path, or, for a path
/// that the builder held no number for, by its place among `others` after
/// the numbers that the builder held; each list in the order given.
#[derive(Debug, Default)]
pub(crate) struct Piece {
    /// How many paths the builder numbered when the piece began.
    numbered: u32,
    /// The paths that the builder held no number for, in their order.
    others: Vec<Box<str>>,
    /// The labels of the piece's edges, in their order.
    labels: Vec<Box<str>>,
    /// The targets of the piece's edges, one group after another.
    targets: Vec<u32>,
    /// The groups of edges.
    groups: Vec<Group>,
    /// The edges into external packages.
    entering: Vec<(Outside, Means)>,
    /// The statements that name an external package.
    entered: Vec<(u32, (u32, u32), Box<str>)>,
    /// The statements that write a missing import.
    missed: Vec<(u32, (u32, u32))>,
    /// The calls not worked out.
    unresolved: BTreeSet<UnresolvedCall>,
    /// What the declarations write that gives no edge.
    declared: Kept,
}

/// A piece that takes content, numbering its paths as `paths`, a
/// builder's, numbers them.
pub(crate) struct Giving<'b> {
    /// The builder's numbers of its paths.
    paths: &'b Interner,
    /// What the piece took so far.
    piece: Piece,
}

impl Builder {
    /// Returns a piece that takes content apart from this builder, each
    /// path numbered as this builder numbers it now.
    pub(crate) fn piece(&self) -> Giving<'_> {
        let numbered = u32::try_from(self.paths.len()).unwrap_or(u32::MAX);
        Giving {
            paths: &self.paths,
            piece: Piece {
                numbered,
                ..Piece::default()
            },
        }
    }

    /// Gives this builder what `piece` took, each list in the order that it
    /// took it, as though it had been given to this builder then: so that
    /// pieces given in the order of the files that they read give what one
    /// reading of every file in turn gives, and freeze to its bytes.
    pub(crate) fn absorb(&mut self, piece: Piece) {
        let others: Vec<Option<u32>> = piece.others.iter().map(|path| self.path(path)).collect();
        let numbered = piece.numbered;
        let ours = |number: u32| -> Option<u32> {
            match number.checked_sub(numbered) {
                None => Some(number),
                Some(other) => *others.get(usize::try_from(other).ok()?)?,
            }
        };
        let labels: Vec<Option<u32>> = piece
            .labels
            .iter()
            .map(|label| self.labels.number(label))
            .collect();
        for group in &piece.groups {
            let (start, end) = group.targets;
            let given = piece.targets.get(start..end).unwrap_or_default();
            let targets: Option<Vec<u32>> = given.iter().map(|to| ours(*to)).collect();
            let label = labels.get(group.label).copied().flatten();
            let (Some(from), Some(label), Some(targets)) = (ours(group.from), label, targets)
            else {
                self.full = true;
                continue;
            };
            let Some(to) = self.sets.number(targets) else {
                self.full = true;
                continue;
            };
            self.edges.push(Drawn {
                from,
                to,
                label,
                certainty: group.certainty,
                loads: group.loads,
                line: group.line,
            });
        }
        self.absorb_beside(piece, &ours);
    }

    /// Gives this builder what `piece` took beside its edges, each list in
    /// its order, each path by the number that `ours` gives it here.
    fn absorb_beside(&mut self, piece: Piece, ours: &dyn Fn(u32) -> Option<u32>) {
        for (mut entering, means) in piece.entering {
            match ours(entering.path) {
                Some(path) => {
                    entering.path = path;
                    self.entering.push((entering, means));
                }
                None => self.full = true,
            }
        }
        for (path, at, package) in piece.entered {
            match ours(path) {
                Some(path) => self.entered.push((path, at, package)),
                None => self.full = true,
            }
        }
        for (path, at) in piece.missed {
            match ours(path) {
                Some(path) => self.missed.push((path, at)),
                None => self.full = true,
            }
        }
        self.unresolved.extend(piece.unresolved);
        self.declared.extend(piece.declared);
    }
}

impl Giving<'_> {
    /// Returns what the piece took.
    pub(crate) fn given(self) -> Piece {
        self.piece
    }

    /// Returns the number of `path`: the builder's, or its place among
    /// the piece's other paths after the builder's numbers.
    fn number(&mut self, path: &str) -> u32 {
        if let Some(number) = self.paths.get(path) {
            return number;
        }
        let piece = &mut self.piece;
        let at = piece.others.iter().position(|other| &**other == path);
        let at = at.unwrap_or_else(|| {
            piece.others.push(path.into());
            piece.others.len() - 1
        });
        piece
            .numbered
            .saturating_add(u32::try_from(at).unwrap_or(u32::MAX))
    }

    /// Keeps one thing that a declaration writes, in the list of `form`.
    fn keep(&mut self, form: Form, path: &str, line: Option<NonZeroU32>, written: &str) {
        let declared = DeclaredLoad {
            path: path.to_owned(),
            line,
            written: written.to_owned(),
        };
        self.piece.declared.insert((form, declared));
    }
}

impl Takes for Giving<'_> {
    fn edges(
        &mut self,
        from: &str,
        to: &[&str],
        certainty: Certainty,
        loads: Loads,
        mechanism: &str,
        line: Option<NonZeroU32>,
    ) {
        if to.is_empty() {
            return;
        }
        let label = self
            .piece
            .labels
            .iter()
            .position(|label| &**label == mechanism);
        let label = label.unwrap_or_else(|| {
            self.piece.labels.push(mechanism.into());
            self.piece.labels.len() - 1
        });
        let from = self.number(from);
        let start = self.piece.targets.len();
        for path in to {
            let number = self.number(path);
            self.piece.targets.push(number);
        }
        let targets = (start, self.piece.targets.len());
        self.piece.groups.push(Group {
            from,
            targets,
            label,
            certainty,
            loads,
            line,
        });
    }

    fn external(
        &mut self,
        path: &str,
        package: &str,
        (loads, means): Entry,
        line: Option<NonZeroU32>,
    ) {
        let given = Outside {
            path: self.number(path),
            name: package.into(),
            loads,
            line,
        };
        self.piece.entering.push((given, means));
    }

    fn statement_entering(&mut self, path: &str, package: &str, at: (u32, u32)) {
        let path = self.number(path);
        self.piece.entered.push((path, at, package.into()));
    }

    fn statement_missing(&mut self, path: &str, at: (u32, u32)) {
        let path = self.number(path);
        self.piece.missed.push((path, at));
    }

    fn unresolved_call(&mut self, path: &str, line: NonZeroU32, called: &str) {
        self.piece.unresolved.insert(UnresolvedCall {
            file: path.to_owned(),
            line,
            called: called.to_owned(),
        });
    }

    fn declared_missing(&mut self, path: &str, line: Option<NonZeroU32>, name: &str) {
        self.keep(Form::Missing, path, line, name);
    }

    fn declared_other(&mut self, path: &str, line: Option<NonZeroU32>, verb: &str) {
        self.keep(Form::Other, path, line, verb);
    }
}
