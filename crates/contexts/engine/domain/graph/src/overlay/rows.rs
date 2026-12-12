// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edge rows of each file that an overlay touches, written again as a freeze writes them; and the labels and the target sets that the graph overlaid then holds.
//!
//! A file is touched where a cut goes from it, an import added does, its
//! edges are given whole or beside its own, or an edge of it goes into a
//! file removed, which is cut. A file removed keeps no edge row. Its edges are the graph's, less those cut,
//! with those added; or, given whole, those given with those added; and
//! with those given beside; of an edge
//! held and added, the certain one is kept, and of two certain the one with
//! a line, as a freeze keeps an edge given twice (2.3 and 2.32 of
//! `docs/spec/graph.md`). Its edge rows are then its edges of one manner and
//! one line, by their manner and then their line. Every other file keeps
//! its edge rows.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::num::NonZeroU32;
use std::ops::Range;

use super::Overlay;
use super::error::OverlayError;
use super::files::Files;
use super::tables::{Labels, Sets, labels_held, sets_held};
use crate::edge::{Certainty, Loads, Manner, Placed, rows_of};
use crate::line;
use crate::link::IMPORT_STATEMENT;
use crate::snapshot::{ONE_FILE, Section, Sections, Target, between, place, target, target_set};

/// An edge row written again.
pub(super) struct Row {
    /// Its target, as the section of the edge rows' targets keeps it.
    pub(super) target: u32,
    /// Its manner, as one number.
    pub(super) manner: u32,
    /// Its line, as one number.
    pub(super) line: u32,
}

/// A file that an overlay touches.
pub(super) struct Touched {
    /// Its place among the files overlaid.
    pub(super) place: u32,
    /// Its place among the graph's files; none for a file added.
    pub(super) held: Option<u32>,
    /// Its edge rows, in their order.
    pub(super) rows: Vec<Row>,
}

/// What an overlay writes again of a graph's edges.
pub(super) struct Rewritten<'text> {
    /// The files touched, in their order.
    pub(super) touched: Vec<Touched>,
    /// The labels of the graph overlaid.
    pub(super) labels: Labels<'text>,
    /// Its target sets.
    pub(super) sets: Sets,
}

/// An edge given of a file whose edges are given whole: its target's place
/// among the files overlaid, its certainty, its hop word, its label and its
/// line.
type Given<'text> = (u32, Certainty, Loads, &'text str, Option<NonZeroU32>);

/// A file touched as it is first read: its edges held, by the graph's
/// places, those of its targets that are cut, those added, and those given
/// where its edges are given whole.
struct Read<'text> {
    /// Its place among the files overlaid.
    place: u32,
    /// Its place among the graph's files; none for a file added.
    held: Option<u32>,
    /// The places among the graph's files of the files that it is cut from.
    cut: BTreeSet<u32>,
    /// The places among the files overlaid of the files that it imports.
    added: BTreeSet<u32>,
    /// Its edges where they are given whole, in place of the graph's.
    given: Option<Vec<Given<'text>>>,
    /// The edges given beside those that it has.
    beside: Vec<Given<'text>>,
}

/// The edges that the files touched keep of the graph's, and what the
/// cuts take of its labels and its target sets.
struct Kept {
    /// For each file touched, in their order, the edges that it keeps,
    /// each by its target's place among the files overlaid and with its
    /// manner of the graph's.
    edges: Vec<Vec<Placed>>,
    /// The labels of the edges cut.
    cut: BTreeSet<u16>,
    /// The labels of the edges kept.
    labels: BTreeSet<u16>,
    /// The target sets that the files touched go to in the graph.
    sets: BTreeSet<u32>,
}

