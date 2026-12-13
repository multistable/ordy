// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names that each file's lookups asked, kept as bytes and read in place: each name once, in their order, with the files that asked it by their place among the codebase's paths, so that the files that asked a name, a name under it or an open start are found by a search, and nothing is sorted or decoded where they are read.
//!
//! The bytes are, each number four bytes, little-endian: how many names;
//! where each name starts in their text, and where the last ends; where
//! each name's askers start among the askers, and where the last name's
//! end; each asker, its file's place times four and how it asked, 0 to 3
//! in the order of [`AskedBy`]'s ways; and then the names, one after the
//! other in their order, in UTF-8. A reader checks that each list starts
//! at 0, never falls back and ends where the next starts, that the names
//! end where the bytes do, and that each place is a path's. It trusts the
//! rest: that the names stand in their order, and every byte within those
//! bounds, which only the seal of what keeps the bytes can hold; names out
//! of order are found by no search, and lose their askers. A caller reads
//! bytes that it keeps only once their seal holds.

use std::collections::BTreeMap;
use std::ops::Range;

use zerocopy::FromBytes;
use zerocopy::byteorder::little_endian::U32;

use crate::build::AskedBy;

/// The dotted names that each file's lookups asked, and the paths that
/// each child pytest that it runs is given, each written from the top
/// after a `/` (2.88), kept as bytes: each name once, in their order, with
/// the files that asked it, each by its place among the codebase's paths
/// in order, and how.
#[derive(Clone, Copy, Debug)]
pub struct Asks<'kept> {
    /// Where each name starts in `text`, and where the last ends.
    names: &'kept [U32],
    /// Where each name's askers start in `askers`, and where the last
    /// name's end.
    starts: &'kept [U32],
    /// Each asker: its file's place times four, and how it asked.
    askers: &'kept [U32],
    /// The names, one after the other in their order.
    text: &'kept [u8],
    /// The codebase's paths, in order.
    paths: &'kept [&'kept str],
}

/// The ways of asking, by the number that the bytes keep for each.
const WAYS: [AskedBy; 4] = [
    AskedBy::Roots,
    AskedBy::Basedir,
    AskedBy::Open,
    AskedBy::Discovery,
];

/// Returns the number that the bytes keep for `by`.
const fn way(by: AskedBy) -> u32 {
    match by {
        AskedBy::Roots => 0,
        AskedBy::Basedir => 1,
        AskedBy::Open => 2,
        AskedBy::Discovery => 3,
    }
}

