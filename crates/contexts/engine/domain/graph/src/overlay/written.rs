// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes the snapshot of a graph overlaid, each section in the table's order: copied from the graph's where the overlay leaves it as it is, and otherwise written from the graph's with each file, label and target set at its place overlaid.
//!
//! A section that keeps an item for each file gains one for each file
//! added, at its place: none of a unit, of a module name, of an edge row, of
//! an edge into an external package or of a missing import; and loses
//! those of each file removed, which `dropped.rs` writes. A section that
//! names a file names it at its place overlaid; one that names a label or a
//! target set, likewise; the table of names is `names.rs`'s. Every other
//! section is copied.

use std::ops::Range;

use zerocopy::byteorder::little_endian::U32;

use super::dropped::{Missing, units};
use super::files::Files;
use super::names::Names;
use super::outside::{Edges, Outside};
use super::rows::Rewritten;
use super::rows::Row;
use super::tables::Stands;
use crate::kind::kind;
use crate::snapshot::{
    NONE, ONE_FILE, Section, Sections, Snapshot, Target, Writer, between, place, target,
};

/// What a run of the edge rows overlaid is written from.
enum Segment {
    /// The graph's edge rows in this range, of files that the overlay does
    /// not touch.
    Held(Range<usize>),
    /// The edge rows written again of the file touched at this place of
    /// the files touched.
    Touched(usize),
}

/// How the edges into external packages of a graph overlaid were written.
enum Outward {
    /// Copied from the graph's, with none for each file added.
    Copied,
    /// Written again, as these edges.
    Written(Edges),
}

/// What an item stands at, for a file added, in a section that keeps an
/// item for each file.
#[derive(Clone, Copy)]
enum Fill {
    /// The number that stands for none.
    Nothing,
    /// The section's next item, as an offset for a file of no item.
    Next,
}

