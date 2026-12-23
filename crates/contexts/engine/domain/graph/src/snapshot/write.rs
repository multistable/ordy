// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes a graph's content as the bytes of a snapshot: the header, the table, and each section in the table's order.
//!
//! The content arrives in its order: the paths, the labels, the units'
//! names and the module names each rising and none twice, the edge rows of
//! edges by their file, their manner and their line, and the target sets
//! that they go to in the order of their files. The writer derives the
//! rest: each file's unit and each file's module name.

use super::layout::{HEADER, Layout, NONE, SEALED_FROM, SECTIONS, SIGNATURE, TABLE_END, VERSION};
use super::owned::Snapshot;
use crate::kind::Kind;

/// An edge row as a snapshot keeps it: one file's edges of one manner
/// and one line, into one file or one into each file of a target set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EdgeRow {
    /// The file that the edges go from, by its place among the paths.
    pub(crate) from: u32,
    /// What they go to, as the section of the edge rows' targets keeps it:
    /// one file with the highest bit set, or a target set by its place
    /// among the target sets.
    pub(crate) target: u32,
    /// Their manner, as one number.
    pub(crate) manner: u32,
    /// Their line, as one number: 0 for none.
    pub(crate) line: u32,
}

/// The content of a graph, in its order.
pub(crate) struct Content<'given> {
    /// The paths, rising, none twice.
    pub(crate) paths: Vec<&'given str>,
    /// The kind of each file, in the order of the paths.
    pub(crate) kinds: Vec<Kind>,
    /// The labels of the mechanisms, rising, none twice.
    pub(crate) labels: Vec<&'given str>,
    /// The edge rows, by their file, their manner and their line, no
    /// two of one file, one manner and one line, and no edge in two edge rows.
    pub(crate) rows: Vec<EdgeRow>,
    /// The target sets that edge rows go to, in the order of their files,
    /// each its files rising, two or more, none twice and each an edge
    /// row's.
    pub(crate) sets: Vec<Vec<u32>>,
    /// The units by their names, rising, none twice, each with its files,
    /// rising, none twice, and no file in two units.
    pub(crate) units: Vec<(&'given str, Vec<u32>)>,
    /// The dotted names that give something, rising, none twice, each with
    /// the file that it gives, or none where it gives a package with no
    /// file.
    pub(crate) modules: Vec<(&'given str, Option<u32>)>,
    /// For each file in the order of the paths, the place of its module
    /// name among the dotted names, one that gives the file, or none.
    pub(crate) own: Vec<Option<u32>>,
    /// The external packages' import roots, rising, none twice.
    pub(crate) externals: Vec<&'given str>,
    /// The edges into external packages: the file, the package and the
    /// byte of the hop word and the means, rising, none twice, each with the
    /// number that keeps its line.
    pub(crate) entering: Vec<(u32, u32, u8, u32)>,
    /// The missing imports: the file, the name and the byte of the hop
    /// word, rising, none twice, each with the number that keeps its line
    /// and the byte of how it fails.
    pub(crate) missing: Vec<(u32, &'given str, u8, u32, u8)>,
}

/// Returns the snapshot of `content`; none where a list of it is longer
/// than a number of 4 bytes counts.
pub(crate) fn written(content: &Content<'_>) -> Option<Snapshot> {
    let files = content.paths.len();
    let mut file_units = vec![NONE; files];
    for (unit, (_, members)) in content.units.iter().enumerate() {
        for member in members {
            *file_units.get_mut(usize::try_from(*member).ok()?)? = numbered(unit)?;
        }
    }
    let unit_names: Vec<&str> = content.units.iter().map(|(name, _)| *name).collect();
    let unit_sizes = content.units.iter().map(|(_, members)| members.len());
    let module_names: Vec<&str> = content.modules.iter().map(|(name, _)| *name).collect();
    let missing_names: Vec<&str> = content.missing.iter().map(|(_, name, ..)| *name).collect();
    let entering = content.entering.iter();
    let missing = content.missing.iter();

    let mut writer = Writer::default();
    writer.offsets(content.paths.iter().map(|path| path.len()))?;
    writer.offsets(degrees(files, content.rows.iter().map(|row| row.from)).into_iter())?;
    writer.numbers(content.rows.iter().map(|row| row.target));
    writer.numbers(content.rows.iter().map(|row| row.manner));
    writer.numbers(content.rows.iter().map(|row| row.line));
    writer.offsets(content.sets.iter().map(Vec::len))?;
    writer.numbers(content.sets.iter().flatten().copied());
    writer.offsets(content.labels.iter().map(|label| label.len()))?;
    writer.offsets(unit_names.iter().map(|name| name.len()))?;
    writer.offsets(unit_sizes)?;
    writer.numbers(
        content
            .units
            .iter()
            .flat_map(|(_, members)| members.iter().copied()),
    );
    writer.numbers(file_units.into_iter());
    writer.offsets(module_names.iter().map(|name| name.len()))?;
    writer.numbers(content.modules.iter().map(|(_, file)| file.unwrap_or(NONE)));
    writer.numbers(content.own.iter().map(|module| module.unwrap_or(NONE)));
    writer.offsets(content.externals.iter().map(|name| name.len()))?;
    writer.offsets(degrees(files, entering.clone().map(|(file, ..)| *file)).into_iter())?;
    writer.numbers(entering.clone().map(|(_, package, ..)| *package));
    writer.numbers(entering.clone().map(|(.., line)| *line));
    writer.offsets(degrees(files, missing.clone().map(|(file, ..)| *file)).into_iter())?;
    writer.offsets(missing_names.iter().map(|name| name.len()))?;
    writer.numbers(missing.clone().map(|(_, _, _, line, _)| *line));
    writer.bytes(content.kinds.iter().map(|kind| kind.byte()));
    writer.bytes(entering.map(|(_, _, loads, _)| *loads));
    writer.bytes(missing.clone().map(|(_, _, loads, ..)| *loads));
    writer.bytes(missing.map(|(.., fails)| *fails));
    writer.texts(&content.paths);
    writer.texts(&content.labels);
    writer.texts(&unit_names);
    writer.texts(&module_names);
    writer.texts(&content.externals);
    writer.texts(&missing_names);
    writer.sealed()
}

/// Returns `place` as the number of a unit; none where it is past the
/// numbers of 4 bytes, or is the one that stands for "none".
fn numbered(place: usize) -> Option<u32> {
    u32::try_from(place).ok().filter(|number| *number != NONE)
}

/// Returns how many items each of `files` files has, where `of` gives the
/// file of each item.
fn degrees(files: usize, of: impl Iterator<Item = u32>) -> Vec<usize> {
    let mut degrees = vec![0_usize; files];
    for file in of {
        if let Some(degree) = usize::try_from(file)
            .ok()
            .and_then(|file| degrees.get_mut(file))
        {
            *degree += 1;
        }
    }
    degrees
}

/// The sections of a snapshot as they are written, one after the other.
#[derive(Default)]
pub(crate) struct Writer {
    /// The sections' bytes, in the table's order.
    body: Vec<u8>,
    /// How many bytes each section written so far holds.
    lengths: Vec<usize>,
}

impl Writer {
    /// Returns a writer that holds `bytes` of sections before it grows.
    pub(crate) fn with_capacity(bytes: usize) -> Self {
        Self {
            body: Vec::with_capacity(bytes),
            lengths: Vec::with_capacity(SECTIONS),
        }
    }

    /// Writes a section of numbers.
    pub(crate) fn numbers(&mut self, numbers: impl Iterator<Item = u32>) {
        let before = self.body.len();
        for number in numbers {
            self.body.extend_from_slice(&number.to_le_bytes());
        }
        self.lengths.push(self.body.len() - before);
    }

    /// Writes a section of offsets: 0, then where each item of `sizes`
    /// ends; none where an offset is past what a number of 4 bytes counts.
    pub(crate) fn offsets(&mut self, sizes: impl Iterator<Item = usize>) -> Option<()> {
        let mut offsets = vec![0_u32];
        let mut end = 0_usize;
        for size in sizes {
            end = end.checked_add(size)?;
            offsets.push(u32::try_from(end).ok()?);
        }
        self.numbers(offsets.into_iter());
        Some(())
    }

    /// Writes a section of bytes.
    pub(crate) fn bytes(&mut self, bytes: impl Iterator<Item = u8>) {
        let before = self.body.len();
        self.body.extend(bytes);
        self.lengths.push(self.body.len() - before);
    }

    /// Writes a section that is `bytes` as they are, as another
    /// snapshot holds it.
    pub(crate) fn copied(&mut self, bytes: &[u8]) {
        self.section(|body| body.extend_from_slice(bytes));
    }

    /// Writes a section of what `write` appends to the bytes.
    pub(crate) fn section(&mut self, write: impl FnOnce(&mut Vec<u8>)) {
        let before = self.body.len();
        write(&mut self.body);
        self.lengths.push(self.body.len() - before);
    }

    /// Writes a section of texts, one after the other.
    pub(crate) fn texts(&mut self, texts: &[&str]) {
        self.bytes(texts.iter().flat_map(|text| text.bytes()));
    }

    /// Returns the snapshot of the sections written: the header, the table
    /// that states where each lies, the sections, and the seal of them all;
    /// none unless every section of the table was written.
    pub(crate) fn sealed(self) -> Option<Snapshot> {
        let lengths: [usize; SECTIONS] = self.lengths.try_into().ok()?;
        let mut bounds = [TABLE_END; SECTIONS + 1];
        let mut bytes = Vec::with_capacity(TABLE_END.checked_add(self.body.len())?);
        bytes.extend_from_slice(&SIGNATURE);
        bytes.extend_from_slice(&VERSION.major.to_le_bytes());
        bytes.extend_from_slice(&VERSION.minor.to_le_bytes());
        bytes.extend_from_slice(&[0; HEADER - SEALED_FROM]);
        let mut start = TABLE_END;
        for (length, end) in lengths.into_iter().zip(bounds.iter_mut().skip(1)) {
            bytes.extend_from_slice(&u64::try_from(start).ok()?.to_le_bytes());
            bytes.extend_from_slice(&u64::try_from(length).ok()?.to_le_bytes());
            start = start.checked_add(length)?;
            *end = start;
        }
        bytes.extend_from_slice(&self.body);
        let seal = facts::seal(&[bytes.get(..SEALED_FROM)?, bytes.get(HEADER..)?]);
        for (slot, byte) in bytes.iter_mut().skip(SEALED_FROM).zip(seal) {
            *slot = byte;
        }
        Some(Snapshot::new(bytes, &Layout::new(&bounds)))
    }
}
