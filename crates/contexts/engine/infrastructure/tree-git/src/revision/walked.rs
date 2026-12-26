// SPDX-License-Identifier: MIT OR Apache-2.0
//! The commits along a history's first parents, each with the files that it
//! added or whose bytes it changed.

use std::ops::ControlFlow;

use gix::bstr::ByteSlice as _;
use gix::diff::tree::recorder::Change;
use gix::hash::Kind::Sha1;
use ports::{TreeError, Walked};

use super::named::resolved;

/// The bytes of packed objects that a walk keeps at most, so that a folder
/// of a pack that many commits share is unpacked once: it halves the walk
/// on a history of large trees.
const KEPT: usize = 64 << 20;

/// Walks back from the commit that `name` names in `repository` along the
/// first parents, as [`ports::Revisions::first_parents`] says: each
/// commit's tree compared with its first parent's, folder by folder, a
/// folder whose tree is the same object in both not opened, and no
/// replacement followed. A move is a file added at its new path.
pub(crate) fn first_parents(
    repository: &gix::Repository,
    name: &str,
    each: &mut dyn FnMut(Vec<String>) -> ControlFlow<()>,
) -> Walked {
    let mut repository = repository.clone();
    repository.objects.ignore_replacements = true;
    repository
        .objects
        .set_pack_cache(|| Box::new(gix::odb::pack::cache::lru::MemoryCappedHashmap::new(KEPT)));
    match resolved(&repository, name) {
        Ok(head) => walked(&repository, head, each).unwrap_or(Walked::Cut),
        Err(TreeError::NoSuchRevision { .. }) => Walked::Whole,
        Err(_) => Walked::Cut,
    }
}

/// Walks back from `head`, a commit and its tree: nothing where an object
/// on the way is missing, as a shallow clone's parents and a filtered
/// clone's trees are, or does not read.
fn walked(
    repository: &gix::Repository,
    head: (gix::ObjectId, gix::ObjectId),
    each: &mut dyn FnMut(Vec<String>) -> ControlFlow<()>,
) -> Option<Walked> {
    let (mut commit, mut tree) = head;
    let mut state = gix::diff::tree::State::default();
    let mut buffers = (Vec::new(), Vec::new());
    loop {
        let read = repository.find_commit(commit).ok()?;
        let parent = read.parent_ids().next().map(gix::Id::detach);
        let before = match parent {
            Some(parent) => repository
                .find_commit(parent)
                .ok()?
                .tree_id()
                .ok()?
                .detach(),
            None => gix::ObjectId::empty_tree(Sha1),
        };
        let paths = changed(repository, (before, tree), &mut state, &mut buffers)?;
        if each(paths).is_break() {
            return Some(Walked::Stopped);
        }
        let Some(parent) = parent else {
            return Some(Walked::Whole);
        };
        (commit, tree) = (parent, before);
    }
}

/// Returns the paths of the files that `trees.1` adds to `trees.0` or whose
/// bytes it changes, each that is text, in the order of the paths: nothing
/// where a tree on the way is missing or does not read.
fn changed(
    repository: &gix::Repository,
    trees: (gix::ObjectId, gix::ObjectId),
    state: &mut gix::diff::tree::State,
    buffers: &mut (Vec<u8>, Vec<u8>),
) -> Option<Vec<String>> {
    use gix::objs::FindExt as _;
    let objects = &repository.objects;
    let read = |id: gix::ObjectId, bytes: &mut Vec<u8>| {
        bytes.clear();
        id.is_empty_tree() || objects.find_tree_iter(&id, bytes).is_ok()
    };
    if !(read(trees.0, &mut buffers.0) && read(trees.1, &mut buffers.1)) {
        return None;
    }
    let mut recorder = gix::diff::tree::Recorder::default();
    let opened = |bytes| gix::objs::TreeRefIter::from_bytes(bytes, Sha1);
    let (before, after) = (opened(&buffers.0), opened(&buffers.1));
    gix::diff::tree(before, after, state, objects, &mut recorder).ok()?;
    let mut paths: Vec<String> = recorder
        .records
        .into_iter()
        .filter_map(|change| match change {
            Change::Addition {
                entry_mode, path, ..
            } if entry_mode.is_blob() => Some(path),
            Change::Modification {
                previous_entry_mode,
                previous_oid,
                entry_mode,
                oid,
                path,
            } if entry_mode.is_blob()
                && (!previous_entry_mode.is_blob() || previous_oid != oid) =>
            {
                Some(path)
            }
            Change::Addition { .. } | Change::Deletion { .. } | Change::Modification { .. } => None,
        })
        .filter_map(|path| path.to_str().ok().map(str::to_owned))
        .collect();
    paths.sort_unstable();
    Some(paths)
}
