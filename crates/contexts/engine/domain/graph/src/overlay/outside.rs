// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges into external packages of a graph overlaid: those of each file whose edges into them an overlay gives whole, kept as a freeze keeps them, every other file's the graph's; and the names of the packages that they go into.
//!
//! A package that an edge given goes into, and that the graph names none
//! of, takes its place among the graph's names by their order; a package
//! that only the edges given away, or those of files removed, went into is
//! named no more. Every other file's edges then go into each package at its
//! place overlaid.

use std::collections::{BTreeMap, BTreeSet};

use super::assumed::Overlay;
use super::error::OverlayError;
use super::files::Files;
use super::names::Names;
use crate::edge::entry_byte;
use crate::line;
use crate::name::{first_part, is_dotted, is_one_part};
use crate::snapshot::{EXTERNALS, Section, Sections, Writer, between, place};

/// An edge into an external package as a snapshot keeps it: its package's
/// place among the names, the byte of its hop word and its means, and the
/// number of its line.
type Kept = (u32, u8, u32);

/// The edges into external packages of a graph overlaid, and the names of
/// the packages.
pub(super) struct Outside<'text> {
    /// The names overlaid, in their order; none where they are the
    /// graph's.
    names: Option<Vec<&'text str>>,
    /// For each of the graph's names, its place among the names overlaid,
    /// none where no edge goes into it any more; empty where the names are
    /// the graph's.
    places: Vec<Option<u32>>,
    /// The edges of each file whose edges are given, by its place among the
    /// files overlaid, in their order.
    given: BTreeMap<u32, Vec<Kept>>,
    /// Whether files are removed, whose edges go with them.
    removed: bool,
}

/// The four sections of the edges into external packages, written out:
/// each file's count, and each edge's package, line, and hop word with its
/// means.
pub(super) struct Edges {
    /// How many edges each file overlaid has, in the order of the files.
    counts: Vec<usize>,
    /// Each edge's package.
    targets: Vec<u32>,
    /// Each edge's line.
    lines: Vec<u32>,
    /// Each edge's hop word and means.
    loads: Vec<u8>,
}

impl<'text> Outside<'text> {
    /// Returns the edges into external packages of the graph whose sections
    /// are `sections` overlaid by `overlay`, whose files overlaid are
    /// `files` and whose table of names overlaid is `table`.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::ImportRoot`] for the first package, in order,
    /// that an edge given goes into, or where the table is written again,
    /// that an edge kept goes into, and that names none, as a freeze refuses
    /// it; and [`OverlayError::TooLarge`] where the packages are more than a
    /// snapshot counts.
    pub(super) fn of(
        sections: &Sections<'text>,
        files: &Files<'_>,
        overlay: &'text Overlay,
        table: &Names<'_>,
    ) -> Result<Self, OverlayError> {
        let texts = sections.texts(Section::ExternalNameOffsets, Section::ExternalNameText);
        let held: Vec<&'text str> = (0..texts.len()).filter_map(|at| texts.text(at)).collect();
        let mut outside = Self {
            names: None,
            places: Vec::new(),
            given: BTreeMap::new(),
            removed: !files.removed.is_empty(),
        };
        let modules = sections.texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        let gives = |name: &str| {
            table
                .holds(name)
                .unwrap_or_else(|| modules.find(name).is_some())
        };
        let fits = |name: &str| {
            let rooted = is_one_part(name) || gives(first_part(name));
            is_dotted(name) && rooted && !gives(name)
        };
        let renamed = !table.same();
        let refused = |names: &[&str]| {
            let unfit = names.iter().find(|name| !fits(name));
            unfit.map_or(Ok(()), |package| {
                Err(OverlayError::ImportRoot {
                    package: (*package).to_owned(),
                })
            })
        };
        if overlay.entering.is_empty() && files.removed.is_empty() {
            return if renamed { refused(&held) } else { Ok(()) }.map(|()| outside);
        }
        let wanted = overlay.entering.values().flatten();
        let wanted: BTreeSet<&str> = wanted.map(|(name, ..)| name.as_str()).collect();
        let brought = wanted
            .iter()
            .filter(|name| held.binary_search(name).is_err());
        let brought: Vec<&'text str> = brought.copied().collect();
        let mut whole: BTreeMap<u32, Option<u32>> = BTreeMap::new();
        for path in overlay.entering.keys() {
            let at = files.find(sections, path).ok_or(OverlayError::TooLarge)?;
            whole.insert(at, files.held_at(at));
        }
        let mut away: BTreeSet<u32> = whole.values().flatten().copied().collect();
        away.extend(&files.removed);
        let used = used(sections, files.held(), &away, held.len());
        let gone = |at: usize| !used.get(at).copied().unwrap_or(true);
        let gone = |(at, name): &(usize, &&str)| gone(*at) && !wanted.contains(**name);
        let kept: Vec<bool> = held.iter().enumerate().map(|at| !gone(&at)).collect();
        let mut judged: Vec<&str> = brought.clone();
        if renamed {
            let kept_names = held.iter().zip(&kept).filter(|(_, kept)| **kept);
            judged.extend(kept_names.map(|(name, _)| *name));
        }
        judged.sort_unstable();
        refused(&judged)?;
        outside.rename(&held, &kept, &brought)?;
        outside.give(sections, files, overlay, &held)?;
        Ok(outside)
    }

