// SPDX-License-Identifier: MIT OR Apache-2.0
//! The layout of a snapshot: a header of 28 bytes, a table of 32 entries, then the 32 sections, one after the other in the table's order.
//!
//! The header is the signature, 12 bytes; the version, its major and then
//! its minor, a number of 4 bytes each; and the seal, 8 bytes: the seal of
//! `facts`, of the 20 bytes before it and of every byte after it. An entry
//! of the table is two numbers of 8 bytes: where its section starts,
//! counted from the first byte of the snapshot, and how many bytes it
//! holds. Every number is little-endian.
//! The first section starts where the table ends, each next one where the
//! one before it ends, and the last ends where the bytes of minor 0 end:
//! what a later minor appends follows it. The sections of numbers of 4
//! bytes come first, then the sections of bytes, so that every number
//! stands at a multiple of 4 from the snapshot's start.

use facts::Version;

/// The signature that every snapshot opens with: 12 bytes of ASCII.
pub(crate) const SIGNATURE: [u8; 12] = *b"frozen graph";

/// The version of the layout that this crate writes, and the major that
/// it reads: 1.0.
///
/// A minor appends bytes after the last section of the minor before it,
/// and changes nothing that an earlier minor wrote, so that a reader of an
/// earlier minor reads a later one whole and ignores what it appends. Any
/// other change, a section added among the 32 or a number of another
/// width among them, is a new major, which a reader of another major
/// refuses. A snapshot is kept to save a freeze, so a new major costs one
/// freeze of each graph. Before the first release no snapshot has a
/// reader, and no change raises either number, as `docs/versioning.md`
/// says of a format's: bytes that a layout of another table wrote under
/// these numbers hold their seal and do not open, since their first
/// section does not start where this table ends.
pub const VERSION: Version = Version { major: 1, minor: 0 };

/// Where the major stands: after the signature.
pub(crate) const MAJOR_AT: usize = 12;

/// Where the minor stands: after the major.
pub(crate) const MINOR_AT: usize = 16;

/// Where the version ends and the seal starts: the bytes before it are the
/// signature and the version.
pub(crate) const SEALED_FROM: usize = 20;

/// How many bytes the header holds: the signature, the version and the seal.
pub(crate) const HEADER: usize = 28;

/// How many bytes an entry of the table holds: a start and a length.
pub(crate) const ENTRY: usize = 16;

/// How many sections a snapshot holds.
pub(crate) const SECTIONS: usize = 32;

/// How many external packages a snapshot holds at most: 65,536, so that
/// opening keeps the list of the packages in use on the stack.
pub(crate) const EXTERNALS: usize = 1 << 16;

/// Where the table ends and the first section starts.
pub(crate) const TABLE_END: usize = HEADER + SECTIONS * ENTRY;

/// The bit that marks an edge row's target as one file that the edge row
/// holds itself, and not a target set: the highest bit of a number of 4
/// bytes, so that a snapshot holds fewer files than that bit's value.
pub(crate) const ONE_FILE: u32 = 1 << 31;

/// The number that stands for "none" where a section keeps a unit or a
/// module name for each file, or a file for each dotted name: no list of
/// a snapshot is long enough to hold an item at it.
pub(crate) const NONE: u32 = u32::MAX;

/// Names a section of a snapshot, in the order of the table.
///
/// A section of offsets holds one number more than the items it bounds:
/// item `i` lies between its numbers `i` and `i + 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Section {
    /// For each file in the order of the paths, where its path starts in
    /// [`Section::PathText`], and where the last one ends.
    PathOffsets,
    /// For each file, where its edge rows start in [`Section::RowTargets`],
    /// [`Section::RowManners`] and [`Section::RowLines`], and where the
    /// last file's end. An edge row is the file's edges of one manner and one
    /// line, one into each file of a target set.
    RowOffsets,
    /// For each edge row, by its file, its manner and its line in order,
    /// what its edges go to: where they go to one file, that file with the
    /// highest bit set, so that the row holds it itself; otherwise the target
    /// set of two files or more that they go to.
    RowTargets,
    /// For each edge row in the order of [`Section::RowTargets`], its manner.
    RowManners,
    /// For each edge row in the order of [`Section::RowTargets`], the line that
    /// its edges keep, or 0 where they keep none. The edges by their
    /// target are no section: a graph derives them from the edge rows.
    RowLines,
    /// For each target set, in the order of their files, where its files
    /// start in [`Section::TargetFiles`], and where the last target set's end.
    TargetOffsets,
    /// For each target set, its files in order: two or more, since an edge
    /// row into one file holds it itself, and no two target sets the same.
    TargetFiles,
    /// For each label in order, where it starts in [`Section::LabelText`],
    /// and where the last one ends.
    LabelOffsets,
    /// For each unit in the order of the names, where its name starts in
    /// [`Section::UnitNameText`], and where the last one ends.
    UnitNameOffsets,
    /// For each unit, where its files start in [`Section::UnitFiles`], and
    /// where the last unit's end.
    UnitFileOffsets,
    /// For each unit, its files in order.
    UnitFiles,
    /// For each file, its unit, or the number that stands for none.
    FileUnits,
    /// For each dotted name that gives something, in order, once for each
    /// file that it gives, where it starts in
    /// [`Section::ModuleNameText`], and where the last one ends.
    ModuleNameOffsets,
    /// For each dotted name in the order of
    /// [`Section::ModuleNameOffsets`], a file that it gives, the files of
    /// one name in their order, or the number that stands for none where
    /// it gives a package with no file.
    ModuleFiles,
    /// For each file, its module name, one of the dotted names that give
    /// it, or the number that stands for none.
    FileModules,
    /// For each external package in the order of the names, where its
    /// name starts in [`Section::ExternalNameText`], and where the last
    /// one ends.
    ExternalNameOffsets,
    /// For each file, where its edges into external packages start in
    /// [`Section::ExternalTargets`] and [`Section::ExternalLoads`], and
    /// where the last file's end.
    ExternalOffsets,
    /// For each edge into an external package, by its file, its package,
    /// its hop word and its means in order, the package that it goes into.
    ExternalTargets,
    /// For each edge in the order of [`Section::ExternalTargets`], the
    /// line that it keeps, or 0 where it keeps none.
    ExternalLines,
    /// For each file, where its missing imports start in
    /// [`Section::MissingNameOffsets`] and [`Section::MissingLoads`], and
    /// where the last file's end.
    MissingOffsets,
    /// For each missing import, by its file, its name and its hop word in
    /// order, where its name starts in [`Section::MissingNameText`], and
    /// where the last one ends.
    MissingNameOffsets,
    /// For each missing import in the order of
    /// [`Section::MissingNameOffsets`], the line that it keeps, or 0 where
    /// it keeps none.
    MissingLines,
    /// For each file, a byte for its kind.
    Kinds,
    /// For each edge in the order of [`Section::ExternalTargets`], a byte
    /// for its hop word and its means: four for each hop word before its
    /// own, at import, later, then for types only, and one for each means
    /// before its own, an import statement, a declaration, then a call.
    ExternalLoads,
    /// For each missing import, a byte for its hop word.
    MissingLoads,
    /// For each missing import, a byte for how it fails, as
    /// [`Fails::byte`](crate::Fails::byte) says.
    MissingFails,
    /// The paths, one after the other in order, in UTF-8.
    PathText,
    /// The labels of the mechanisms, one after the other in order, in UTF-8.
    LabelText,
    /// The units' names, one after the other in order, in UTF-8.
    UnitNameText,
    /// The dotted names that give something, one after the other in
    /// order, each written once for each file that it gives, in UTF-8.
    ModuleNameText,
    /// The external packages' names, one after the other in order, in
    /// UTF-8.
    ExternalNameText,
    /// The missing imports' names, one after the other in their order, in
    /// UTF-8.
    MissingNameText,
}

