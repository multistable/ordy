// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rule files of each tree of a check's base, read as the head's are: which accepts of the head stand, and what the change did to what the base declares (3.11 and 3.12 of `docs/spec/check.md`).

use declarations::{Placed, Resolved, RuleFiles, Stood, Taken};
use graph::{Base, Graph};
use ports::{Caches, Parser, Projects, Revisions, Tree, WorkingTrees};

use super::super::building::{Building, through};
use crate::check::{Moves, RuleChanges};

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the rule files of each tree of `bases`, the base's trees of
    /// the folder at `folder`, read as the head's are: none of one whose
    /// configuration or a local file does not read or is refused, which
    /// refuses nothing of the check (3.11 of `docs/spec/check.md`); and of
    /// each of `asides`, the head's exceptions and accepts, whether it is
    /// standing, as [`standing`] says.
    pub(super) fn based<T: Tree, S>(
        &self,
        folder: &str,
        bases: &[(T, S)],
        asides: &[Placed],
    ) -> (Vec<Option<RuleFiles>>, Vec<bool>) {
        let read = |tree: &T| {
            let entries = self.entries_of(folder, tree).ok()?;
            let listed = through(folder, &entries).ok()?;
            let (_, files, _, _) = self.configured_on((tree, &listed), folder).ok()?;
            Some(files)
        };
        let files: Vec<_> = bases.iter().map(|(tree, _)| read(tree)).collect();
        let standing = standing(&files, asides);
        (files, standing)
    }
}

/// Returns, of each of `asides`, the head's exceptions and accepts, whether
/// a tree of the base, whose rule files `based` holds, declares it too: a
/// standing one, which the change does not add (16.6 of
/// `docs/spec/rules.md`). Where a tree's rule files do not read, every
/// accept of the head is standing, so that it takes on only what the base
/// owes and growth is new: a check that cannot read the base loosens
/// nothing (3.11 of `docs/spec/check.md`). Where the head holds no accept,
/// the one aside that standing changes, none is.
fn standing(based: &[Option<RuleFiles>], asides: &[Placed]) -> Vec<bool> {
    let accept = |placed: &Placed| matches!(placed.aside.taken, Taken::Accept { .. });
    if !asides.iter().any(accept) {
        return vec![false; asides.len()];
    }
    let Some(read) = based.iter().map(Option::as_ref).collect::<Option<Vec<_>>>() else {
        return asides.iter().map(accept).collect();
    };
    let standing = |placed: &Placed| {
        read.iter()
            .any(|base| base.declarations.declares(&placed.aside))
    };
    asides.iter().map(standing).collect()
}

/// Returns what the change did to what the rule files of the base, as
/// `based` holds each tree's, declare, against `head`, the head's rule
/// files and what its declarations make on its paths: each rule change, or
/// that a tree's rule files do not read (3.12 of `docs/spec/check.md`).
/// What stood in a tree is resolved on the paths of its graph in `graphs`,
/// which holds the head's units carried there (13.1 of
/// `docs/spec/rules.md`), only where the head adds an exception, an accept
/// or a local file's grant against it.
pub(super) fn rule_changes(
    based: &[Option<RuleFiles>],
    head: (&RuleFiles, &Resolved),
    graphs: &[(Graph<'_, Base>, &Moves)],
) -> RuleChanges {
    let Some(read) = based.iter().map(Option::as_ref).collect::<Option<Vec<_>>>() else {
        return RuleChanges::Unread;
    };
    let stood = |at: usize| {
        let (files, (graph, _)) = (read.get(at)?, graphs.get(at)?);
        let path = |file| graph.path(file).unwrap_or_default();
        let paths: Vec<&str> = graph.files().map(path).collect();
        let carried: Vec<(&str, Vec<&str>)> = graph
            .units()
            .filter_map(|unit| {
                let files = graph.unit_files(unit).map(path).collect();
                Some((graph.unit_name(unit)?, files))
            })
            .collect();
        Some(Stood::on(files, &paths, &carried))
    };
    RuleChanges::Listed(declarations::rule_changes(&read, head, stood))
}
