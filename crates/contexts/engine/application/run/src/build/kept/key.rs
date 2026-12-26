// SPDX-License-Identifier: MIT OR Apache-2.0
//! The key that a run keeps its graph under: the context, every input of linking that is not the tree, and what the tree holds, every entry, the content id of each file whose bytes linking reads, and the ignore rules that the tree read.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, Ordering};

use encoded::Writer;
use facts::{ContentId, Extractor};
use graph::{LINKER, LazyMode};
use ports::{Entry, Extent, GraphKey, Stands, Tree, TreePath};

use super::record::{Record, Row};
use crate::build::facts::{Hashed, Read};
use crate::build::readers::Readers;
use crate::build::reads::Reads;
use crate::build::threads::Threads;

/// Each path whose bytes linking reads, with the content id of its bytes, in the order of the paths.
pub(crate) type Contents<'t> = Vec<(&'t TreePath, [u8; 32])>;

/// The lazy mode that a run links under.
pub(crate) const LAZY: LazyMode = LazyMode::Normal;

/// The stack of the thread that asks stamps beside the thread that asks: 256 KiB, for a call of the system alone.
const STACK: usize = 256 << 10;

/// The most threads that ask the stamps of the files that linking reads: two.
///
/// A stamp is one call of the system, and the calls of many threads at once cost more system time than they save in wall time. Measured on a warm run of an unchanged tree, five runs each, the rest of the run on every thread, at a load of 42 to 47 on a machine of 18 cores: home-assistant (20,686 Python files) took 0.25 s user+sys at the median on one thread, 0.28 on two, 0.31 on four and 0.53 on all, with a wall of 0.79, 0.38, 0.39 and 0.40 s; airflow (8,697 Python files) took 0.17, 0.17, 0.19 and 0.28 s, with a wall of 0.20, 0.19, 0.17 and 0.16 s. Two gives the least user+sys of those whose wall is within half again of the least.
const STAMPING: NonZeroUsize = NonZeroUsize::MIN.saturating_add(1);

/// Holds every input of linking that is not the tree, which the key's context digests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Context<'g> {
    /// The version of the snapshot's layout, its major and its minor.
    pub(crate) layout: (u32, u32),
    /// The version of the facts' codec, its major and its minor.
    pub(crate) codec: (u32, u32),
    /// Linking's number.
    pub(crate) linker: u32,
    /// The extractor whose facts are linked.
    pub(crate) extractor: Extractor,
    /// The number of the reader of projects' files.
    pub(crate) reader: u32,
    /// The lazy mode that the codebase is linked under.
    pub(crate) lazy: LazyMode,
    /// The roots given, in their order.
    pub(crate) given: &'g [String],
    /// Which files' facts the build reads.
    pub(crate) reads: Reads<'g>,
}

impl<'g> Context<'g> {
    /// Returns the inputs of a run that links the facts of `extractor`, with the readings of the reader numbered `reader`, under the roots `given`, every file's facts read: those, with this build's versions of the snapshot's layout and of the facts' codec, `LINKER` and `LAZY`.
    pub(crate) const fn now(extractor: Extractor, reader: u32, given: &'g [String]) -> Self {
        Self {
            layout: (graph::VERSION.major, graph::VERSION.minor),
            codec: (facts::VERSION.major, facts::VERSION.minor),
            linker: LINKER,
            extractor,
            reader,
            lazy: LAZY,
            given,
            reads: Reads::Every,
        }
    }

    /// Returns these inputs, the facts of the files that `reads` holds read alone.
    pub(crate) const fn reading(self, reads: Reads<'g>) -> Self {
        Self { reads, ..self }
    }

