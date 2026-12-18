// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph that the last run of a tree's place kept, taken again where the key differs but linking reads the codebase as read now alike: the same entries, ignore rules and projects' files, and each file whose bytes changed read alike to the facts it was linked from.

use std::collections::BTreeMap;

use facts::{ContentId, Extractor};
use graph::{Snapshot, Statements, UnresolvedCall, read_alike};
use ports::{Cache, Tree, TreePath};

use super::key;
use super::record::{Layer, Record};
use super::taken::Here;
use crate::build::facts::taken;
use crate::build::link::IgnoredAt;
use crate::build::read::AsRead;

/// Holds what the last run of a tree's place linked, taken again: its snapshot, opened with every check, and what linking found beside it.
#[derive(Debug)]
pub(crate) struct Alike {
    /// The snapshot.
    pub(crate) snapshot: Snapshot,
    /// What the statements name outside the codebase, counted at link.
    pub(crate) statements: Statements,
    /// Each call whose name its file does not work out.
    pub(crate) unresolved: Vec<UnresolvedCall>,
    /// Each missing import whose file would stand at an ignored path.
    pub(crate) ignored: Vec<IgnoredAt>,
    /// The names that each file's lookups asked.
    pub(crate) layer: Layer,
}

/// Returns the graph that `last`, the record that the last run of the place at `here` kept, holds, as the graph of `read`, the codebase read now: where the key that `here` gives with the content ids that `last` holds is `last`'s, so that the context, every entry, the ignore rules read and the paths of the files that linking reads are the last run's; and where each file whose content id moved was linked from facts that `cache` keeps for its last content id, for `extractor`, and that linking reads alike to its facts now (`read_alike`), which a project's file, which has no facts, never is. Linking then gives what it gave, which the record keeps: its snapshot, its statement counts, its calls not worked out, its missing imports at ignored paths and its layer of names. None where any of that does not hold, or where the snapshot does not open.
pub(crate) fn alike<T: Tree>(
    last: Record,
    here: &Here<'_, '_, T>,
    read: &AsRead,
    (cache, extractor): (&impl Cache, Extractor),
) -> Option<Alike> {
    let needed = here.listed.needed();
    let kept: Vec<(&TreePath, [u8; 32])> = needed
        .iter()
        .zip(&last.table)
        .map(|(path, row)| (*path, row.content))
        .collect();
    if key::key(here.context, here.entries, &kept, &here.tree.rules_read()) != last.key {
        return None;
    }
    let facts: BTreeMap<&TreePath, &facts::Facts> = read
        .bytes_of
        .iter()
        .zip(&read.files)
        .map(|((_, of), (_, facts))| (of, facts))
        .collect();
    for (path, before) in kept {
        if *read.contents.get(path)?.bytes() == before {
            continue;
        }
        let now = facts.get(path)?;
        let before = ContentId::from_digest(before);
        let linked_from = taken(cache.by_content(&before)?, extractor, Some(before))?;
        if !read_alike(&linked_from, now) {
            return None;
        }
    }
    let snapshot = Snapshot::open(last.snapshot).ok()?;
    Some(Alike {
        snapshot,
        statements: last.statements,
        unresolved: last.unresolved,
        ignored: last.ignored,
        layer: last.layer,
    })
}
