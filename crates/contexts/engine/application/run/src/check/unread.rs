// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a change adds, changes or names otherwise and that the head does not read whole, which refuse a check (4.3 of `docs/spec/check.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Certainty, FileId, Graph, Head, Position, Selector, Signs};
use ports::{Tree, TreePath};
use rules::{Declaration, Form, Grain, Mode, Rule, universe_files};

use super::answer::Unjudged;
use crate::build::Said;
use crate::resolve::edited;

/// Returns the files of `rule`'s universe on `head` whose own imports could
/// make a breach of it: those that an edge goes to, which a route may pass,
/// and, of a forbid, its members, at which a route starts, or every file
/// where the set of its members follows edges, since a file not read whole
/// could be one for an edge that the graph lacks; and of an acyclic rule at
/// the grain of units, its members' files, since a route that comes to a
/// file of a member may go on from any of its files (1.6 of
/// `docs/spec/rules.md`). At the grain of files, a file that no edge goes
/// to is in no cycle, so it is none of an acyclic rule; and a rule whose
/// subject, or a forbid's set to avoid, names the member in hand is judged
/// on no graph, and weighs no file. Of the files `among`, of which those
/// that an edge goes to are `entered`, it returns those that it weighs;
/// the set of its members is read only where one of them may be one.
fn weighed(
    head: &Graph<'_, Head>,
    rule: &Rule,
    (among, entered): (&BTreeSet<FileId<Head>>, &BTreeSet<FileId<Head>>),
) -> BTreeSet<FileId<Head>> {
    let avoiding = rule.form.avoiding();
    if rule.form.subject().set.names_a_member() || avoiding.is_some_and(Selector::names_a_member) {
        return BTreeSet::new();
    }
    let within: BTreeSet<FileId<Head>> = universe_files(head, &rule.universe)
        .filter(|file| among.contains(file))
        .collect();
    let files_alone =
        matches!(&rule.form, Form::Acyclic { subject, .. } if subject.grain == Grain::Files);
    if within.is_subset(entered) || files_alone {
        return within.intersection(entered).copied().collect();
    }
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &rule.followed,
    };
    let members: BTreeSet<FileId<Head>> = match &rule.form {
        Form::Forbid { subject, .. } if follows_edges(&subject.set) => head.files().collect(),
        Form::Forbid { subject, .. } => subject
            .set
            .set(head, signs, None)
            .map_or_else(|_| BTreeSet::new(), |set| set.files(head).collect()),
        Form::Acyclic { subject, .. } => {
            let set = subject.set.set(head, signs, None);
            let files = set.map_or_else(|_| BTreeSet::new(), |set| set.files(head).collect());
            let in_a_unit = |file: &FileId<Head>| head.units_of(*file).next().is_some();
            files.into_iter().filter(in_a_unit).collect()
        }
    };
    within
        .into_iter()
        .filter(|file| members.contains(file) || entered.contains(file))
        .collect()
}

/// Returns whether `set` holds a reach, a dependents, an imports or an
/// importers, whose files are those that edges lead to or from.
fn follows_edges(set: &Selector) -> bool {
    set.positions()
        .iter()
        .any(|(position, _)| matches!(position, Position::Walk))
}

/// Returns the files of `head` that are not read whole, as `said` says, and
/// that a held rule of `rules` could judge: of a rule that a file declares,
/// those that it [weighs](weighed), with a module name or none; of a default
/// rule, each that bears a module name.
pub(crate) fn unread_of<'g>(
    head: &Graph<'g, Head>,
    said: &Said,
    rules: &[Declaration],
) -> BTreeSet<&'g str> {
    let unread: BTreeSet<FileId<Head>> = said
        .not_admitted
        .iter()
        .chain(&said.capped)
        .filter_map(|path| head.file(path))
        .collect();
    if unread.is_empty() {
        return BTreeSet::new();
    }
    let entered: BTreeSet<FileId<Head>> = unread
        .iter()
        .copied()
        .filter(|file| head.edges_to(*file).next().is_some())
        .collect();
    let mut judged: BTreeSet<FileId<Head>> = BTreeSet::new();
    for rule in rules.iter().filter(|rule| rule.mode != Mode::Report) {
        if judged.len() == unread.len() {
            break;
        }
        if rule.place.is_some() {
            let left: BTreeSet<FileId<Head>> = unread.difference(&judged).copied().collect();
            judged.extend(weighed(head, &rule.rule, (&left, &entered)));
        } else {
            judged.extend(unread.iter().filter(|file| head.module(**file).is_some()));
        }
    }
    judged
        .into_iter()
        .filter_map(|file| head.path(file))
        .collect()
}

/// Returns the files of `unread`, the head's files that are not read whole
/// and that a held rule could judge, that the change touches, in the order
/// of their paths: `tree` is the head, with what `said` says of its
/// codebase, and each of `bases` a base's tree with what is said of its
/// codebase, whose graph lacks the file at its path, holds other bytes there
/// once each CRLF of either side is read as LF, as Python reads it, or gives
/// another module name or none, as `named_at` gives it for the base at its
/// place among `bases`, and `named` for the head. A file whose bytes either
/// tree cannot give is taken as changed, so that a check never passes a file
/// that it could not compare.
pub(crate) fn changed<'head, 'base, T: Tree, B: Tree>(
    (tree, said): (&T, &Said),
    bases: &[(B, Said)],
    unread: &BTreeSet<&str>,
    named: impl Fn(&str) -> Option<&'head str>,
    named_at: impl Fn(usize, &str) -> Option<&'base str>,
) -> Vec<String> {
    if unread.is_empty() {
        return Vec::new();
    }
    let head = said.files();
    let bases: Vec<(&B, BTreeMap<&str, &TreePath>)> = bases
        .iter()
        .map(|(tree, said)| (tree, said.files()))
        .collect();
    unread
        .iter()
        .copied()
        .filter(|path| {
            let ours = head.get(path);
            bases.iter().enumerate().any(|(at, (base, theirs))| {
                let edited = match (ours, theirs.get(path)) {
                    (Some(ours), Some(theirs)) => edited((tree, ours), (*base, theirs)),
                    (None, _) | (_, None) => true,
                };
                edited || named_at(at, path) != named(path)
            })
        })
        .map(str::to_owned)
        .collect()
}

/// Returns the refusal `unread_change` of the folder `folder`, where
/// `changed` names a file.
///
/// # Errors
///
/// [`Unjudged::UnreadChange`], with the files.
pub(crate) fn refused(folder: &str, changed: Vec<String>) -> Result<(), Unjudged> {
    if changed.is_empty() {
        return Ok(());
    }
    Err(Unjudged::UnreadChange {
        folder: folder.to_owned(),
        files: changed,
    })
}