    /// Returns the key's context: the extractor, and the digest of every input, the roots given in their order, and the folders of the root packages where the build reads the files that they may hold alone: a build that reads every file adds nothing, so that its key is the one that a build before the reading of a part kept, a part's key is never a whole one's, and that of guards told by their names is neither's, every list in the digest standing after its count; and its extent, a part's where the build reads a part, so that a part's graph is never given for the whole one's.
    pub(crate) fn key(&self) -> GraphKey {
        let mut material = Writer::default();
        material.run(b"ordy graph");
        for (major, minor) in [self.layout, self.codec] {
            material.u32(major);
            material.u32(minor);
        }
        material.u32(self.linker);
        material.u32(self.extractor.number());
        material.u32(self.reader);
        material.byte(match self.lazy {
            LazyMode::Normal => 0,
            LazyMode::All => 1,
        });
        material.count(self.given.len());
        for root in self.given {
            material.run(root.as_bytes());
        }
        match self.reads {
            Reads::Every => {}
            Reads::Packages(packages) | Reads::Named(packages) => {
                material.run(b"packages");
                material.count(packages.folders().len());
                for folder in packages.folders() {
                    material.run(folder.as_bytes());
                }
            }
        }
        if let Reads::Named(_) = self.reads {
            material.run(b"by name");
        }
        GraphKey {
            extractor: self.extractor,
            context: ContentId::of(material.bytes()),
            extent: match self.reads {
                Reads::Every => Extent::Whole,
                Reads::Packages(_) | Reads::Named(_) => Extent::Part,
            },
        }
    }
}

/// Returns the key's context for a graph linked by this build from the facts of `extractor`, with the readings of the reader numbered `reader`, under the roots `given`, every file's facts read, as [`Context::now`] and [`Context::key`] give it: what the tests ask of a whole build.
#[cfg(test)]
pub(crate) fn context(extractor: Extractor, reader: u32, given: &[String]) -> GraphKey {
    context_reading(extractor, reader, given, Reads::Every)
}

/// Returns the key's context of [`context`], the facts of the files that `reads` holds read alone.
pub(crate) fn context_reading(
    extractor: Extractor,
    reader: u32,
    given: &[String],
    reads: Reads<'_>,
) -> GraphKey {
    Context::now(extractor, reader, given).reading(reads).key()
}

/// Returns the key of a graph kept under `context` for a tree that lists `entries`, in their order, whose files that linking reads hold the bytes of the content ids `contents`, in the order of their paths, and whose ignore rules are `rules`, as the tree's [`Tree::rules_read`] gives them: the digest of the context, of each entry's path and what stands there, a link with its target, of each path with its content id, and of the rules.
pub(crate) fn key(
    context: &GraphKey,
    entries: &[Entry],
    contents: &[(&TreePath, [u8; 32])],
    rules: &[u8],
) -> [u8; 32] {
    let mut material = Writer::with_capacity(entries.len() * 64 + contents.len() * 96);
    material.extend(context.context.bytes());
    material.count(entries.len());
    for entry in entries {
        material.run(entry.path.as_bytes());
        match &entry.stands {
            Stands::File => material.byte(0),
            Stands::Link(target) => {
                material.byte(1);
                material.run(target);
            }
            Stands::Nested => material.byte(2),
        }
    }
    material.count(contents.len());
    for (path, content) in contents {
        material.run(path.as_bytes());
        material.extend(content);
    }
    material.run(rules);
    *ContentId::of(material.bytes()).bytes()
}

/// Holds the content ids of the files that linking reads, as a run finds them for its key, and what it read for them.
#[derive(Debug)]
pub(crate) struct Found<'t> {
    /// Each path with the content id of its bytes, in their order; none where a file's bytes cannot be read, or where a file was left unread once one differed.
    pub(crate) contents: Option<Contents<'t>>,
    /// Each file read for its content id, with what it gave.
    pub(crate) read: Read<'t>,
}

