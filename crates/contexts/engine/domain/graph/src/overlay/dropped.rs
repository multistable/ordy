// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sections that keep items of each file, written again where an overlay removes files or gives a file's missing imports: the units' files and each file's unit, and the missing imports, each the graph's less the items of the files removed, with the missing imports given, each file at its place overlaid and none for a file added.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::assumed::Overlay;
use super::files::Files;
use crate::line;
use crate::link::Missed;
use crate::snapshot::{NONE, Section, Sections, Writer, between, place};

/// Writes the three sections of the units' files that follow their names'
/// offsets: each unit's count of files, its files that are not removed at
/// their places overlaid, and each file's unit, none for a file added.
pub(super) fn units(writer: &mut Writer, sections: &Sections<'_>, files: &Files<'_>) -> Option<()> {
    let offsets = sections.numbers(Section::UnitFileOffsets);
    let held = sections.numbers(Section::UnitFiles);
    let mut kept: Vec<Vec<u32>> = Vec::with_capacity(offsets.len());
    for unit in 0..offsets.len().saturating_sub(1) {
        let unit_files = held.get(between(offsets, unit)?)?.iter();
        let unit_files = unit_files.map(|file| file.get());
        let unit_files = unit_files.filter(|file| !files.is_removed(*file));
        kept.push(unit_files.map(|file| files.place(file)).collect());
    }
    writer.offsets(kept.iter().map(Vec::len))?;
    writer.numbers(kept.iter().flatten().copied());
    let units = sections.numbers(Section::FileUnits);
    let unit = |file: u32| units.get(place(file)).map_or(NONE, |unit| unit.get());
    writer.numbers((0..files.count()).map(|at| files.held_at(at).map_or(NONE, unit)));
    Some(())
}

/// A missing import of a graph overlaid: the graph's at its place among
/// its missing imports, or one given, its name, the byte of its hop word,
/// the number of its line and the byte of how it fails.
enum Item<'given> {
    /// The graph's.
    Held(usize),
    /// One given.
    Given(&'given str, u8, u32, u8),
}

/// The missing imports of a graph whose overlay removes files or gives a
/// file's missing imports: those of each file overlaid, those given of a
/// file whose missing imports are given, the graph's of every other file
/// that it holds, and none of a file added.
pub(super) struct Missing<'given> {
    /// How many missing imports each file overlaid has, in their order.
    counts: Vec<usize>,
    /// The missing imports, in their order.
    kept: Vec<Item<'given>>,
}

impl<'given> Missing<'given> {
    /// Returns the missing imports of the graph whose sections are
    /// `sections` overlaid by `overlay`, whose files overlaid are `files`;
    /// none where the overlay removes no file and gives no file's missing
    /// imports, which are then the graph's, each file at its place.
    pub(super) fn of(
        sections: &Sections<'_>,
        files: &Files<'_>,
        overlay: &'given Overlay,
    ) -> Option<Self> {
        if files.removed.is_empty() && overlay.missing.is_empty() {
            return None;
        }
        let mut given: BTreeMap<u32, Vec<Item<'given>>> = BTreeMap::new();
        for (path, missing) in &overlay.missing {
            let at = files.find(sections, path)?;
            given.insert(at, kept(missing));
        }
        let offsets = sections.numbers(Section::MissingOffsets);
        let mut missing = Self {
            counts: Vec::with_capacity(place(files.count())),
            kept: Vec::new(),
        };
        for at in 0..files.count() {
            let before = missing.kept.len();
            if let Some(items) = given.remove(&at) {
                missing.kept.extend(items);
            } else {
                let rows: Range<usize> = files
                    .held_at(at)
                    .and_then(|file| between(offsets, place(file)))
                    .unwrap_or_default();
                missing.kept.extend(rows.map(Item::Held));
            }
            missing.counts.push(missing.kept.len() - before);
        }
        Some(missing)
    }

    /// Writes the section of each file's offsets.
    pub(super) fn offsets(&self, writer: &mut Writer) -> Option<()> {
        writer.offsets(self.counts.iter().copied())
    }

    /// Writes the section of each missing import's name's offsets.
    pub(super) fn name_offsets(&self, writer: &mut Writer, sections: &Sections<'_>) -> Option<()> {
        let names = sections.texts(Section::MissingNameOffsets, Section::MissingNameText);
        let length = |item: &Item<'_>| match item {
            Item::Held(at) => names.bytes(*at).map_or(0, <[u8]>::len),
            Item::Given(name, ..) => name.len(),
        };
        writer.offsets(self.kept.iter().map(length))
    }

    /// Writes the section of each missing import's line.
    pub(super) fn lines(&self, writer: &mut Writer, sections: &Sections<'_>) {
        let lines = sections.numbers(Section::MissingLines);
        writer.numbers(self.kept.iter().map(|item| match item {
            Item::Held(at) => lines.get(*at).map_or(0, |line| line.get()),
            Item::Given(_, _, line, _) => *line,
        }));
    }

    /// Writes the section of each missing import's hop word, a byte for
    /// each.
    pub(super) fn loads(&self, writer: &mut Writer, sections: &Sections<'_>) {
        let bytes = sections.bytes(Section::MissingLoads);
        writer.bytes(self.kept.iter().map(|item| match item {
            Item::Held(at) => bytes.get(*at).copied().unwrap_or(0),
            Item::Given(_, loads, ..) => *loads,
        }));
    }

    /// Writes the section of how each missing import fails, a byte for
    /// each.
    pub(super) fn fails(&self, writer: &mut Writer, sections: &Sections<'_>) {
        let bytes = sections.bytes(Section::MissingFails);
        writer.bytes(self.kept.iter().map(|item| match item {
            Item::Held(at) => bytes.get(*at).copied().unwrap_or(0),
            Item::Given(.., fails) => *fails,
        }));
    }

    /// Writes the section of the missing imports' names.
    pub(super) fn text(&self, writer: &mut Writer, sections: &Sections<'_>) {
        let names = sections.texts(Section::MissingNameOffsets, Section::MissingNameText);
        let kept: Vec<&str> = self
            .kept
            .iter()
            .map(|item| match item {
                Item::Held(at) => names.text(*at).unwrap_or_default(),
                Item::Given(name, ..) => name,
            })
            .collect();
        writer.texts(&kept);
    }
}

/// Returns `missing`, one file's missing imports given, as a freeze keeps
/// them: in the order of their names and hop words, of one name and hop
/// word given more than once the giving not caught and then the least
/// line, with how each fails joined.
fn kept(missing: &BTreeSet<Missed>) -> Vec<Item<'_>> {
    let mut given: Vec<(&str, u8, u32, u8)> = missing
        .iter()
        .map(|(name, loads, at, fails)| {
            (name.as_str(), loads.byte(), line::word(*at), fails.byte())
        })
        .collect();
    given.sort_unstable_by_key(|(name, loads, at, fails)| {
        (*name, *loads, fails & 1 == 0, line::rank(*at))
    });
    given.dedup_by(|later, kept| {
        let same = (later.0, later.1) == (kept.0, kept.1);
        if same {
            kept.3 |= later.3;
        }
        same
    });
    given
        .into_iter()
        .map(|(name, loads, at, fails)| Item::Given(name, loads, at, fails))
        .collect()
}