/// Returns what `overlay` writes again of the edges of the graph whose
/// sections are `sections`, whose files overlaid are `files`.
///
/// # Errors
///
/// Returns [`OverlayError::NoFile`] for the first cut that names no file
/// of the graph, and [`OverlayError::TooLarge`] where the labels or the
/// target sets are more than a snapshot counts.
pub(super) fn rewritten<'text>(
    sections: &Sections<'text>,
    files: &Files<'_>,
    overlay: &'text Overlay,
) -> Result<Rewritten<'text>, OverlayError> {
    let read = touched(sections, files, overlay)?;
    let untouched = untouched(sections, &read, &files.removed);
    let kept = kept(sections, files, &read)?;
    let labels = labels(sections, &read, &kept, &untouched)?;
    let importing = import_manner(&labels);
    let mut rows = Vec::with_capacity(read.len());
    let mut found: BTreeMap<Vec<u32>, Option<u32>> = BTreeMap::new();
    for (file, edges) in read.iter().zip(kept.edges) {
        let mut placed: Vec<Placed> = Vec::with_capacity(edges.len() + file.added.len());
        for (to, manner, line) in edges {
            let manner = labels.manner(manner).ok_or(OverlayError::TooLarge)?;
            placed.push((to, manner, line));
        }
        placed.extend(file.added.iter().map(|to| (*to, importing, 0)));
        for (to, certainty, loads, label, at) in file.given.iter().flatten().chain(&file.beside) {
            let mechanism = labels.find(label).ok_or(OverlayError::TooLarge)?;
            let manner = Manner {
                certainty: *certainty,
                loads: *loads,
                mechanism,
            };
            placed.push((*to, manner.word(), line::word(*at)));
        }
        let grouped = grouped(placed);
        for (_, _, set) in grouped.iter().filter(|(_, _, set)| set.len() > 1) {
            if !found.contains_key(set) {
                let held = held_of(files, set).and_then(|set| target_set(sections, &set));
                found.insert(set.clone(), held);
            }
        }
        rows.push(grouped);
    }
    let reached: BTreeSet<u32> = found.values().flatten().copied().collect();
    let asked: BTreeSet<u32> = kept.sets.difference(&reached).copied().collect();
    let still = sets_held(sections, &untouched, &asked);
    let gone: BTreeSet<u32> = asked.difference(&still).copied().collect();
    let brought = found.iter().filter(|(_, held)| held.is_none());
    let brought = brought.map(|(set, _)| set.clone()).collect();
    let sets = Sets::of(sections, files, &gone, brought).ok_or(OverlayError::TooLarge)?;
    let mut touched = Vec::with_capacity(read.len());
    for (file, grouped) in read.into_iter().zip(rows) {
        let mut written = Vec::with_capacity(grouped.len());
        for (manner, line, set) in grouped {
            let target = if let [one] = set.as_slice() {
                ONE_FILE | *one
            } else {
                let held = found.get(&set).copied().flatten();
                sets.of_files(&set, held).ok_or(OverlayError::TooLarge)?
            };
            written.push(Row {
                target,
                manner,
                line,
            });
        }
        touched.push(Touched {
            place: file.place,
            held: file.held,
            rows: written,
        });
    }
    Ok(Rewritten {
        touched,
        labels,
        sets,
    })
}