/// Returns the content id of the bytes of each of `needed`, in their order, as the tree `tree` holds them now, and each file read for it: a path whose row in `record` holds the stamp that the tree gives it, settled between the start of the run that kept the record and `now`, as the stamp says, is not read, each stamp asked once, as [`stamped`] asks it, on the thread that asks and one of its own; any other is read and its bytes hashed, on `readers`, each once, until one file's bytes are not those that the record holds for its path, which settles that the key differs: no reader reads a file after that, and the build reads those left once each. A file read keeps its bytes where they are not those that the record holds for its path, or where it is one of `projects`, the projects' files, which a reading needs again: what a run that misses the graph reads them for. No content ids where a file's bytes cannot be read, or where a file was left unread once one differed.
pub(crate) fn contents<'t>(
    tree: &(impl Tree + Sync),
    record: &Record,
    needed: &[&'t TreePath],
    projects: &BTreeSet<&TreePath>,
    now: i128,
    readers: &Readers,
) -> Found<'t> {
    // Each stamp is asked once, on two threads at most and on none of the readers: a tree may ask the system for it, and a run whose stamps are all settled reads no file.
    let settled = |path: &TreePath| -> Option<[u8; 32]> {
        let stamp = tree.stamp(path)?;
        let row = record.row(path.as_bytes())?;
        (row.stamp == Some(stamp) && stamp.settled(record.begun, now)).then_some(row.content)
    };
    let asked = stamped(needed, readers.threads(), &settled);
    let kept: Vec<Option<[u8; 32]>> = needed
        .iter()
        .map(|path| asked.get(path).copied().flatten())
        .collect();
    let unsettled: Vec<&'t TreePath> = needed
        .iter()
        .zip(&kept)
        .filter_map(|(path, kept)| kept.is_none().then_some(*path))
        .collect();
    // A file whose bytes are not its row's settles that the key differs: the files that no reader has reached are left to the build, which reads each once. Where the system gives no reader, none is hashed, and the build says why.
    let differs = AtomicBool::new(false);
    let hashed = readers
        .each(&unsettled, &|path| {
            if differs.load(Ordering::Relaxed) {
                return None;
            }
            let bytes = tree.bytes(path).ok()?;
            let content = ContentId::of(&bytes);
            let row = record.row(path.as_bytes());
            let same = row.is_some_and(|row| row.content == *content.bytes());
            if !same {
                differs.store(true, Ordering::Relaxed);
            }
            let needs = !same || projects.contains(path);
            Some(Hashed {
                content,
                bytes: needs.then_some(bytes),
            })
        })
        .unwrap_or_default();
    let read: Read<'t> = hashed
        .into_iter()
        .filter_map(|(path, hashed)| Some((path, hashed?)))
        .collect();
    let contents = needed
        .iter()
        .zip(kept)
        .map(|(path, kept)| {
            let content = kept.or_else(|| read.get(path).map(|hashed| *hashed.content.bytes()));
            Some((*path, content?))
        })
        .collect();
    Found { contents, read }
}

/// Returns what `ask` gives of each of `needed`, by its path, asked on [`STAMPING`] threads at most, and on one where `threads` is one: the thread that asks takes the second half of `needed` and a thread of its own of [`STACK`] the first, so that a run whose stamps are all settled starts one thread and makes no readers; where the system refuses that thread, the thread that asks takes both.
fn stamped<'t, R: Send>(
    needed: &[&'t TreePath],
    threads: Threads,
    ask: &(dyn Fn(&TreePath) -> R + Sync),
) -> BTreeMap<&'t TreePath, R> {
    let every = |paths: &[&'t TreePath]| -> Vec<(&'t TreePath, R)> {
        paths.iter().map(|path| (*path, ask(path))).collect()
    };
    let apart = if threads.min(Threads::new(STAMPING)).get() > 1 {
        needed.len() / 2
    } else {
        0
    };
    let (theirs, ours) = needed.split_at(apart);
    std::thread::scope(|scope| {
        let other = (!theirs.is_empty())
            .then(|| {
                std::thread::Builder::new()
                    .stack_size(STACK)
                    .spawn_scoped(scope, || every(theirs))
                    .ok()
            })
            .flatten();
        let mut asked: BTreeMap<&'t TreePath, R> = every(ours).into_iter().collect();
        let theirs = match other {
            Some(other) => other
                .join()
                .unwrap_or_else(|stopped| std::panic::resume_unwind(stopped)),
            None => every(theirs),
        };
        asked.extend(theirs);
        asked
    })
}

/// Returns the table of `needed`, in their order: each path with the content id that `contents` gives it and the stamp that `tree` gives it; none where `contents` gives a path none.
pub(crate) fn table(
    tree: &impl Tree,
    needed: &[&TreePath],
    contents: &BTreeMap<&TreePath, [u8; 32]>,
) -> Option<Vec<Row>> {
    needed
        .iter()
        .map(|path| {
            Some(Row {
                path: path.as_bytes().to_vec(),
                content: *contents.get(path)?,
                stamp: tree.stamp(path),
            })
        })
        .collect()
}
