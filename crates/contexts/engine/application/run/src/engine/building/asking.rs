// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph that the building engine answers a question of: that of the working tree of the repository that holds the folder asked, or of the revision that `--at` names in its history, and the question read from the folder's path from the top (1.5 and 1.6 of `docs/spec/questions.md`).

use std::path::Path;

use graph::{Builder, Direction, Graph, Head, Snapshot, UnresolvedCall};
use ports::{Caches, Parser, Projects, Revisions, Tree, TreeError, WorkingTrees};

use super::{Building, unbuilt};
use crate::build;
use crate::engine::Asked;
use crate::engine::frozen::opened;
use crate::profile::{Assumed, Profile};
use crate::question::{self as questions, Counted, Members, Question, Read, Unasked, unanswered};

/// Returns `question`, asked from `folder`, read with its relative paths
/// from `home`, the folder's path from the top.
///
/// # Errors
///
/// Those of [`Read::of`]; and [`Unanswered::Unbuilt`], where the graph of
/// nothing that a selector is first asked of cannot be made, a fault of the
/// engine's own.
pub(super) fn read(folder: &str, question: &Question, home: &str) -> Result<Read, Unasked> {
    let empty = opened(Builder::default()).map_err(|refused| unbuilt(folder, &refused))?;
    Read::of(question, home, &Graph::of(&empty))
}

/// Returns `profile` with what `history`, read back from `name`, says of a typical change on `snapshot`; and, where `cut` was read, with its two sets as they were given, what it says of one without what the cut takes, each set named on the graph as a question's are, and refused as they are, at the commit read (13.8 of `docs/spec/profile.md`).
pub(super) fn told<H: Revisions>(
    profile: Profile,
    history: Result<H, TreeError>,
    name: &str,
    snapshot: &Snapshot,
    cut: Option<&(Read, (&str, &str))>,
) -> Result<Profile, Unasked> {
    let head: Graph<'_, Head> = Graph::of(snapshot);
    let sets = cut
        .map(|(read, _)| questions::cut(&head, &read.clone().of_revision(profile.revision())))
        .transpose()?;
    let (typical, assumed) = build::typical(history, name, snapshot, sets.as_ref());
    let assumed = cut
        .zip(assumed)
        .map(|((_, (from, to)), (imports, impact))| Assumed {
            from: (*from).to_owned(),
            to: (*to).to_owned(),
            imports,
            impact,
        });
    Ok(profile.with_impact(typical).with_assumed(assumed))
}

/// What a question asks of its words once they are read, before any graph
/// is built: nothing more, or, for a query, that a list answers its set.
pub(super) type Ready = Option<fn(&Read) -> Result<(), Unasked>>;

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the graph that `question` asks of, frozen, with its
    /// unresolved calls, and the question read: its point first, then the working tree of the repository that
    /// holds the folder that `asked` names, or, where `asked` names a
    /// revision, the history of that repository and the revision's tree,
    /// then its parts read from the folder's path from the top, then what
    /// `ready` asks of them, then the graph built.
    pub(super) fn asked_of(
        &self,
        asked: &Asked,
        question: &Question,
        ready: Ready,
    ) -> Result<(Snapshot, Vec<UnresolvedCall>, Read), Unasked> {
        let ready = |words: Read| match ready {
            Some(ready) => ready(&words).map(|()| words),
            None => Ok(words),
        };
        let folder = asked.folder();
        questions::point(question)?;
        let refused = |refused| unanswered(folder, refused);
        let trees = &self.outside().trees;
        if let Some(name) = asked.revision() {
            let (history, home) = trees.history_holding(Path::new(folder)).map_err(refused)?;
            let tree = history.tree(name).map_err(refused)?;
            let words = ready(read(folder, question, &home)?.of_revision(&tree.revision()))?;
            let (snapshot, said, _) = self.built(folder, &tree, asked.roots())?;
            return Ok((snapshot, said.unresolved, words));
        }
        let (tree, home) = trees.holding(Path::new(folder)).map_err(refused)?;
        let words = ready(read(folder, question, &home)?)?;
        let (snapshot, said, _) = self.built(folder, &tree, asked.roots())?;
        Ok((snapshot, said.unresolved, words))
    }

    /// Returns what `reach` or `dependents` answers, as `direction` says.
    pub(super) fn reached(
        &self,
        asked: &Asked,
        question: &Question,
        direction: Direction,
    ) -> Result<Members, Unasked> {
        let (snapshot, calls, words) = self.asked_of(asked, question, None)?;
        let graph = Graph::of(&snapshot);
        questions::reached(&graph, &words, (direction, Counted::FIRST), Some(&calls))
    }

    /// Returns what `query` answers: the set that its selector names, once
    /// a list is seen to answer it.
    pub(super) fn queried(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked> {
        let (snapshot, _, words) = self.asked_of(asked, question, Some(questions::listable))?;
        questions::selected(&Graph::of(&snapshot), &words, Counted::FIRST)
    }
}
