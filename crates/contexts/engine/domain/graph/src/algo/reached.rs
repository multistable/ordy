// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a question's reach or dependents holds: every file and external package of the possible graph's answer, each certain where certain edges alone join it (section 3 of `docs/spec/questions.md`).

use crate::edge::Certainty;
use crate::graph::Graph;
use crate::id::{ExternalId, FileId, Role};
use crate::select::Set;
use crate::view::{Followed, View};

use super::walk::{Nodes, Ways, dependents, reach};

/// Which way a question follows the edges: forward, as reach does, or
/// backward, as dependents does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// From a file to what it can load.
    Reach,
    /// From a file to what can load it.
    Dependents,
}

/// What a question's reach or dependents holds: its files and its external
/// packages, each in the order of its id, with how surely.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reached<R: Role> {
    /// The files, in the order of their paths.
    pub files: Vec<(FileId<R>, Certainty)>,
    /// The external packages, in the order of their names.
    pub externals: Vec<(ExternalId<R>, Certainty)>,
}

impl<R: Role> Graph<'_, R> {
    /// Returns the reach, or the dependents, of `asked`, following what
    /// `followed` follows and avoiding `avoided`: every file and external
    /// package that the possible graph so followed gives, each `Certain`
    /// where the certain graph so followed gives it too, and `Possible`
    /// otherwise (3.1 and 3.2 of `docs/spec/questions.md`). Of a set of
    /// units, its files are asked.
    #[must_use]
    pub fn reached(
        &self,
        asked: &Set<R>,
        followed: &Followed,
        avoided: &Set<R>,
        direction: Direction,
    ) -> Reached<R> {
        let nodes =
            |set: &Set<R>| -> Nodes<R> { (set.files(self).collect(), set.externals().collect()) };
        let (asked, avoided) = (nodes(asked), nodes(avoided));
        let on = |certainty: Certainty| {
            let ways = Ways::following(self, certainty, followed);
            match direction {
                Direction::Reach => reach(&ways, asked.clone(), &avoided),
                Direction::Dependents => dependents(&ways, asked.clone(), &avoided),
            }
        };
        let (certain, possible) = (on(Certainty::Certain), on(Certainty::Possible));
        let surely = |held: bool| {
            if held {
                Certainty::Certain
            } else {
                Certainty::Possible
            }
        };
        Reached {
            files: possible
                .0
                .iter()
                .map(|file| (file, surely(certain.0.contains(file))))
                .collect(),
            externals: possible
                .1
                .iter()
                .map(|package| (package, surely(certain.1.contains(package))))
                .collect(),
        }
    }
}

impl<R: Role> View<'_, R> {
    /// Returns the dependents of `to` on the view, avoiding `avoided`: the
    /// files and the external packages of `to`, and every file that reaches
    /// one of them by a route that the view follows and of which no node
    /// but the first and the last is in `avoided` (3.21 and 3.22 of
    /// `docs/spec/selector.md`). Of a set of units, its files are asked.
    #[must_use]
    pub fn dependents(&self, to: &Set<R>, avoided: &Set<R>) -> Set<R> {
        let graph = self.graph();
        let nodes =
            |set: &Set<R>| -> Nodes<R> { (set.files(&graph).collect(), set.externals().collect()) };
        let (files, externals) = dependents(&Ways::of(self.clone()), nodes(to), &nodes(avoided));
        Set::of_files(files.iter(), externals.iter())
    }

    /// Returns the reach of `from` on the view, avoiding `avoided`: the
    /// files and the external packages of `from`, and every file and
    /// external package that a file of it reaches by a route that the view
    /// follows and of which no node but the first and the last is in
    /// `avoided` (3.21 and 3.22 of `docs/spec/selector.md`). Of a set of
    /// units, its files are asked.
    #[must_use]
    pub fn reach(&self, from: &Set<R>, avoided: &Set<R>) -> Set<R> {
        let graph = self.graph();
        let nodes =
            |set: &Set<R>| -> Nodes<R> { (set.files(&graph).collect(), set.externals().collect()) };
        let (files, externals) = reach(&Ways::of(self.clone()), nodes(from), &nodes(avoided));
        Set::of_files(files.iter(), externals.iter())
    }
}