impl Section {
    /// Every section, in the order of the table.
    pub const ALL: [Self; SECTIONS] = [
        Self::PathOffsets,
        Self::RowOffsets,
        Self::RowTargets,
        Self::RowManners,
        Self::RowLines,
        Self::TargetOffsets,
        Self::TargetFiles,
        Self::LabelOffsets,
        Self::UnitNameOffsets,
        Self::UnitFileOffsets,
        Self::UnitFiles,
        Self::FileUnits,
        Self::ModuleNameOffsets,
        Self::ModuleFiles,
        Self::FileModules,
        Self::ExternalNameOffsets,
        Self::ExternalOffsets,
        Self::ExternalTargets,
        Self::ExternalLines,
        Self::MissingOffsets,
        Self::MissingNameOffsets,
        Self::MissingLines,
        Self::Kinds,
        Self::ExternalLoads,
        Self::MissingLoads,
        Self::MissingFails,
        Self::PathText,
        Self::LabelText,
        Self::UnitNameText,
        Self::ModuleNameText,
        Self::ExternalNameText,
        Self::MissingNameText,
    ];

    /// Returns whether the section holds numbers of 4 bytes, and not bytes.
    pub(crate) const fn holds_numbers(self) -> bool {
        match self {
            Self::PathOffsets
            | Self::RowOffsets
            | Self::RowTargets
            | Self::RowManners
            | Self::RowLines
            | Self::TargetOffsets
            | Self::TargetFiles
            | Self::LabelOffsets
            | Self::UnitNameOffsets
            | Self::UnitFileOffsets
            | Self::UnitFiles
            | Self::FileUnits
            | Self::ModuleNameOffsets
            | Self::ModuleFiles
            | Self::FileModules
            | Self::ExternalNameOffsets
            | Self::ExternalOffsets
            | Self::ExternalTargets
            | Self::ExternalLines
            | Self::MissingOffsets
            | Self::MissingNameOffsets
            | Self::MissingLines => true,
            Self::Kinds
            | Self::ExternalLoads
            | Self::MissingLoads
            | Self::MissingFails
            | Self::PathText
            | Self::LabelText
            | Self::UnitNameText
            | Self::ModuleNameText
            | Self::ExternalNameText
            | Self::MissingNameText => false,
        }
    }
}

/// Where a section lies in the bytes of a snapshot: from `start` up to, and
/// not including, `end`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Span {
    /// The first byte of the section.
    pub(crate) start: usize,
    /// The byte after its last.
    pub(crate) end: usize,
}

/// Where each section of one snapshot lies: the sections stand one after
/// the other in the order of the table, so 33 places bound the 32 of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Layout {
    /// Where the first section starts, then where each section ends.
    bounds: [usize; SECTIONS + 1],
}

impl Layout {
    /// Returns the layout of sections that lie between `bounds`: the first
    /// from the first place to the second, and each next one from where the
    /// one before it ends.
    pub(crate) const fn new(bounds: &[usize; SECTIONS + 1]) -> Self {
        Self { bounds: *bounds }
    }

    /// Returns where `section` lies: between the two places at its place
    /// in the table, which is its place among the alternatives of
    /// [`Section`].
    pub(crate) fn span(&self, section: Section) -> Span {
        let at = section as usize;
        match (self.bounds.get(at), self.bounds.get(at + 1)) {
            (Some(start), Some(end)) => Span {
                start: *start,
                end: *end,
            },
            _ => Span::default(),
        }
    }
}