impl<'kept> Asks<'kept> {
    /// Returns the bytes that keep `asks`, each a file's path, a name that
    /// it asked and how, of a codebase whose paths are `paths`, in order;
    /// an ask given twice is kept once. None where a path asking is not
    /// one of `paths`, or where the names, the askers or a place are more
    /// than the bytes count.
    #[must_use]
    pub fn written<'given>(
        asks: impl IntoIterator<Item = (&'given str, &'given str, AskedBy)>,
        paths: &[&str],
    ) -> Option<Vec<u8>> {
        let mut by_name: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
        for (path, name, by) in asks {
            let place = u32::try_from(paths.binary_search(&path).ok()?).ok()?;
            let asker = place.checked_mul(4)? | way(by);
            by_name.entry(name).or_default().push(asker);
        }
        for askers in by_name.values_mut() {
            askers.sort_unstable();
            askers.dedup();
        }
        let asked: usize = by_name.values().map(Vec::len).sum();
        let text: usize = by_name.keys().map(|name| name.len()).sum();
        let numbers = by_name
            .len()
            .checked_mul(2)?
            .checked_add(asked)?
            .checked_add(3)?;
        let mut bytes = Vec::with_capacity(numbers.checked_mul(4)?.checked_add(text)?);
        let mut number = |number: usize| -> Option<()> {
            bytes.extend(u32::try_from(number).ok()?.to_le_bytes());
            Some(())
        };
        number(by_name.len())?;
        let mut end = 0_usize;
        number(end)?;
        for name in by_name.keys() {
            end = end.checked_add(name.len())?;
            number(end)?;
        }
        end = 0;
        number(end)?;
        for askers in by_name.values() {
            end = end.checked_add(askers.len())?;
            number(end)?;
        }
        for asker in by_name.values().flatten() {
            number(usize::try_from(*asker).ok()?)?;
        }
        for name in by_name.keys() {
            bytes.extend(name.as_bytes());
        }
        Some(bytes)
    }

    /// Returns the asks that `bytes` keep, as [`Asks::written`] writes them,
    /// of a codebase whose paths are `paths`, in order; none where the
    /// bytes end before a list does, the names' or the askers' offsets do
    /// not start at 0 or fall back, the names do not end where the bytes
    /// do, or a place is no path's. What else it trusts, the module says.
    #[must_use]
    pub fn read(bytes: &'kept [u8], paths: &'kept [&'kept str]) -> Option<Self> {
        let (count, rest) = <[U32]>::ref_from_prefix_with_elems(bytes, 1).ok()?;
        let count = usize::try_from(count.first()?.get()).ok()?.checked_add(1)?;
        let (names, rest) = <[U32]>::ref_from_prefix_with_elems(rest, count).ok()?;
        let (starts, rest) = <[U32]>::ref_from_prefix_with_elems(rest, count).ok()?;
        let asked = usize::try_from(starts.last()?.get()).ok()?;
        let (askers, text) = <[U32]>::ref_from_prefix_with_elems(rest, asked).ok()?;
        let ends = usize::try_from(names.last()?.get()).ok()? == text.len();
        let placed = askers
            .iter()
            .all(|asker| usize::try_from(asker.get() / 4).is_ok_and(|place| place < paths.len()));
        (rising(names) && rising(starts) && ends && placed).then_some(Self {
            names,
            starts,
            askers,
            text,
            paths,
        })
    }

    /// Returns the name at `at` of the names, as bytes.
    fn name(&self, at: usize) -> &'kept [u8] {
        let offset = |at: usize| {
            self.names
                .get(at)
                .and_then(|offset| usize::try_from(offset.get()).ok())
                .unwrap_or(0)
        };
        self.text
            .get(offset(at)..offset(at + 1))
            .unwrap_or_default()
    }

    /// Returns how many names the asks keep.
    fn count(&self) -> usize {
        self.names.len().saturating_sub(1)
    }

    /// Returns the places among the names of those that start with
    /// `start`, in their order.
    fn starting(&self, start: &str) -> Range<usize> {
        let from = partition(0..self.count(), |at| self.name(at) < start.as_bytes());
        let to = partition(from..self.count(), |at| {
            self.name(at).starts_with(start.as_bytes())
        });
        from..to
    }

    /// Returns the place among the names of `name` itself, where it is
    /// one: a range of one place, or of none.
    fn exactly(&self, name: &str) -> Range<usize> {
        let at = partition(0..self.count(), |at| self.name(at) < name.as_bytes());
        let found = at < self.count() && self.name(at) == name.as_bytes();
        at..at + usize::from(found)
    }

    /// Returns the files that asked the names at `names` among the names,
    /// each its path and how it asked.
    fn askers(
        &self,
        names: Range<usize>,
    ) -> impl Iterator<Item = (&'kept str, AskedBy)> + use<'kept> {
        let offset = |at: usize| {
            self.starts
                .get(at)
                .and_then(|start| usize::try_from(start.get()).ok())
                .unwrap_or(0)
        };
        let range = offset(names.start)..offset(names.end);
        let paths = self.paths;
        let asker = move |asker: &U32| {
            let path = paths.get(usize::try_from(asker.get() / 4).ok()?)?;
            let by = WAYS.get(usize::try_from(asker.get() % 4).ok()?)?;
            Some((*path, *by))
        };
        self.askers
            .get(range)
            .unwrap_or_default()
            .iter()
            .filter_map(asker)
    }

    /// Returns the paths of the files that asked `name` or a name under
    /// it, however they asked.
    pub fn at_or_under(&self, name: &str) -> impl Iterator<Item = &'kept str> + use<'kept> {
        let at = self.askers(self.exactly(name)).map(|(path, _)| path);
        at.chain(self.strictly_under(name))
    }

    /// Returns the paths of the files that asked a name under `name`,
    /// however they asked.
    pub fn strictly_under(&self, name: &str) -> impl Iterator<Item = &'kept str> + use<'kept> {
        let under = self.starting(&format!("{name}."));
        self.askers(under).map(|(path, _)| path)
    }

    /// Returns the paths of the files that asked `name` as an open start
    /// or as the start of a call listing modules.
    pub fn open_at(&self, name: &str) -> impl Iterator<Item = &'kept str> + use<'kept> {
        let open = |(_, by): &(&str, AskedBy)| matches!(by, AskedBy::Open | AskedBy::Discovery);
        self.askers(self.exactly(name))
            .filter(open)
            .map(|(path, _)| path)
    }
}

/// Returns whether `offsets` start at 0 and never fall back.
fn rising(offsets: &[U32]) -> bool {
    let first = offsets.first().is_some_and(|first| first.get() == 0);
    first
        && offsets
            .windows(2)
            .all(|pair| matches!(pair, [one, two] if one.get() <= two.get()))
}

/// Returns the first place of `range` at which `holds` stops holding, where
/// it holds at each place before some place and at none after it.
fn partition(range: Range<usize>, holds: impl Fn(usize) -> bool) -> usize {
    let (mut low, mut high) = (range.start, range.end);
    while low < high {
        let middle = low + (high - low) / 2;
        if holds(middle) {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
}
