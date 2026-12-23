// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of one file's bytes another holds, as git measures it: each file cut into spans, each span counted under a hash of its bytes, and the score of one file taken for another, each file read once.

use std::collections::BTreeMap;

use ports::{Tree, TreeError, TreePath, is_binary};

/// The modulus of a span's hash.
const HASH_BASE: u32 = 107_927;

/// The most bytes that one span holds.
const LONGEST: u32 = 64;

/// The score of a file taken whole for another.
pub(super) const MAX_SCORE: u64 = 60_000;

/// The spans of one file's bytes: for each hash of a span, how many bytes
/// the spans of that hash hold, in the order of the hashes; and how many
/// bytes the file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Spans {
    /// Each hash, with how many bytes its spans hold.
    counts: Vec<(u32, u64)>,
    /// How many bytes the file holds.
    size: u64,
}

impl Spans {
    /// Returns the spans of `bytes`. A span ends after a line feed or at
    /// its sixty-fourth byte, and the file's last span at its end; in a
    /// file that holds no zero byte among its first 8,000, a carriage
    /// return before a line feed is left out.
    fn of(bytes: &[u8]) -> Self {
        let text = !is_binary(bytes);
        let mut spans: Vec<(u32, u64)> = Vec::new();
        let (mut one, mut two, mut length) = (0_u32, 0_u32, 0_u32);
        let mut rest = bytes.iter().peekable();
        while let Some(&byte) = rest.next() {
            if text && byte == b'\r' && rest.peek() == Some(&&b'\n') {
                continue;
            }
            let old = one;
            one = (one << 7) ^ (two >> 25);
            two = (two << 7) ^ (old >> 25);
            one = one.wrapping_add(u32::from(byte));
            length += 1;
            if length < LONGEST && byte != b'\n' {
                continue;
            }
            spans.push((hashed(one, two), u64::from(length)));
            (one, two, length) = (0, 0, 0);
        }
        if length > 0 {
            spans.push((hashed(one, two), u64::from(length)));
        }
        spans.sort_unstable();
        let mut counts: Vec<(u32, u64)> = Vec::with_capacity(spans.len());
        for (hash, count) in spans {
            match counts.last_mut() {
                Some((last, total)) if *last == hash => *total += count,
                Some(_) | None => counts.push((hash, count)),
            }
        }
        Self {
            counts,
            size: bytes.len() as u64,
        }
    }

    /// Returns how many of `destination`'s bytes these spans account for:
    /// for each hash, the lesser of the two counts.
    fn copied_into(&self, destination: &Self) -> u64 {
        let mut copied = 0;
        let mut theirs = destination.counts.iter().peekable();
        for (hash, count) in &self.counts {
            while theirs.next_if(|(other, _)| other < hash).is_some() {}
            if let Some((_, other)) = theirs.next_if(|(other, _)| other == hash) {
                copied += (*count).min(*other);
            }
        }
        copied
    }
}

/// Returns the score of `source` taken for `destination`, out of
/// [`MAX_SCORE`], against `minimum`: none where the larger file is so
/// much larger than the smaller that no score could reach `minimum`, and
/// otherwise the bytes of `destination` that `source` accounts for, in
/// parts of the larger file's size, rounded down. Integers stand for git's
/// floating point, which they equal for any file under some 150 billion
/// bytes.
fn score(source: &Spans, destination: &Spans, minimum: u64) -> u64 {
    let larger = source.size.max(destination.size);
    let delta = larger - source.size.min(destination.size);
    let room = u128::from(larger) * u128::from(MAX_SCORE.saturating_sub(minimum));
    if room < u128::from(delta) * u128::from(MAX_SCORE) || destination.size == 0 {
        return 0;
    }
    let copied = u128::from(source.copied_into(destination));
    u64::try_from(copied * u128::from(MAX_SCORE) / u128::from(larger)).unwrap_or(MAX_SCORE)
}

/// Returns the hash of a span from its two accumulators.
const fn hashed(one: u32, two: u32) -> u32 {
    one.wrapping_add(two.wrapping_mul(0x61)) % HASH_BASE
}

/// The spans of the files that the base alone holds, each a source, and
/// that the head alone holds, each a destination, each read once, when it
/// is first asked for.
pub(super) struct Read<'t, B, H> {
    /// The base.
    base: &'t B,
    /// The head.
    head: &'t H,
    /// The path of each source, none where it is no file.
    sources: Vec<Option<TreePath>>,
    /// The path of each destination, none where it is no file.
    destinations: Vec<Option<TreePath>>,
    /// The spans of each source that was read.
    of_sources: BTreeMap<usize, Spans>,
    /// The spans of each destination that was read.
    of_destinations: BTreeMap<usize, Spans>,
}

impl<'t, B: Tree, H: Tree> Read<'t, B, H> {
    /// Returns nothing read of `sources`, of `base`, and of
    /// `destinations`, of `head`, each by its path, none where it is no
    /// file.
    pub(super) const fn new(
        base: &'t B,
        head: &'t H,
        sources: Vec<Option<TreePath>>,
        destinations: Vec<Option<TreePath>>,
    ) -> Self {
        Self {
            base,
            head,
            sources,
            destinations,
            of_sources: BTreeMap::new(),
            of_destinations: BTreeMap::new(),
        }
    }

    /// Returns the score of the source at `source` taken for the
    /// destination at `destination`, against `minimum`, reading each file
    /// the first time that it is asked for: none where either is no file,
    /// as git scores a link and a nested tree.
    pub(super) fn score(
        &mut self,
        source: usize,
        destination: usize,
        minimum: u64,
    ) -> Result<u64, TreeError> {
        let from = self.sources.get(source).ok_or_else(|| unplaced(source))?;
        let to = self
            .destinations
            .get(destination)
            .ok_or_else(|| unplaced(destination))?;
        let (Some(from), Some(to)) = (from, to) else {
            return Ok(0);
        };
        if !self.of_sources.contains_key(&source) {
            let spans = Spans::of(&self.base.bytes(from)?);
            self.of_sources.insert(source, spans);
        }
        if !self.of_destinations.contains_key(&destination) {
            let spans = Spans::of(&self.head.bytes(to)?);
            self.of_destinations.insert(destination, spans);
        }
        match (
            self.of_sources.get(&source),
            self.of_destinations.get(&destination),
        ) {
            (Some(from), Some(to)) => Ok(score(from, to, minimum)),
            (None, _) => Err(unplaced(source)),
            (_, None) => Err(unplaced(destination)),
        }
    }
}

/// Returns the failure of a place that no file holds, which a pairing
/// never asks for.
fn unplaced(at: usize) -> TreeError {
    TreeError::Unreadable {
        what: format!("The file at place {at} of a pairing"),
        why: "no file of the trees stands there".to_owned(),
    }
}
