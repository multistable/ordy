// SPDX-License-Identifier: MIT OR Apache-2.0
//! A pack: what one run kept of a tree, in one file. The facts by the
//! content id of a file's bytes, and each path with that content id and
//! its stamp; its head sealed whole, and each file's facts sealed alone,
//! so that the facts of a few files are read without hashing the rest,
//! and each file's facts are checked once, the first time that they are
//! asked, and read unchecked after.
//!
//! A pack is its major, four bytes; the seal of its head, the first eight
//! bytes of the SHA-256 of the major and the head; the head's length,
//! eight bytes; the head: the time at which the run that wrote it began,
//! in nanoseconds since the Unix epoch; the table of the facts, each a
//! content id, a length and the facts' own seal, the first eight bytes of
//! the SHA-256 of the content id and the facts' bytes, in the order of the
//! ids; the table of the paths, each its length and bytes, a content id
//! and a stamp where it has one, in the order of the paths; and then the
//! facts' bytes, one after another in the order of their table, to the
//! pack's end. Every number is little-endian. Bytes of another major,
//! whose head does not hold its seal, or whose tables are out of order or
//! do not end where the head or the bytes do, are no pack; facts that do
//! not hold their own seal are none, and the rest of the pack is read.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::OnceLock;

use encoded::{Cursor, Writer};
use ports::Stamp;
use sha2::{Digest, Sha256};

/// The major of the packs that this build writes and reads: a pack of
/// major 1, sealed whole, is no pack, and the run that meets one reads
/// every file's facts afresh.
const MAJOR: u32 = 2;

/// How many bytes of the SHA-256 seal a pack.
const SEAL: usize = 8;

/// Where the head starts: after the major, the seal and the head's length.
const HEAD: usize = 4 + SEAL + 8;

/// The most bytes that a pack holds, a gibibyte: a run writes no larger
/// pack, and reads none, so that what stands in a pack's place is never
/// read without bound.
pub(super) const LARGEST: u64 = 1 << 30;

/// A content id: the 32 bytes of the SHA-256 of a file's bytes.
pub(super) type Content = [u8; 32];

/// Holds a pack as read: its bytes, and where each of its parts stands in
/// them.
#[derive(Debug, Default)]
pub(super) struct Pack {
    /// The pack's bytes.
    bytes: Vec<u8>,
    /// When the run that wrote it began, in nanoseconds since the Unix
    /// epoch: a stamp of a file changed as late as this is not trusted.
    pub(super) begun: i128,
    /// Each content id kept, with where its facts stand and their own
    /// seal, in the order of the ids.
    facts: Vec<(Content, Range<usize>, [u8; SEAL])>,
    /// Whether each content id's facts hold their own seal, in the order
    /// of `facts`: checked the first time that they are asked, and read
    /// from here after.
    checked: Vec<OnceLock<bool>>,
    /// Each path kept, by where its bytes stand, with its content id and
    /// its stamp, in the order of the paths.
    paths: Vec<(Range<usize>, Content, Option<Stamp>)>,
}