/// Returns the edges that each file of `read` keeps of the graph's, and
/// what the cuts take.
///
/// # Errors
///
/// Returns [`OverlayError::TooLarge`] for a manner whose mechanism is more
/// than two bytes count, which no snapshot that opened holds.
fn kept(
    sections: &Sections<'_>,
    files: &Files<'_>,
    read: &[Read<'_>],
) -> Result<Kept, OverlayError> {
    let offsets = sections.numbers(Section::RowOffsets);
    let mut kept = Kept {
        edges: Vec::with_capacity(read.len()),
        cut: BTreeSet::new(),
        labels: BTreeSet::new(),
        sets: BTreeSet::new(),
    };
    for file in read {
        let rows = file.held.and_then(|held| between(offsets, place(held)));
        let mut edges = Vec::new();
        for row in rows.unwrap_or_default() {
            let manner = number(sections, Section::RowManners, row);
            let line = number(sections, Section::RowLines, row);
            let label = u16::try_from(manner >> 16).map_err(|_| OverlayError::TooLarge)?;
            let to = number(sections, Section::RowTargets, row);
            for to in row_files(sections, to, &mut kept.sets) {
                if file.given.is_some() || file.cut.contains(&to) {
                    kept.cut.insert(label);
                } else {
                    kept.labels.insert(label);
                    edges.push((files.place(to), manner, line));
                }
            }
        }
        kept.edges.push(edges);
    }
    for file in &files.removed {
        for row in between(offsets, place(*file)).unwrap_or_default() {
            let manner = number(sections, Section::RowManners, row);
            let label = u16::try_from(manner >> 16).map_err(|_| OverlayError::TooLarge)?;
            kept.cut.insert(label);
            let to = number(sections, Section::RowTargets, row);
            row_files(sections, to, &mut kept.sets);
        }
    }
    Ok(kept)
}

/// Returns the labels of the graph overlaid: the graph's, less each label
/// of an edge cut that no edge kept is known by, with the label of an
/// import statement where an import is added and the label of each edge
/// given.
///
/// # Errors
///
/// Returns [`OverlayError::TooLarge`] where they are more than a manner
/// counts.
fn labels<'text>(
    sections: &Sections<'text>,
    read: &[Read<'text>],
    kept: &Kept,
    untouched: &[Range<usize>],
) -> Result<Labels<'text>, OverlayError> {
    let texts = sections.texts(Section::LabelOffsets, Section::LabelText);
    let held: Vec<&str> = (0..texts.len()).filter_map(|at| texts.text(at)).collect();
    let adding = read.iter().any(|file| !file.added.is_empty());
    let given = read
        .iter()
        .flat_map(|file| file.given.iter().flatten().chain(&file.beside));
    let mut brought: BTreeSet<&str> = given.map(|(_, _, _, label, _)| *label).collect();
    brought.extend(adding.then_some(IMPORT_STATEMENT));
    let named = |label: &u16| held.get(usize::from(*label)).copied();
    let asked: BTreeSet<u16> = kept
        .cut
        .difference(&kept.labels)
        .copied()
        .filter(|label| named(label).is_none_or(|text| !brought.contains(text)))
        .collect();
    let still = labels_held(sections, untouched, &asked);
    let gone: BTreeSet<u16> = asked.difference(&still).copied().collect();
    Labels::of(held, &gone, &brought).ok_or(OverlayError::TooLarge)
}

/// Returns the number at `at` of `section`; 0 where it holds none, which
/// no snapshot that opened gives.
fn number(sections: &Sections<'_>, section: Section, at: usize) -> u32 {
    sections
        .numbers(section)
        .get(at)
        .map_or(0, |number| number.get())
}

/// Returns the places among the graph's files of the files that the edge
/// row whose target is `to` goes to, and notes its target set in `sets`.
fn row_files(sections: &Sections<'_>, to: u32, sets: &mut BTreeSet<u32>) -> Vec<u32> {
    match target(to) {
        Target::File(file) => u32::try_from(file).into_iter().collect(),
        Target::Set(set) => {
            sets.extend(u32::try_from(set));
            let offsets = sections.numbers(Section::TargetOffsets);
            let range = between(offsets, set).unwrap_or_default();
            let held = sections
                .numbers(Section::TargetFiles)
                .get(range)
                .unwrap_or_default();
            held.iter().map(|file| file.get()).collect()
        }
    }
}

/// Returns the manner of an import added: certain, at import, by the label
/// of an import statement at its place among `labels`; any manner where the
/// labels hold none, since no import is then added.
fn import_manner(labels: &Labels<'_>) -> u32 {
    let mechanism = labels.find(IMPORT_STATEMENT).unwrap_or(0);
    let manner = Manner {
        certainty: Certainty::Certain,
        loads: Loads::AtImport,
        mechanism,
    };
    manner.word()
}

/// Returns `edges` as edge rows, each its manner, its line and its files
/// rising, as a freeze makes them.
fn grouped(mut edges: Vec<Placed>) -> Vec<(u32, u32, Vec<u32>)> {
    let mut rows = Vec::new();
    let mut into = Vec::new();
    rows_of(&mut edges, &mut into, |manner, line, targets| {
        rows.push((manner, line, targets.to_vec()));
        Some(())
    });
    rows
}

/// Returns the places among the graph's files of `set`, places among the
/// files overlaid; none where a file added is among them.
fn held_of(files: &Files<'_>, set: &[u32]) -> Option<Vec<u32>> {
    set.iter().map(|file| files.held_at(*file)).collect()
}

