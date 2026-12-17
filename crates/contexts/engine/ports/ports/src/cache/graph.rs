// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a tree's graph is kept under, beside the tree's place.

use facts::{ContentId, Extractor};

/// Names what a tree's graph is kept under, beside the tree's place: the
/// extractor whose facts were linked, the digest of every other input of
/// linking that is not the tree itself, its context, and how much of the
/// codebase's files were read for it, its extent.
///
/// A graph kept under one key is never given for another. A place keeps
/// one graph of each extent, so that a graph of a part of the codebase
/// never takes the place of the whole one's, nor the reverse. What the
/// tree holds, and so whether the graph kept is still the tree's, is the
/// run's to keep beside the graph and to judge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GraphKey {
    /// The extractor whose facts were linked.
    pub extractor: Extractor,
    /// The digest of every other input of linking that is not the tree.
    pub context: ContentId,
    /// How much of the codebase's files were read for the graph.
    pub extent: Extent,
}

/// Says how much of a codebase's files a graph was linked from the facts
/// of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Extent {
    /// Every file's facts.
    Whole,
    /// The facts of a part of the files, every other file standing with
    /// none: which part, the context says.
    Part,
}
