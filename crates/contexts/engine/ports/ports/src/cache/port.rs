// SPDX-License-Identifier: MIT OR Apache-2.0
//! The traits of a cache: [`Caches`], which gives the cache of a tree's
//! place and keeps the tree's graph, and [`Cache`], what an earlier run
//! kept there of each file.

use std::path::Path;

use facts::{ContentId, Extractor};
use impact::Recording;

use super::graph::GraphKey;
use super::kept::{Kept, Stored};
use crate::tree::{Place, Stamp, TreePath};

/// Gives the cache of the tree at a place.
pub trait Caches {
    /// The cache of one place.
    type Cache: Cache;

    /// Returns the cache of the tree at `place` for the facts that
    /// `extractor` reads: what the last run of that place kept, or, where
    /// no run of it kept anything, the facts that the newest of its
    /// repository's trees kept, with no stamp; and nothing where nothing
    /// that was kept can be read. The newest is the tree last written by
    /// [`Cache::write`]; where there is none, or its facts are no longer
    /// kept, it is the tree of the next run, though that run wrote by
    /// [`Cache::write_part`]. The cache of one repository is never read
    /// for another's, nor what one extractor read for another. Returns none
    /// where these caches keep nothing: where they have no folder, or one
    /// that is not the user's own.
    fn at(&self, place: &Place, extractor: Extractor) -> Option<Self::Cache>;

    /// Returns when the run that these caches are given to began, in
    /// nanoseconds since the Unix epoch: what a stamp that a run keeps
    /// beside a graph is trusted against, as [`Stamp::settled`] says.
    fn begun(&self) -> i128;

    /// Returns the bytes of the graph that the last run of the tree at
    /// `place` kept under `key`: none where no run kept one, where it was
    /// kept under another key, or where what was kept cannot be read.
    /// Reading it refreshes what is kept of the place as an unchanged
    /// write does, so that a tree answered from its graph keeps its facts.
    fn graph(&self, place: &Place, key: &GraphKey) -> Option<Vec<u8>>;

    /// Keeps `graph`, the bytes of a tree's graph, for the next run of the
    /// tree at `place`, under `key`, in the place of any graph kept for it,
    /// and says what the write did: a write that fails refuses nothing, and
    /// the next run reads what an earlier run kept, or nothing.
    fn keep_graph(&self, place: &Place, key: &GraphKey, graph: &[u8]) -> Stored;

    /// Returns the bytes of the memory of its folders that the last run of
    /// the tree at `place` kept beside the facts that `extractor` reads,
    /// as [`Tree::memory`](crate::Tree::memory) gave them: none where no
    /// run kept one, or where what was kept cannot be read. What the bytes
    /// hold, and whether a folder in them is still as it was, is the tree's
    /// to judge. Reading it refreshes it as reading a graph does.
    fn folders(&self, place: &Place, extractor: Extractor) -> Option<Vec<u8>>;

    /// Keeps `folders`, the bytes of the memory of a tree's folders, for the
    /// next run of the tree at `place`, beside the facts that `extractor`
    /// reads, in the place of any kept for it, and says what the write did:
    /// a write that fails refuses nothing.
    fn keep_folders(&self, place: &Place, extractor: Extractor, folders: &[u8]) -> Stored;

    /// Returns the recording of a run that the last run of the tree at
    /// `place` kept beside the facts that `extractor` reads, under `key`,
    /// what the caller keeps it by: none where no run kept one, where it
    /// was kept under another key or cannot be read, and by default.
    /// Reading it refreshes it as reading a graph does.
    fn recording(&self, place: &Place, extractor: Extractor, key: &[u8]) -> Option<Recording> {
        let _ = (place, extractor, key);
        None
    }

    /// Keeps `recording` under `key` for the next run of the tree at
    /// `place`, beside the facts that `extractor` reads, in the place of
    /// any kept for it, and says what the write did: a write that fails
    /// refuses nothing. By default nothing is kept.
    fn keep_recording(
        &self,
        place: &Place,
        extractor: Extractor,
        key: &[u8],
        recording: &Recording,
    ) -> Stored {
        let _ = (place, extractor, key, recording);
        Stored::NotWritten("these caches keep no recording".to_owned())
    }