    /// Names the packages overlaid, where they are not the graph's: those
    /// of the graph's, `held`, that are `kept`, with those `brought`, in
    /// their order.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::TooLarge`] where they are more than a
    /// snapshot counts.
    fn rename(
        &mut self,
        held: &[&'text str],
        kept: &[bool],
        brought: &[&'text str],
    ) -> Result<(), OverlayError> {
        if brought.is_empty() && kept.iter().all(|kept| *kept) {
            return Ok(());
        }
        let kept_names = held.iter().zip(kept).filter(|(_, kept)| **kept);
        let mut names: Vec<&'text str> = kept_names.map(|(name, _)| *name).collect();
        names.extend(brought);
        names.sort_unstable();
        if names.len() > EXTERNALS {
            return Err(OverlayError::TooLarge);
        }
        let place = |name: &&str| {
            let at = names.binary_search(name).ok();
            at.and_then(|at| u32::try_from(at).ok())
        };
        self.places = held
            .iter()
            .zip(kept)
            .map(|(name, kept)| kept.then(|| place(name)).flatten())
            .collect();
        self.names = Some(names);
        Ok(())
    }

    /// Keeps the edges into external packages of each file whose edges
    /// into them `overlay` gives, each into its package at its place among
    /// the names overlaid, or among the graph's, `held`, where they are
    /// the graph's; as a freeze keeps them.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::TooLarge`] where a file or a package is
    /// more than a snapshot counts.
    fn give(
        &mut self,
        sections: &Sections<'_>,
        files: &Files<'_>,
        overlay: &Overlay,
        held: &[&'text str],
    ) -> Result<(), OverlayError> {
        let names = self.names.clone().unwrap_or_else(|| held.to_vec());
        for (path, edges) in &overlay.entering {
            let at = files.find(sections, path).ok_or(OverlayError::TooLarge)?;
            let mut kept: Vec<Kept> = Vec::with_capacity(edges.len());
            for (name, loads, means, at_line) in edges {
                let package = names.binary_search(&name.as_str()).ok();
                let package = package.and_then(|at| u32::try_from(at).ok());
                let package = package.ok_or(OverlayError::TooLarge)?;
                kept.push((package, entry_byte((*loads, *means)), line::word(*at_line)));
            }
            kept.sort_unstable_by_key(|(package, entry, line)| {
                (*package, *entry, line::rank(*line))
            });
            kept.dedup_by_key(|(package, entry, _)| (*package, *entry));
            self.given.insert(at, kept);
        }
        Ok(())
    }

    /// Returns whether the edges and the names are the graph's, but for
    /// the files added, which have none.
    pub(super) fn same(&self) -> bool {
        self.names.is_none() && self.given.is_empty() && !self.removed
    }

    /// Writes the section of the names' offsets.
    pub(super) fn name_offsets(&self, writer: &mut Writer, sections: &Sections<'_>) -> Option<()> {
        match &self.names {
            None => writer.copied(sections.bytes(Section::ExternalNameOffsets)),
            Some(names) => writer.offsets(names.iter().map(|name| name.len()))?,
        }
        Some(())
    }

    /// Writes the section of the names' text.
    pub(super) fn name_text(&self, writer: &mut Writer, sections: &Sections<'_>) {
        match &self.names {
            None => writer.copied(sections.bytes(Section::ExternalNameText)),
            Some(names) => writer.texts(names),
        }
    }

    /// Returns the edges of each file overlaid, in the order of the files:
    /// those given of a file whose edges are given, the graph's of every
    /// other file of the graph that is not removed, each into its package
    /// at its place overlaid, and none of a file added.
    pub(super) fn edges(&self, sections: &Sections<'_>, files: &Files<'_>) -> Edges {
        let offsets = sections.numbers(Section::ExternalOffsets);
        let targets = sections.numbers(Section::ExternalTargets);
        let lines = sections.numbers(Section::ExternalLines);
        let loads = sections.bytes(Section::ExternalLoads);
        let total = files.count();
        let mut edges = Edges {
            counts: Vec::with_capacity(place(total)),
            targets: Vec::with_capacity(targets.len()),
            lines: Vec::with_capacity(lines.len()),
            loads: Vec::with_capacity(loads.len()),
        };
        for at in 0..total {
            let before = edges.targets.len();
            if let Some(given) = self.given.get(&at) {
                for (package, hop, line) in given {
                    edges.targets.push(*package);
                    edges.loads.push(*hop);
                    edges.lines.push(*line);
                }
            } else if let Some(file) = files.held_at(at) {
                for row in between(offsets, place(file)).unwrap_or_default() {
                    let target = targets.get(row).map_or(0, |target| target.get());
                    let moved = self.places.get(place(target)).copied().flatten();
                    edges.targets.push(moved.unwrap_or(target));
                    edges.loads.extend(loads.get(row).copied());
                    edges
                        .lines
                        .push(lines.get(row).map_or(0, |line| line.get()));
                }
            }
            edges.counts.push(edges.targets.len() - before);
        }
        edges
    }
}

impl Edges {
    /// Writes the section of each file's offsets.
    pub(super) fn offsets(&self, writer: &mut Writer) -> Option<()> {
        writer.offsets(self.counts.iter().copied())
    }

    /// Writes the section of each edge's package.
    pub(super) fn targets(&self, writer: &mut Writer) {
        writer.numbers(self.targets.iter().copied());
    }

    /// Writes the section of each edge's line.
    pub(super) fn lines(&self, writer: &mut Writer) {
        writer.numbers(self.lines.iter().copied());
    }

    /// Writes the section of each edge's hop word and means.
    pub(super) fn loads(&self, writer: &mut Writer) {
        writer.bytes(self.loads.iter().copied());
    }
}

/// Returns, for each of the `names` packages of the graph whose sections
/// are `sections`, whether an edge of one of its `held` files goes into
/// it, the files at the places `away` apart.
fn used(sections: &Sections<'_>, held: u32, away: &BTreeSet<u32>, names: usize) -> Vec<bool> {
    let offsets = sections.numbers(Section::ExternalOffsets);
    let targets = sections.numbers(Section::ExternalTargets);
    let mut used = vec![false; names];
    for file in (0..held).filter(|file| !away.contains(file)) {
        let rows = between(offsets, place(file)).unwrap_or_default();
        for target in targets.get(rows).unwrap_or_default() {
            if let Some(used) = used.get_mut(place(target.get())) {
                *used = true;
            }
        }
    }
    used
}