/// Returns the snapshot of the graph whose sections are `sections`, with
/// the files `files`, the edges `rewritten`, the edges into external
/// packages `outside` and the table of names `names`; none where a list of
/// it is longer than a number of 4 bytes counts.
pub(super) fn written(
    sections: &Sections<'_>,
    files: &Files<'_>,
    rewritten: &Rewritten<'_>,
    (outside, names, missing): (&Outside<'_>, &Names<'_>, Option<&Missing<'_>>),
) -> Option<Snapshot> {
    let paths = sections.texts(Section::PathOffsets, Section::PathText);
    let merged: Vec<&str> = if files.same() {
        Vec::new()
    } else {
        merged(
            &(0..paths.len())
                .filter_map(|at| paths.text(at))
                .collect::<Vec<_>>(),
            files,
        )
    };
    let mut writer = Writer::with_capacity(sections.whole().len().saturating_add(4096));
    if files.same() {
        writer.copied(sections.bytes(Section::PathOffsets));
    } else {
        writer.offsets(merged.iter().map(|path| path.len()))?;
    }
    edge_rows(&mut writer, sections, files, rewritten)?;
    target_sets(&mut writer, sections, files, rewritten)?;
    if rewritten.labels.same() {
        writer.copied(sections.bytes(Section::LabelOffsets));
    } else {
        writer.offsets(rewritten.labels.texts().iter().map(|label| label.len()))?;
    }
    named(&mut writer, sections, files, names)?;
    let entering = entering(&mut writer, sections, files, outside)?;
    if let Some(missing) = missing {
        missing.offsets(&mut writer)?;
        missing.name_offsets(&mut writer, sections)?;
        missing.lines(&mut writer, sections);
    } else {
        inserted(
            &mut writer,
            sections,
            files,
            Section::MissingOffsets,
            Fill::Next,
        );
        writer.copied(sections.bytes(Section::MissingNameOffsets));
        writer.copied(sections.bytes(Section::MissingLines));
    }
    kinds(&mut writer, sections, files);
    match &entering {
        Outward::Written(entering) => entering.loads(&mut writer),
        Outward::Copied => writer.copied(sections.bytes(Section::ExternalLoads)),
    }
    if let Some(missing) = missing {
        missing.loads(&mut writer, sections);
        missing.fails(&mut writer, sections);
    } else {
        writer.copied(sections.bytes(Section::MissingLoads));
        writer.copied(sections.bytes(Section::MissingFails));
    }
    texts(
        &mut writer,
        sections,
        (rewritten, outside, names),
        ((!files.same()).then_some(&merged), missing),
    );
    writer.sealed()
}

/// Writes the sections of the units and of the table of names, from the
/// units' names' offsets to each file's module name: the graph's with each
/// file at its place, less those of files removed, and the table `names`.
fn named(
    writer: &mut Writer,
    sections: &Sections<'_>,
    files: &Files<'_>,
    names: &Names<'_>,
) -> Option<()> {
    writer.copied(sections.bytes(Section::UnitNameOffsets));
    if files.removed.is_empty() {
        writer.copied(sections.bytes(Section::UnitFileOffsets));
        placed(writer, sections, files, Section::UnitFiles);
        inserted(writer, sections, files, Section::FileUnits, Fill::Nothing);
    } else {
        units(writer, sections, files)?;
    }
    names.offsets(writer, sections)?;
    if names.files(writer).is_none() {
        placed(writer, sections, files, Section::ModuleFiles);
    }
    if names.modules(writer).is_none() {
        inserted(writer, sections, files, Section::FileModules, Fill::Nothing);
    }
    Some(())
}

/// Writes the sections of the edges into external packages that stand
/// before the files' kinds: the names' offsets, each file's offsets, and
/// each edge's package and line; and returns whether they were copied, the
/// graph's but for the files added, or written again.
fn entering(
    writer: &mut Writer,
    sections: &Sections<'_>,
    files: &Files<'_>,
    outside: &Outside<'_>,
) -> Option<Outward> {
    outside.name_offsets(writer, sections)?;
    if !outside.same() {
        let entering = outside.edges(sections, files);
        entering.offsets(writer)?;
        entering.targets(writer);
        entering.lines(writer);
        return Some(Outward::Written(entering));
    }
    inserted(
        writer,
        sections,
        files,
        Section::ExternalOffsets,
        Fill::Next,
    );
    writer.copied(sections.bytes(Section::ExternalTargets));
    writer.copied(sections.bytes(Section::ExternalLines));
    Some(Outward::Copied)
}

/// Writes the sections of text of the snapshot of `sections`: the paths
/// `merged`, or the graph's where the files are the same; the labels of
/// the edges `rewritten`; the units' names, as the graph holds them; the
/// names of the table `names`; the names of the external packages that
/// `outside` holds; and the names of the missing imports `missing`, or
/// the graph's.
fn texts(
    writer: &mut Writer,
    sections: &Sections<'_>,
    (rewritten, outside, names): (&Rewritten<'_>, &Outside<'_>, &Names<'_>),
    (merged, missing): (Option<&Vec<&str>>, Option<&Missing<'_>>),
) {
    match merged {
        None => writer.copied(sections.bytes(Section::PathText)),
        Some(merged) => writer.texts(merged),
    }
    if rewritten.labels.same() {
        writer.copied(sections.bytes(Section::LabelText));
    } else {
        writer.texts(rewritten.labels.texts());
    }
    writer.copied(sections.bytes(Section::UnitNameText));
    names.text(writer, sections);
    outside.name_text(writer, sections);
    match missing {
        None => writer.copied(sections.bytes(Section::MissingNameText)),
        Some(missing) => missing.text(writer, sections),
    }
}

/// Returns the paths of the files overlaid in their order: `held`, the
/// graph's less those removed, with the files added at their places.
fn merged<'text>(held: &[&'text str], files: &Files<'text>) -> Vec<&'text str> {
    let mut merged = Vec::with_capacity(held.len() + files.added.len());
    let mut added = files.added.iter().zip(&files.before).peekable();
    for (at, path) in held.iter().enumerate() {
        while let Some((first, _)) = added.next_if(|(_, before)| place(**before) == at) {
            merged.push(*first);
        }
        if !files.is_removed(numbered(at)) {
            merged.push(*path);
        }
    }
    merged.extend(added.map(|(path, _)| *path));
    merged
}

/// Writes the three sections of the edge rows: each file's, by its place
/// overlaid, those of a file touched written again, those of every other
/// file the graph's, with each file and target set at its place overlaid.
fn edge_rows(
    writer: &mut Writer,
    sections: &Sections<'_>,
    files: &Files<'_>,
    rewritten: &Rewritten<'_>,
) -> Option<()> {
    let offsets = sections.numbers(Section::RowOffsets);
    let mut degrees = vec![0_usize; place(files.count())];
    for file in (0..files.held()).filter(|file| !files.is_removed(*file)) {
        let rows = between(offsets, place(file))?;
        *degrees.get_mut(place(files.place(file)))? = rows.len();
    }
    for touched in &rewritten.touched {
        *degrees.get_mut(place(touched.place))? = touched.rows.len();
    }
    writer.offsets(degrees.into_iter())?;
    let segments = segments(offsets, files, rewritten)?;
    let moved = !(files.same() && rewritten.sets.same());
    let targets = sections.numbers(Section::RowTargets);
    let target_of = |body: &mut Vec<u8>, range: &Range<usize>| {
        if !moved {
            body.extend_from_slice(bytes(sections, Section::RowTargets, range));
            return;
        }
        for number in targets.get(range.clone()).unwrap_or_default() {
            let placed = match target(number.get()) {
                Target::File(file) => ONE_FILE | files.place(numbered(file)),
                Target::Set(set) => rewritten.sets.place(numbered(set)),
            };
            body.extend_from_slice(&placed.to_le_bytes());
        }
    };
    rows_section(writer, &segments, rewritten, target_of, |row| row.target);
    let manners = sections.numbers(Section::RowManners);
    let labels = &rewritten.labels;
    let manner_of = |body: &mut Vec<u8>, range: &Range<usize>| {
        if labels.same() {
            body.extend_from_slice(bytes(sections, Section::RowManners, range));
            return;
        }
        for manner in manners.get(range.clone()).unwrap_or_default() {
            // A label that no edge keeps is no label of a file that the
            // overlay leaves as it is.
            let placed = labels.manner(manner.get()).unwrap_or(manner.get());
            body.extend_from_slice(&placed.to_le_bytes());
        }
    };
    rows_section(writer, &segments, rewritten, manner_of, |row| row.manner);
    let line_of = |body: &mut Vec<u8>, range: &Range<usize>| {
        body.extend_from_slice(bytes(sections, Section::RowLines, range));
    };
    rows_section(writer, &segments, rewritten, line_of, |row| row.line);
    Some(())
}

/// Writes one section of the edge rows, run by run: a run of the graph's
/// by `held`, and a file's written again by the number that `row` gives of
/// each of its edge rows.
fn rows_section(
    writer: &mut Writer,
    segments: &[Segment],
    rewritten: &Rewritten<'_>,
    held: impl Fn(&mut Vec<u8>, &Range<usize>),
    row: impl Fn(&Row) -> u32,
) {
    writer.section(|body| {
        for segment in segments {
            match segment {
                Segment::Held(range) => held(body, range),
                Segment::Touched(at) => {
                    let rows = rewritten
                        .touched
                        .get(*at)
                        .map_or(&[][..], |file| &file.rows);
                    for written in rows {
                        body.extend_from_slice(&row(written).to_le_bytes());
                    }
                }
            }
        }
    });
}

/// Returns the runs of the edge rows overlaid, in their order: between two
/// files touched or removed, the graph's edge rows of the files that stand
/// between them.
fn segments(offsets: &[U32], files: &Files<'_>, rewritten: &Rewritten<'_>) -> Option<Vec<Segment>> {
    let at = |file: u32| offsets.get(place(file)).map(|offset| place(offset.get()));
    // Each file touched or removed, by how many of the graph's files stand
    // before it, a file added before the graph's file at that place: and
    // the file touched, none for one removed.
    let mut bounds: Vec<(u32, bool, Option<usize>)> = Vec::new();
    for (touched, file) in rewritten.touched.iter().enumerate() {
        let bound = file.held.unwrap_or_else(|| files.held_before(file.place));
        bounds.push((bound, file.held.is_some(), Some(touched)));
    }
    bounds.extend(files.removed.iter().map(|file| (*file, true, None)));
    bounds.sort_unstable();
    let mut segments = Vec::with_capacity(2 * bounds.len() + 1);
    let mut next = 0;
    for (bound, held, touched) in bounds {
        segments.push(Segment::Held(at(next)?..at(bound)?));
        segments.extend(touched.map(Segment::Touched));
        next = if held { bound + 1 } else { bound };
    }
    segments.push(Segment::Held(at(next)?..at(files.held())?));
    segments.retain(|segment| !matches!(segment, Segment::Held(range) if range.is_empty()));
    Some(segments)
}

/// Writes the two sections of the target sets: the graph's where neither
/// they nor the files move, and otherwise each at its place overlaid, the
/// graph's with each file at its place.
fn target_sets(
    writer: &mut Writer,
    sections: &Sections<'_>,
    files: &Files<'_>,
    rewritten: &Rewritten<'_>,
) -> Option<()> {
    if files.same() && rewritten.sets.same() {
        writer.copied(sections.bytes(Section::TargetOffsets));
        writer.copied(sections.bytes(Section::TargetFiles));
        return Some(());
    }
    let offsets = sections.numbers(Section::TargetOffsets);
    let set_files = sections.numbers(Section::TargetFiles);
    let held = |set: u32| set_files.get(between(offsets, place(set))?);
    let count = u32::try_from(offsets.len().saturating_sub(1)).ok()?;
    let all: Vec<Stands> = (0..count).map(Stands::Held).collect();
    let order = rewritten.sets.order.as_deref().unwrap_or(&all);
    let sizes = order.iter().map(|stands| match stands {
        Stands::Held(set) => held(*set).map_or(0, <[U32]>::len),
        Stands::Brought(brought) => brought.len(),
    });
    writer.offsets(sizes)?;
    writer.section(|body| {
        for stands in order {
            match stands {
                Stands::Held(set) => {
                    for file in held(*set).unwrap_or_default() {
                        body.extend_from_slice(&files.place(file.get()).to_le_bytes());
                    }
                }
                Stands::Brought(brought) => {
                    for file in brought {
                        body.extend_from_slice(&file.to_le_bytes());
                    }
                }
            }
        }
    });
    Some(())
}

/// Writes `section`, which names files or the number that stands for none,
/// with each file at its place overlaid.
fn placed(writer: &mut Writer, sections: &Sections<'_>, files: &Files<'_>, section: Section) {
    if files.same() {
        writer.copied(sections.bytes(section));
        return;
    }
    let held = sections.numbers(section);
    writer.numbers(held.iter().map(|file| match file.get() {
        NONE => NONE,
        file => files.place(file),
    }));
}

/// Writes `section`, which keeps a number for each file, or an offset for
/// each and one more, with an item for each file added at its place: `fill`.
fn inserted(
    writer: &mut Writer,
    sections: &Sections<'_>,
    files: &Files<'_>,
    section: Section,
    fill: Fill,
) {
    if files.same() {
        writer.copied(sections.bytes(section));
        return;
    }
    let held = sections.numbers(section);
    let mut numbers = Vec::with_capacity(held.len() + files.added.len());
    let mut before = files.before.iter().peekable();
    for (at, number) in held.iter().enumerate() {
        while before.next_if(|first| place(**first) == at).is_some() {
            numbers.push(match fill {
                Fill::Nothing => NONE,
                Fill::Next => number.get(),
            });
        }
        if !files.is_removed(numbered(at)) {
            numbers.push(number.get());
        }
    }
    numbers.extend(before.map(|_| NONE));
    writer.numbers(numbers.into_iter());
}

/// Writes the kinds of the files overlaid: each added of the kind that its
/// path gives.
fn kinds(writer: &mut Writer, sections: &Sections<'_>, files: &Files<'_>) {
    let held = sections.bytes(Section::Kinds);
    if files.same() {
        writer.copied(held);
        return;
    }
    let mut bytes = Vec::with_capacity(held.len() + files.added.len());
    let mut added = files.added.iter().zip(&files.before).peekable();
    for (at, byte) in held.iter().enumerate() {
        while let Some((path, _)) = added.next_if(|(_, before)| place(**before) == at) {
            bytes.push(kind(path).byte());
        }
        if !files.is_removed(numbered(at)) {
            bytes.push(*byte);
        }
    }
    bytes.extend(added.map(|(path, _)| kind(path).byte()));
    writer.bytes(bytes.into_iter());
}

/// Returns the bytes of the numbers in `range` of `section`.
fn bytes<'bytes>(
    sections: &Sections<'bytes>,
    section: Section,
    range: &Range<usize>,
) -> &'bytes [u8] {
    let (start, end) = (range.start.saturating_mul(4), range.end.saturating_mul(4));
    sections.bytes(section).get(start..end).unwrap_or_default()
}

/// Returns `at`, a place in a list of a snapshot, as a number of 4 bytes;
/// none past them, which no snapshot that opened holds.
fn numbered(at: usize) -> u32 {
    u32::try_from(at).unwrap_or(NONE)
}
