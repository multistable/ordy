// SPDX-License-Identifier: MIT OR Apache-2.0
//! The ways in which the caches that `planted.rs` holds lie, one at a time.

/// Names one way in which a cache lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lie {
    /// It lies in no way.
    None,
    /// It says that it wrote, and keeps nothing.
    ForgetsWrites,
    /// It writes what it read beside what the run kept.
    KeepsWhatWasNotUsed,
    /// It gives the facts kept for a path whatever stamp is asked.
    TrustsAnyStamp,
    /// It gives what the run itself kept.
    ReadsBackItsOwnKeeps,
    /// It says that it wrote when the run kept what it read.
    SaysWrittenWhenUnchanged,
    /// It starts a tree that no run wrote from the newest tree of any
    /// repository.
    SeedsFromAnyRepository,
    /// It keeps every extractor's facts as one.
    IgnoresTheExtractor,
    /// It starts a tree that no run wrote with the stamps of another.
    SeedsStamps,
    /// It starts a tree that no run wrote from the oldest tree of its
    /// repository.
    SeedsFromTheOldest,
    /// It keeps only what the thread that made it keeps.
    KeepsOnlyItsOwnThread,
    /// It reads what was damaged.
    ReadsDamage,
    /// It writes nothing once damaged.
    StaysDamaged,
    /// It says that it wrote when it was closed to writing.
    SaysWrittenWhenClosed,
    /// It drops what was kept when it was closed to writing.
    DropsWhenClosed,
    /// It trusts every stamp equal to the one kept, settled or not.
    TrustsEveryEqualStamp,
    /// It trusts a stamp whose file was changed before the run that kept
    /// it began, with no margin.
    TrustsWithinTheTick,
    /// It trusts a stamp whose file was changed after the run that asks
    /// began.
    TrustsTheFuture,
    /// It says that nothing changed when the run kept what it read, with
    /// stamps that it did not trust.
    UnchangedOverUnsettledStamps,
    /// It gives the facts kept with a stamp for whichever path is asked.
    IgnoresThePath,
    /// It keeps nothing again by a stamp.
    ForgetsStampedKeeps,
    /// It starts a tree that no run wrote from a tree whose last run read
    /// a part of its files.
    StartsTreesFromAPart,
    /// It never starts a tree that no run wrote from a tree whose last run
    /// read a part of its files, even where no tree was written whole.
    NeverStartsTreesFromAPart,
    /// It starts a tree that no run wrote from the facts of every tree of
    /// its repository.
    StartsTreesFromEveryTree,
    /// It keeps a path's facts again by any stamp asked, trusted or not.
    KeepsAgainByAnyStamp,
    /// It says that it kept a graph, and keeps none.
    ForgetsGraphs,
    /// It gives a place's graph whatever key is asked.
    IgnoresTheGraphKey,
    /// It keeps one graph for each repository, whichever tree is asked.
    KeepsGraphsByRepository,
    /// It gives a graph kept under a key of one extent for the key of the
    /// other.
    IgnoresTheExtent,
    /// It says that it kept a memory of folders, and keeps none.
    ForgetsFolders,
    /// It keeps one memory of folders for each repository, whichever tree
    /// is asked.
    KeepsFoldersByRepository,
    /// It keeps every extractor's memory of folders as one.
    FoldersOfAnyExtractor,
    /// It says that it kept a recording, and keeps none.
    ForgetsRecordings,
    /// It keeps one recording for each repository, whichever tree is asked.
    KeepsRecordingsByRepository,
    /// It keeps every extractor's recording as one.
    RecordingsOfAnyExtractor,
    /// It gives the recording kept whatever key it is asked by.
    RecordingsOfAnyKey,
    /// It gives a recording of its own where no run kept one.
    RecordingsWhereNoneWasKept,
    /// It keeps the first recording of a place, and none after it.
    KeepsTheFirstRecording,
}
