// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a change touches, every path that it touches (2.1 of `docs/spec/impact.md`), and the digest of each that a working tree holds.

use std::collections::{BTreeMap, BTreeSet};

use facts::ContentId;
use impact::{Touch, Touches};
use ports::{Changes, Entry, Standing, Stands, Tree, TreePath, edited};

use crate::build::Said;

/// Returns the path of each file that one of two codebases holds and the
/// other lacks, or that the two hold with other bytes once each CRLF is read
/// as LF: the head's, `tree` and what `said` says of it, and the base's,
/// `base` and what `was` says. Each file was read when its graph was built,
/// or for the key of a graph kept, so a file whose content id is the same on
/// both is read no more. Every file of a codebase has one, since a graph is
/// kept only with the content id of each file that it read. Nor is one read
/// that stands at one path of both trees and that `changed` lacks, the paths
/// that the two hold otherwise, in their order: its line ends alone differ,
/// which the comparison of the trees has read.
pub(crate) fn touched<H: Tree, B: Tree>(
    (tree, said): (&H, &Said),
    (base, was): (&B, &Said),
    changed: &[TreePath],
) -> BTreeSet<String> {
    let (ours, theirs) = (said.files(), was.files());
    let paths: BTreeSet<&str> = ours.keys().chain(theirs.keys()).copied().collect();
    paths
        .into_iter()
        .filter(|path| match (ours.get(path), theirs.get(path)) {
            (Some(of), Some(then)) => {
                let same = said.contents.get(*of) == was.contents.get(*then)
                    || (of == then && changed.binary_search(of).is_err());
                !same && edited((tree, of), (base, then))
            }
            (None, _) | (_, None) => true,
        })
        .map(str::to_owned)
        .collect()
}

/// Returns `changes` without the path `left`, where one is given: a file
/// that the change does not touch whatever stands there.
pub(crate) fn without(mut changes: Changes, left: Option<&str>) -> Changes {
    let Some(left) = left else {
        return changes;
    };
    let other = |path: &TreePath| path.text() != Some(left);
    changes.added.retain(other);
    changes.removed.retain(other);
    changes.changed.retain(other);
    changes
        .moved
        .retain(|moved| other(&moved.from) && other(&moved.to));
    changes
}

/// Returns each folder below the top that `entries` stand in.
pub(crate) fn folders(entries: &[Entry]) -> BTreeSet<String> {
    let mut folders = BTreeSet::new();
    for entry in entries {
        let Some(path) = entry.path.text() else {
            continue;
        };
        let mut at = path;
        while let Some((folder, _)) = at.rsplit_once('/') {
            if !folders.insert(folder.to_owned()) {
                break;
            }
            at = folder;
        }
    }
    folders
}

/// Returns the path of each entry of `entries` at which another repository's
/// tree stands.
pub(crate) fn nested(entries: &[Entry]) -> impl Iterator<Item = String> {
    let nested = entries
        .iter()
        .filter(|entry| entry.stands == Stands::Nested);
    nested.filter_map(|entry| entry.path.text().map(str::to_owned))
}

/// Returns every path that a change touches, as `changes` tells it, each
/// with how: a file of either codebase, `said`'s of the head and `was`'s of
/// the base, where `touched` holds it, so that one whose bytes differ only
/// by CRLF is not; any other path that the two trees list differently, a
/// move as a path removed and one added, a path that is no text apart,
/// spelled as the tree escapes it. `held` gives the folders of the head and
/// of the base, where a list matters; where it does not, a path's own
/// folder is the one whose entries it touches.
pub(crate) fn touches(
    changes: &Changes,
    (touched, said, was): (&BTreeSet<String>, &Said, &Said),
    (here, there): (Option<&BTreeSet<String>>, Option<&BTreeSet<String>>),
) -> Touches {
    let (ours, theirs) = (said.files(), was.files());
    let read = |path: &TreePath| path.text().map(str::to_owned);
    let moved = changes.moved.iter();
    let listed = [
        (&changes.changed, Touch::Edited),
        (&changes.added, Touch::Added),
        (&changes.removed, Touch::Removed),
    ];
    let listed = listed
        .into_iter()
        .flat_map(|(paths, touch)| paths.iter().map(move |path| (path, touch)));
    let both = moved.flat_map(|moved| [(&moved.from, Touch::Removed), (&moved.to, Touch::Added)]);
    let all: Vec<(&TreePath, Touch)> = listed.chain(both).collect();
    let escaped = all
        .iter()
        .filter(|(path, _)| path.text().is_none())
        .map(|(path, _)| path.to_string());
    let escaped: Vec<String> = escaped.collect();
    let others = all
        .into_iter()
        .filter_map(|(path, touch)| Some((read(path)?, touch)));
    let others = others.filter(|(path, _)| {
        !ours.contains_key(path.as_str()) && !theirs.contains_key(path.as_str())
    });
    let python = touched.iter().map(|path| {
        let touch = match (
            ours.contains_key(path.as_str()),
            theirs.contains_key(path.as_str()),
        ) {
            (true, true) => Touch::Edited,
            (true, false) => Touch::Added,
            (false, _) => Touch::Removed,
        };
        (path.clone(), touch)
    });
    let held = |folder: &str, touch: Touch| match (touch, here, there) {
        (Touch::Added, _, Some(base)) => base.contains(folder),
        (Touch::Removed, Some(head), _) => head.contains(folder),
        _ => true,
    };
    Touches::new(python.chain(others), held).with_escaped(escaped)
}

/// Returns each of `changed` at which the head's answer read bytes, with
/// the SHA-256 of those bytes: at the path itself, or through a link that
/// the tree is read through (1.33 of `docs/spec/graph.md`), as `standing`,
/// the head's files once its links are read through, gives the file whose
/// bytes stand there. Those of a file of the codebase are the bytes that
/// the head was read from, which `said` keeps, so that the digest is of
/// what the answer was made of; those of any other file, or of one whose
/// content id `said` lacks, are read from `tree`, the head, through that
/// file. A path at which the tree reads nothing, as a removed file, a link
/// that leads outside the tree or nowhere, or a nested tree, is left out,
/// and so is one whose file cannot be read.
pub(crate) fn digests<T: Tree>(
    tree: &T,
    (standing, said): (&[Standing<'_>], &Said),
    changed: &[String],
) -> BTreeMap<String, [u8; 32]> {
    let stands: BTreeMap<&str, &TreePath> = standing
        .iter()
        .filter_map(|file| Some((file.path.text()?, file.bytes_of)))
        .collect();
    changed
        .iter()
        .filter_map(|path| {
            let of = stands.get(path.as_str())?;
            let read = || Some(*ContentId::of(&tree.bytes(of).ok()?).bytes());
            let digest = said.contents.get(*of).copied().or_else(read)?;
            Some((path.clone(), digest))
        })
        .collect()
}
