// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository's newest: the file `newest` of its folder names the tree
//! whose pack a tree that no run wrote starts from, by content id alone.
//! A run that read every file of its tree names it when it writes a pack;
//! any other run of a tree, whether it read a part, changed nothing or took
//! its graph, names it only where the newest names no pack that the folder
//! still holds, as where only parts were written, or after a prune. Whether
//! another tree's pack is held is not asked.

use super::folder::{NEWEST, PACK};
use super::opened::Opened;
use super::pack::{LARGEST, Pack};

/// Returns the name of the tree that the newest of the repository whose
/// folder is `folder` names: 32 hexadecimal digits, or none.
fn named(folder: &Opened) -> Option<String> {
    let name = folder.bounded(NEWEST, 33)?;
    let named = name.len() == 32 && name.iter().all(u8::is_ascii_hexdigit);
    String::from_utf8(name).ok().filter(|_| named)
}

/// Returns the newest pack of the repository whose folder is `folder`.
pub(super) fn newest(folder: &Opened) -> Option<Pack> {
    let name = named(folder)?;
    Pack::read(folder.bounded(&format!("{name}{PACK}"), LARGEST)?)
}

/// Names `tree`, whose pack a run has just written or read, or whose graph
/// it took, the newest of the repository whose folder is `folder`, where
/// its newest names no pack that the folder still holds.
pub(super) fn seeded(folder: &Opened, tree: &str) {
    let held = named(folder).is_some_and(|name| folder.holds(&format!("{name}{PACK}")));
    if !held {
        let _ = folder.whole(NEWEST, tree.as_bytes());
    }
}