    /// Returns the cache of the fixed revisions of the repository that
    /// `repository` names, as a [`Place`] names it, for the facts that
    /// `extractor` reads: what the last run of any of its fixed revisions
    /// kept, each path with its stamp, beside the facts that the last run
    /// of any tree of the repository kept, by content id alone. Its write
    /// keeps the facts that it made and no other pack holds, and every
    /// path, for the next run of a fixed revision of the repository, and
    /// changes nothing that a working tree's run reads. None where these
    /// caches keep nothing, as [`Caches::at`] says, and by default.
    fn of_revisions(&self, repository: &Path, extractor: Extractor) -> Option<Self::Cache> {
        let _ = (repository, extractor);
        None
    }

    /// Returns the bytes of the graph that a run kept under `key` for the
    /// fixed revisions of the repository `repository` whose files the
    /// history holds under `files` ([`Tree::files_id`](crate::Tree::files_id)):
    /// none where none was kept, where it was kept under another key, or
    /// where what was kept cannot be read, and by default. Reading it
    /// makes it the one read most recently of its repository's.
    fn revision_graph(&self, repository: &Path, files: &str, key: &GraphKey) -> Option<Vec<u8>> {
        let _ = (repository, files, key);
        None
    }

    /// Keeps `graph` under `key` for the fixed revisions of the repository
    /// `repository` whose files the history holds under `files`, in the
    /// place of any kept for them, as the one read most recently of its
    /// repository's, and says what the write did: a write that fails
    /// refuses nothing. Of a repository's graphs of fixed revisions, the
    /// [`REVISIONS_KEPT`] read most recently are kept, and every other is
    /// let go. By default nothing is written.
    fn keep_revision_graph(
        &self,
        repository: &Path,
        files: &str,
        key: &GraphKey,
        graph: &[u8],
    ) -> Stored {
        let _ = (repository, files, key, graph);
        Stored::NotWritten("these caches keep no graph of a fixed revision".to_owned())
    }
}

/// How many graphs of fixed revisions a repository keeps: the eight read
/// most recently, so that a base, its last few predecessors and the
/// branches beside it stay at hand, at about 8 MB each on a codebase of
/// 20,000 files.
pub const REVISIONS_KEPT: usize = 8;

/// Is what an earlier run kept of one tree, read from several threads at
/// once, and what this run keeps of it for the next.
///
/// What a run keeps is never read back by that run: it is the next run's.
/// What is kept is a cache: a run that reads nothing from it gives the same
/// answer, and so does one whose cache cannot be read or written.
pub trait Cache: Sync {
    /// Returns the facts, as the codec's bytes, that were kept for the file
    /// at `path` with the stamp `stamp`, whose header states the content id
    /// of the file's bytes: none where none were, or where the stamp was
    /// kept otherwise or for another path, or where it is not trusted: not
    /// settled, as [`Stamp::settled`] says, between the start of the run
    /// that kept it and the start of this one.
    fn by_stamp(&self, path: &TreePath, stamp: &Stamp) -> Option<&[u8]>;

    /// Returns the facts, as the codec's bytes, that were kept for a file
    /// whose bytes have the content id `content`, at any path.
    fn by_content(&self, content: &ContentId) -> Option<&[u8]>;

    /// Keeps, for the next run, the facts of the file at `path`, whose
    /// bytes have the content id `content`, with its stamp where the tree
    /// gave one: those given, or those that this cache gave for `content`.
    fn keep(&self, path: &TreePath, stamp: Option<Stamp>, content: ContentId, facts: Kept);

    /// Keeps again, for the next run, the facts that were kept for the
    /// file at `path` with the stamp `stamp`, where this cache trusts it as
    /// [`Cache::by_stamp`] does, without the facts being read or the file's
    /// bytes asked; and keeps nothing where it does not, so that a run
    /// that reads no file leaves the facts of those unchanged for the next
    /// run that reads them.
    fn keep_stamped(&self, path: &TreePath, stamp: Stamp);

    /// Writes what this run kept, and nothing else, for the next run of
    /// the place: facts that no path of this run kept are dropped. Where
    /// that is what was read and every stamp kept is trusted, nothing is
    /// written; a stamp kept again that was not trusted is written anew,
    /// with this run's start, so that the next run trusts it.
    fn write(self) -> Stored
    where
        Self: Sized;

    /// Writes what this run kept as [`Cache::write`] does, for a run that
    /// read a part of its tree's files: its tree is made the newest of its
    /// repository, which a tree that no run wrote starts from, only where
    /// there is none, or its facts are no longer kept. So such a tree does
    /// not lose the facts of the files that the part leaves out while the
    /// newest holds them, and does not start from nothing where none does.
    fn write_part(self) -> Stored
    where
        Self: Sized;
}