/// Returns the files that `overlay` touches, in their order, each read.
fn touched<'text>(
    sections: &Sections<'_>,
    files: &Files<'_>,
    overlay: &'text Overlay,
) -> Result<Vec<Read<'text>>, OverlayError> {
    let paths = sections.texts(Section::PathOffsets, Section::PathText);
    let held = |path: &str| {
        paths
            .find(path)
            .and_then(|file| u32::try_from(file).ok())
            .ok_or_else(|| OverlayError::NoFile {
                path: path.to_owned(),
            })
    };
    let mut read: BTreeMap<u32, Read<'text>> = BTreeMap::new();
    for (from, to) in &overlay.cuts {
        let (from, to) = (held(from)?, held(to)?);
        entry(&mut read, files, files.place(from)).cut.insert(to);
    }
    for (from, to) in &overlay.adds {
        let from = files.find(sections, from).ok_or(OverlayError::TooLarge)?;
        let to = files.find(sections, to).ok_or(OverlayError::TooLarge)?;
        entry(&mut read, files, from).added.insert(to);
    }
    for (from, to) in into_removed(sections, files) {
        entry(&mut read, files, files.place(from)).cut.insert(to);
    }
    // Files given whole often share their targets: each is found once.
    let mut found: HashMap<&str, u32> = HashMap::new();
    for (whole, given) in [(true, &overlay.edges), (false, &overlay.beside)] {
        for (from, edges) in given {
            let from = files.find(sections, from).ok_or(OverlayError::TooLarge)?;
            let mut placed = Vec::with_capacity(edges.len());
            for (to, certainty, loads, label, at) in edges {
                let to = if let Some(place) = found.get(to.as_str()) {
                    *place
                } else {
                    let place = files.find(sections, to).ok_or(OverlayError::TooLarge)?;
                    found.insert(to, place);
                    place
                };
                placed.push((to, *certainty, *loads, label.as_str(), *at));
            }
            let file = entry(&mut read, files, from);
            if whole {
                file.given = Some(placed);
            } else {
                file.beside = placed;
            }
        }
    }
    Ok(read.into_values().collect())
}

/// Returns the file touched at `at` among the files overlaid, read first
/// with nothing cut and nothing added.
fn entry<'read, 'text>(
    read: &'read mut BTreeMap<u32, Read<'text>>,
    files: &Files<'_>,
    at: u32,
) -> &'read mut Read<'text> {
    read.entry(at).or_insert_with(|| Read {
        place: at,
        held: files.held_at(at),
        cut: BTreeSet::new(),
        added: BTreeSet::new(),
        given: None,
        beside: Vec::new(),
    })
}

/// Returns each pair of a file of the graph, not removed, and a file
/// removed that an edge of it goes into: the first by its place among the
/// graph's files, the second too.
fn into_removed(sections: &Sections<'_>, files: &Files<'_>) -> Vec<(u32, u32)> {
    let mut pairs = Vec::new();
    if files.removed.is_empty() {
        return pairs;
    }
    let offsets = sections.numbers(Section::RowOffsets);
    let mut sets = BTreeSet::new();
    for from in (0..files.held()).filter(|from| !files.is_removed(*from)) {
        for row in between(offsets, place(from)).unwrap_or_default() {
            let to = number(sections, Section::RowTargets, row);
            let gone = row_files(sections, to, &mut sets).into_iter();
            pairs.extend(gone.filter(|to| files.is_removed(*to)).map(|to| (from, to)));
        }
    }
    pairs
}

/// Returns the ranges of the graph's edge rows of the files that `read`
/// does not touch and that are not `removed`, in their order.
fn untouched(sections: &Sections<'_>, read: &[Read<'_>], removed: &[u32]) -> Vec<Range<usize>> {
    let offsets = sections.numbers(Section::RowOffsets);
    let at = |file: usize| offsets.get(file).map_or(0, |offset| place(offset.get()));
    let mut ranges = Vec::new();
    let mut start = 0;
    let held = read.iter().filter_map(|file| file.held);
    let skipped: BTreeSet<u32> = held.chain(removed.iter().copied()).collect();
    for file in skipped {
        ranges.push(start..at(place(file)));
        start = at(place(file) + 1);
    }
    ranges.push(start..at(offsets.len().saturating_sub(1)));
    ranges.retain(|range| !range.is_empty());
    ranges
}
