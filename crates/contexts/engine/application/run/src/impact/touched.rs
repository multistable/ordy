// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a change touches, and every path that it touches (2.1 of `docs/spec/impact.md`).

use std::collections::BTreeSet;

use impact::{Touch, Touches};
use ports::{Changes, Tree, TreePath};

use crate::build::Said;
use crate::resolve::edited;

/// Returns the path of each file that one of two codebases holds and the
/// other lacks, or that the two hold with other bytes once each CRLF is read
/// as LF: the head's, `tree` and what `said` says of it, and the base's,
/// `base` and what `was` says. Each file was read when its graph was built,
/// or for the key of a graph kept, so a file whose content id is the same on
/// both is read no more. Every file of a codebase has one, since a graph is
/// kept only with the content id of each file that it read.
pub(crate) fn touched<H: Tree, B: Tree>(
    (tree, said): (&H, &Said),
    (base, was): (&B, &Said),
) -> BTreeSet<String> {
    let (ours, theirs) = (said.files(), was.files());
    let paths: BTreeSet<&str> = ours.keys().chain(theirs.keys()).copied().collect();
    paths
        .into_iter()
        .filter(|path| match (ours.get(path), theirs.get(path)) {
            (Some(of), Some(then)) => {
                let same = said.contents.get(*of) == was.contents.get(*then);
                !same && edited((tree, of), (base, then))
            }
            (None, _) | (_, None) => true,
        })
        .map(str::to_owned)
        .collect()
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
