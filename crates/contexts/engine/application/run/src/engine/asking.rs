// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph that the building engine answers a question of: that of the working tree of the repository that holds the folder asked, or of the revision that `--at` names in its history, and the question read from the folder's path from the top (1.5 and 1.6 of `docs/spec/questions.md`).

use std::path::Path;

use graph::{Builder, Direction, Graph, Snapshot};
use ports::{Caches, Parser, Projects, Revisions, Tree, WorkingTrees};

use super::asked::Asked;
use super::building::{Building, unbuilt};
use super::frozen::opened;
use crate::question::{self as questions, Counted, Members, Question, Read, Unasked, unanswered};

/// Returns `question`, asked from `folder`, read with its relative paths
/// from `home`, the folder's path from the top.
///
/// # Errors
///
/// Those of [`Read::of`]; and [`Unanswered::Unbuilt`], where the graph of
/// nothing that a selector is first asked of cannot be made, a fault of the
/// engine's own.
fn read(folder: &str, question: &Question, home: &str) -> Result<Read, Unasked> {
    let empty = opened(Builder::default()).map_err(|refused| unbuilt(folder, &refused))?;
    Read::of(question, home, &Graph::of(&empty))
}

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the graph that `question` asks of, frozen, and the question
    /// read: its point first, then the working tree of the repository that
    /// holds the folder that `asked` names, or, where `asked` names a
    /// revision, the history of that repository and the revision's tree,
    /// then its parts read from the folder's path from the top, then the
    /// graph built.
    pub(super) fn asked_of(
        &self,
        asked: &Asked,
        question: &Question,
    ) -> Result<(Snapshot, Read), Unasked> {
        let folder = asked.folder();
        questions::point(question)?;
        let refused = |refused| unanswered(folder, refused);
        let trees = &self.outside().trees;
        if let Some(name) = asked.revision() {
            let (history, home) = trees.history_holding(Path::new(folder)).map_err(refused)?;
            let tree = history.tree(name).map_err(refused)?;
            let words = read(folder, question, &home)?.of_revision(&tree.revision());
            let (snapshot, _, _) = self.built(folder, &tree, asked.roots())?;
            return Ok((snapshot, words));
        }
        let (tree, home) = trees.holding(Path::new(folder)).map_err(refused)?;
        let words = read(folder, question, &home)?;
        let (snapshot, _, _) = self.built(folder, &tree, asked.roots())?;
        Ok((snapshot, words))
    }

    /// Returns what `reach` or `dependents` answers, as `direction` says.
    pub(super) fn reached(
        &self,
        asked: &Asked,
        question: &Question,
        direction: Direction,
    ) -> Result<Members, Unasked> {
        let (snapshot, words) = self.asked_of(asked, question)?;
        questions::reached(&Graph::of(&snapshot), &words, direction, Counted::FIRST)
    }
}
