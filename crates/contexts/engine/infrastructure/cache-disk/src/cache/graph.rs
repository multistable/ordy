// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's graph on disk: the bytes that a run kept, under the context and
//! the extent of their key, in one file beside the tree's pack.
//!
//! The file is its major, four bytes; the context of the key that the
//! graph was kept under, 32 bytes; its extent, one byte, `0` for the whole
//! codebase and `1` for a part; and the graph's bytes, to the file's end,
//! as the run gave them, with whatever seal the run puts in them. Bytes of
//! another major, or kept under another context or extent, are no graph of
//! the key asked. The extractor of the key names the folder, as for the
//! pack.

use ports::{Extent, GraphKey};

/// The major of the files of a graph that this build writes and reads.
const MAJOR: u32 = 2;

/// Where the graph's bytes start: after the major, the context and the
/// extent.
const START: usize = 4 + 32 + 1;

/// Returns the byte that writes `extent`.
const fn extent_byte(extent: Extent) -> u8 {
    match extent {
        Extent::Whole => 0,
        Extent::Part => 1,
    }
}

/// Returns the bytes of the file that keeps `graph` under `key`.
pub(super) fn written(key: &GraphKey, graph: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(START + graph.len());
    bytes.extend(MAJOR.to_le_bytes());
    bytes.extend(key.context.bytes());
    bytes.push(extent_byte(key.extent));
    bytes.extend(graph);
    bytes
}

/// Returns the graph that `bytes`, a file's, keep under `key`; none where
/// they are of another major, or kept under another context or extent.
pub(super) fn read(mut bytes: Vec<u8>, key: &GraphKey) -> Option<Vec<u8>> {
    let major = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?);
    let context = bytes.get(4..START - 1)?;
    let extent = *bytes.get(START - 1)?;
    if major != MAJOR || context != key.context.bytes() || extent != extent_byte(key.extent) {
        return None;
    }
    Some(bytes.split_off(START))
}
