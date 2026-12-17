// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each file of a codebase read ahead: its facts, from the tree's cache where an earlier run kept them, else from its bytes, on the engine's readers; and what a file read before gave, its content id and, where they are kept, its bytes, so that no file is read twice.

use std::collections::BTreeMap;
use std::sync::Mutex;

use facts::{ContentId, Extractor, Facts};
use ports::{Cache, Kept, Parser, Tree, TreeError, TreePath};

use super::readers::{NoReader, Readers};

/// Holds what a file read before its facts are asked gave: the content id of its bytes, and the bytes, where they are kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Hashed {
    /// The content id of its bytes.
    pub(crate) content: ContentId,
    /// Its bytes, where they are kept.
    pub(crate) bytes: Option<Vec<u8>>,
}

/// Each file read before its facts are asked, by the path at which the tree lists it, with what it gave.
pub(crate) type Read<'t> = BTreeMap<&'t TreePath, Hashed>;

/// Returns the facts that `kept` holds, as the codec's bytes, where they
/// are read whole and state `extractor` and, where it is given, the
/// content id `content`: what a cache gave is taken only so.
pub(super) fn taken(
    kept: &[u8],
    extractor: Extractor,
    content: Option<ContentId>,
) -> Option<Facts> {
    let facts = Facts::decode(kept).ok()?;
    let ours = facts.header.extractor == extractor
        && content.is_none_or(|content| facts.header.content == content);
    ours.then_some(facts)
}

/// Returns the bytes of the file at `path` of `tree`: `kept`, where they
/// were kept, else those that the tree gives.
///
/// # Errors
///
/// The tree's refusal of the file's bytes.
fn bytes_of(
    tree: &impl Tree,
    path: &TreePath,
    kept: Option<Vec<u8>>,
) -> Result<Vec<u8>, TreeError> {
    match kept {
        Some(bytes) => Ok(bytes),
        None => tree.bytes(path),
    }
}

/// Returns the facts of the file at `path` of `tree`, which `parser`
/// reads, and keeps them in `cache` for the next run: where the file was
/// read before, `hashed`, those kept for its content id, else those that
/// the parser reads from the bytes kept, or from the file read again where
/// none were kept; else those kept for the file's stamp, where the tree
/// gives one and the cache trusts it, without reading the file; else those
/// kept for the content id of its bytes; else those that the parser reads
/// from them. The bytes are let go once its facts are made.
///
/// What the cache gives is taken only where it decodes whole, states the
/// parser's extractor and, where the bytes were read, their content id, so
/// that the facts are the parser's whatever the cache holds.
///
/// # Errors
///
/// The tree's refusal of the file's bytes.
fn kept_or_read(
    tree: &impl Tree,
    parser: &impl Parser,
    cache: Option<&impl Cache>,
    hashed: Option<Hashed>,
    path: &TreePath,
) -> Result<Facts, TreeError> {
    let Some(cache) = cache else {
        let kept = hashed.and_then(|hashed| hashed.bytes);
        return bytes_of(tree, path, kept).map(|bytes| parser.facts(&bytes));
    };
    let extractor = parser.extractor();
    let stamp = tree.stamp(path);
    let (content, bytes) = if let Some(hashed) = hashed {
        (hashed.content, hashed.bytes)
    } else {
        let stamped = stamp.as_ref().and_then(|stamp| cache.by_stamp(path, stamp));
        if let Some(facts) = stamped.and_then(|kept| taken(kept, extractor, None)) {
            cache.keep(path, stamp, facts.header.content, Kept::AsRead);
            return Ok(facts);
        }
        let bytes = tree.bytes(path)?;
        (ContentId::of(&bytes), Some(bytes))
    };
    let kept = cache.by_content(&content);
    if let Some(facts) = kept.and_then(|kept| taken(kept, extractor, Some(content))) {
        cache.keep(path, stamp, content, Kept::AsRead);
        return Ok(facts);
    }
    let facts = parser.facts(&bytes_of(tree, path, bytes)?);
    if let Ok(encoded) = facts.encode() {
        cache.keep(path, stamp, content, Kept::Made(encoded));
    }
    Ok(facts)
}

/// Keeps in `cache`, for the next run, the facts that it holds for the
/// file at `path` of `tree`, which this run does not read: those kept for
/// the file's stamp, where the tree gives one, the cache trusts it and
/// they are `extractor`'s, without reading the file; so that a run that
/// reads a part of a codebase leaves the facts of every other file
/// unchanged since they were kept for the next run that reads it. Facts
/// that the cache does not trust for the stamp are not kept, and the next
/// run that reads the file reads its bytes.
pub(super) fn kept_unread(
    tree: &impl Tree,
    cache: &impl Cache,
    extractor: Extractor,
    path: &TreePath,
) {
    let Some(stamp) = tree.stamp(path) else {
        return;
    };
    let kept = cache.by_stamp(path, &stamp);
    if let Some(facts) = kept.and_then(|kept| taken(kept, extractor, None)) {
        cache.keep(path, Some(stamp), facts.header.content, Kept::AsRead);
    }
}

/// Returns the facts of the file at each of `files`, whose bytes `tree`
/// gives and `parser` reads, or the tree's refusal of its bytes, by its
/// path, each kept in `cache` where one is given; a file that `read` holds
/// was read before, and is not read again where what it gave is enough,
/// and is taken out of `read`, its bytes let go once its facts are made, so
/// that at most one file's bytes for each reader are held beyond those not
/// yet reached; each file is read once, on one of `readers`, as
/// [`Readers::each`] says, whose stack is the one that `parser` states its
/// reading takes, so that the reading holds at the parser's bound of depth.
///
/// # Errors
///
/// [`NoReader`], where the system gave no thread to read on: no file is
/// read.
pub(super) fn ahead<'t>(
    tree: &(impl Tree + Sync),
    parser: &(impl Parser + Sync),
    files: &[&'t TreePath],
    readers: &Readers,
    cache: Option<&impl Cache>,
    read: &mut Read<'_>,
) -> Result<BTreeMap<&'t TreePath, Result<Facts, TreeError>>, NoReader> {
    // Each file read before is moved to its own slot, so that the reader that takes the file takes its bytes, and lets them go with them.
    let slots: BTreeMap<&TreePath, Mutex<Option<Hashed>>> = files
        .iter()
        .filter_map(|path| Some((*path, Mutex::new(Some(read.remove(*path)?)))))
        .collect();
    let one = |path: &TreePath| {
        let hashed = slots
            .get(path)
            .and_then(|slot| slot.lock().ok().and_then(|mut slot| slot.take()));
        kept_or_read(tree, parser, cache, hashed, path)
    };
    readers.each(files, &one)
}