impl Pack {
    /// Returns the pack that `bytes` hold, or none where they hold none:
    /// the head is checked against its seal, and each file's facts only
    /// when they are asked.
    pub(super) fn read(bytes: Vec<u8>) -> Option<Self> {
        let major = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?);
        let seal = bytes.get(4..4 + SEAL)?;
        let length = u64::from_le_bytes(bytes.get(4 + SEAL..HEAD)?.try_into().ok()?);
        let end = HEAD.checked_add(usize::try_from(length).ok()?)?;
        let head = bytes.get(HEAD..end)?;
        if major != MAJOR || seal != sealed(&[&MAJOR.to_le_bytes(), head]) {
            return None;
        }
        let mut at = Cursor::new(&bytes);
        at.skip(HEAD)?;
        let begun = at.i128()?;
        let mut facts = Vec::new();
        for _ in 0..count(&mut at)? {
            facts.push((at.array()?, count(&mut at)?, at.array()?));
        }
        let mut paths = Vec::new();
        for _ in 0..count(&mut at)? {
            let length = count(&mut at)?;
            let path = at.position()..at.position().checked_add(length)?;
            at.skip(length)?;
            let content = at.array()?;
            let stamp = if at.flag()? {
                Some(Stamp::decode(at.array()?))
            } else {
                None
            };
            paths.push((path, content, stamp));
        }
        if at.position() != end {
            return None;
        }
        let mut start = end;
        let facts = facts
            .into_iter()
            .map(|(content, length, seal)| {
                let range = start..start.checked_add(length)?;
                start = range.end;
                Some((content, range, seal))
            })
            .collect::<Option<Vec<_>>>()?;
        let ordered = facts
            .windows(2)
            .all(|pair| matches!(pair, [one, two] if one.0 < two.0));
        let paths_ordered = paths.windows(2).all(|pair| {
            matches!(pair, [one, two] if bytes.get(one.0.clone()) < bytes.get(two.0.clone()))
        });
        let checked = facts.iter().map(|_| OnceLock::new()).collect();
        (ordered && paths_ordered && start == bytes.len()).then_some(Self {
            bytes,
            begun,
            facts,
            checked,
            paths,
        })
    }

    /// Returns the facts kept for `content`: none where none were kept, or
    /// where their bytes do not hold their own seal, which is checked the
    /// first time that they are asked.
    pub(super) fn facts(&self, content: &Content) -> Option<&[u8]> {
        let found = self
            .facts
            .binary_search_by(|(kept, _, _)| kept.cmp(content))
            .ok()?;
        let (_, range, seal) = self.facts.get(found)?;
        let facts = self.bytes.get(range.clone())?;
        let checked = self.checked.get(found)?;
        checked
            .get_or_init(|| *seal == sealed(&[content, facts]))
            .then_some(facts)
    }

    /// Returns the content id and the stamp kept for `path`.
    pub(super) fn path(&self, path: &[u8]) -> Option<(Content, Option<Stamp>)> {
        let found = self
            .paths
            .binary_search_by(|(kept, _, _)| {
                self.bytes.get(kept.clone()).unwrap_or_default().cmp(path)
            })
            .ok()?;
        self.paths
            .get(found)
            .map(|(_, content, stamp)| (*content, *stamp))
    }

    /// Returns how many content ids and paths it keeps.
    pub(super) fn sizes(&self) -> (usize, usize) {
        (self.facts.len(), self.paths.len())
    }

    /// Returns the same pack with no path: what a tree that no run wrote
    /// starts from, by content id alone.
    pub(super) fn without_paths(mut self) -> Self {
        self.paths.clear();
        self
    }
}

/// Returns the bytes of the pack of `facts` and `paths`, written by a run
/// that began at `begun`: none where it would hold more than a pack can
/// count, or more than [`LARGEST`] bytes.
pub(super) fn written(
    begun: i128,
    facts: &BTreeMap<Content, &[u8]>,
    paths: &BTreeMap<Vec<u8>, (Content, Option<Stamp>)>,
) -> Option<Vec<u8>> {
    let size: usize = facts.values().map(|kept| kept.len()).sum();
    let tables = paths.len().saturating_add(facts.len()).saturating_mul(128);
    let mut head = Writer::with_capacity(tables);
    head.i128(begun);
    let count = |count: usize| u32::try_from(count).ok();
    head.u32(count(facts.len())?);
    for (content, kept) in facts {
        head.extend(content);
        head.u32(count(kept.len())?);
        head.extend(&sealed(&[content, kept]));
    }
    head.u32(count(paths.len())?);
    for (path, (content, stamp)) in paths {
        head.u32(count(path.len())?);
        head.extend(path);
        head.extend(content);
        if let Some(stamp) = head.flag(stamp.as_ref()) {
            head.extend(&stamp.encode());
        }
    }
    let head = head.into_bytes();
    let mut writer = Writer::with_capacity(HEAD.saturating_add(head.len()).saturating_add(size));
    writer.u32(MAJOR);
    writer.extend(&sealed(&[&MAJOR.to_le_bytes(), &head]));
    writer.u64(u64::try_from(head.len()).ok()?);
    writer.extend(&head);
    for kept in facts.values() {
        writer.extend(kept);
    }
    let bytes = writer.into_bytes();
    (u64::try_from(bytes.len()).ok()? <= LARGEST).then_some(bytes)
}

/// Returns the seal of `parts`, one after another: the first eight bytes
/// of their SHA-256.
pub(super) fn sealed(parts: &[&[u8]]) -> [u8; SEAL] {
    let digest = parts
        .iter()
        .fold(Sha256::new(), Digest::chain_update)
        .finalize();
    let mut seal = [0; SEAL];
    seal.iter_mut()
        .zip(digest)
        .for_each(|(kept, byte)| *kept = byte);
    seal
}

/// Returns the next count that `at` reads: four bytes, as a pack counts.
fn count(at: &mut Cursor<'_>) -> Option<usize> {
    usize::try_from(at.u32()?).ok()
}
