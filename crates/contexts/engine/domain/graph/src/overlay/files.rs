// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files of a graph overlaid: the graph's own and those that an overlay adds, in the order of their paths.
//!
//! A file added stands among the graph's by its path, so each of the
//! graph's files moves past the files added before it, and back over the
//! files removed before it, and keeps its place among the graph's own:
//! every list that a snapshot keeps in the order of the files keeps its
//! order.

#[cfg(test)]
use std::cell::Cell;
use std::collections::{BTreeSet, HashMap, HashSet};

use super::assumed::Overlay;
use super::error::OverlayError;
use crate::snapshot::{ONE_FILE, Section, Sections, place};

/// The files of a graph overlaid, in the order of their paths.
pub(super) struct Files<'given> {
    /// How many files the graph holds.
    held: u32,
    /// The paths added, rising: none of them a file of the graph.
    pub(super) added: Vec<&'given str>,
    /// For each path added, how many of the graph's files stand before it.
    pub(super) before: Vec<u32>,
    /// The places among the graph's files of the files removed, rising.
    pub(super) removed: Vec<u32>,
    /// For each of the graph's files, its place among the files overlaid,
    /// and for one removed the place of the file after it; empty where no
    /// file is added or removed, as each keeps its place.
    places: Vec<u32>,
}

impl<'given> Files<'given> {
    /// Returns the files of the graph whose sections are `sections`
    /// overlaid by `overlay`: the files that it adds, the ends of each
    /// import that it adds, and each file whose edges or edges into
    /// external packages it gives, and their targets, where the graph holds
    /// no file at their paths.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoFile`] for the first path removed at which
    /// the graph holds no file, and [`OverlayError::Removed`] for the first
    /// that the overlay names besides; [`OverlayError::Nested`] for the
    /// first path added that a file of the graph overlaid stands under, or
    /// that stands under one; and [`OverlayError::TooLarge`] where the files
    /// are more than a snapshot counts.
    pub(super) fn of(
        sections: &Sections<'_>,
        overlay: &'given Overlay,
    ) -> Result<Self, OverlayError> {
        let paths = sections.texts(Section::PathOffsets, Section::PathText);
        if let Some(path) = overlay
            .removed
            .iter()
            .find(|path| paths.find(path).is_none())
        {
            return Err(OverlayError::NoFile {
                path: path.to_string(),
            });
        }
        if !overlay.removed.is_empty() {
            let named: BTreeSet<&str> = overlay.named().collect();
            let twice = overlay.removed.iter().find(|path| named.contains(&***path));
            if let Some(path) = twice {
                return Err(OverlayError::Removed {
                    path: path.to_string(),
                });
            }
        }
        let files = Self::placed(sections, overlay).ok_or(OverlayError::TooLarge)?;
        if let Some((path, other)) = files.nested(sections) {
            return Err(OverlayError::Nested {
                path: path.to_owned(),
                other,
            });
        }
        Ok(files)
    }

    /// Returns the first path added, in order, that a file of the graph
    /// overlaid stands under, or that stands under one, with the first such
    /// file.
    ///
    /// The files under a path added are found by one lower-bound search of
    /// the graph's paths and one of the paths added, both sorted; the files
    /// above it, by one lookup in [`Folders`] for each of its folders, from
    /// the top down. Its time is the bytes of the paths, times the
    /// logarithm of the files.
    fn nested(&self, sections: &Sections<'_>) -> Option<(&'given str, String)> {
        if self.added.is_empty() {
            return None;
        }
        let paths = sections.texts(Section::PathOffsets, Section::PathText);
        let kept = |file: &usize| u32::try_from(*file).is_ok_and(|file| !self.is_removed(file));
        let held = (0..paths.len())
            .filter(kept)
            .filter_map(|file| paths.text(file));
        let folders = Folders::of(held.chain(self.added.iter().copied()));
        for path in &self.added {
            let folder = format!("{path}/");
            let (mut first, mut high) = (0, paths.len());
            while first < high {
                let middle = first + (high - first) / 2;
                read(folder.len());
                if paths
                    .bytes(middle)
                    .is_some_and(|text| text < folder.as_bytes())
                {
                    first = middle + 1;
                } else {
                    high = middle;
                }
            }
            while u32::try_from(first).is_ok_and(|file| self.is_removed(file)) {
                first += 1;
            }
            let under_held = paths.text(first).filter(|text| text.starts_with(&folder));
            let under = self.added.partition_point(|other| {
                read(folder.len());
                other.as_bytes() < folder.as_bytes()
            });
            let under_added = self
                .added
                .get(under)
                .filter(|other| other.starts_with(&folder))
                .copied();
            let above = folders.file_above(path);
            let others = [under_held, under_added, above];
            if let Some(other) = others.into_iter().flatten().min() {
                return Some((path, other.to_owned()));
            }
        }
        None
    }

    /// Returns the files overlaid, each added at its place and each removed
    /// taken away; none where they are more than a snapshot counts.
    fn placed(sections: &Sections<'_>, overlay: &'given Overlay) -> Option<Self> {
        let paths = sections.texts(Section::PathOffsets, Section::PathText);
        // The paths that the overlay names often repeat: each is looked for once.
        let named: HashSet<&str> = overlay.adding().collect();
        let added = named.into_iter().filter(|path| paths.find(path).is_none());
        let added: BTreeSet<&str> = added.collect();
        let added: Vec<&str> = added.into_iter().collect();
        let removed = overlay.removed.iter().filter_map(|path| paths.find(path));
        let removed: Vec<u32> = removed.map(u32::try_from).collect::<Result<_, _>>().ok()?;
        let held = u32::try_from(paths.len()).ok()?;
        let count = u32::try_from(added.len()).ok()?;
        held.checked_add(count).filter(|files| *files < ONE_FILE)?;
        let mut before = Vec::with_capacity(added.len());
        let mut at = 0;
        for path in &added {
            while paths.bytes(at).is_some_and(|held| held < path.as_bytes()) {
                at += 1;
            }
            before.push(u32::try_from(at).ok()?);
        }
        let mut places = Vec::new();
        if !added.is_empty() || !removed.is_empty() {
            let (mut moved, mut gone) = (0_u32, 0_u32);
            places.reserve(paths.len());
            for file in 0..held {
                while before.get(place(moved)).is_some_and(|first| *first <= file) {
                    moved += 1;
                }
                places.push((file + moved).checked_sub(gone)?);
                gone += u32::from(removed.binary_search(&file).is_ok());
            }
        }
        Some(Self {
            held,
            added,
            before,
            removed,
            places,
        })
    }

    /// Returns whether every file of the graph keeps its place: none is
    /// added and none removed.
    pub(super) fn same(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty()
    }

    /// Returns how many files the graph holds.
    pub(super) const fn held(&self) -> u32 {
        self.held
    }

    /// Returns how many files the graph overlaid holds.
    pub(super) fn count(&self) -> u32 {
        let added = u32::try_from(self.added.len()).unwrap_or(u32::MAX);
        let removed = u32::try_from(self.removed.len()).unwrap_or(0);
        self.held.saturating_add(added).saturating_sub(removed)
    }

    /// Returns whether the graph's file at `file` is removed.
    pub(super) fn is_removed(&self, file: u32) -> bool {
        self.removed.binary_search(&file).is_ok()
    }

    /// Returns the place among the files overlaid of the graph's file at
    /// `file`; for one removed, that of the file after it.
    pub(super) fn place(&self, file: u32) -> u32 {
        if self.same() {
            return file;
        }
        self.places.get(place(file)).copied().unwrap_or(file)
    }

    /// Returns the place among the files overlaid of the file added at
    /// `added` of the paths added.
    pub(super) fn added_place(&self, added: usize) -> Option<u32> {
        let before = *self.before.get(added)?;
        let gone = self.removed.partition_point(|file| *file < before);
        let kept = before.checked_sub(u32::try_from(gone).ok()?)?;
        kept.checked_add(u32::try_from(added).ok()?)
    }

    /// Returns the place among the files overlaid of the file at `path`,
    /// the graph's or one added; none where neither is at it, or the file
    /// is removed.
    pub(super) fn find(&self, sections: &Sections<'_>, path: &str) -> Option<u32> {
        let paths = sections.texts(Section::PathOffsets, Section::PathText);
        if let Some(file) = paths.find(path) {
            let file = u32::try_from(file).ok()?;
            return (!self.is_removed(file)).then(|| self.place(file));
        }
        let added = self.added.binary_search(&path).ok()?;
        self.added_place(added)
    }

    /// Returns how many of the graph's files, those removed among them,
    /// stand before the file added at `place` among the files overlaid.
    pub(super) fn held_before(&self, place: u32) -> u32 {
        let (mut low, mut high) = (0, self.added.len());
        while low < high {
            let middle = low + (high - low) / 2;
            if self.added_place(middle).is_some_and(|at| at < place) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        self.before.get(low).copied().unwrap_or(self.held)
    }

    /// Returns the graph's file at `place` among the files overlaid; none
    /// where a file added stands there.
    pub(super) fn held_at(&self, place: u32) -> Option<u32> {
        if self.same() {
            return Some(place);
        }
        let mut at = self.places.partition_point(|held| *held < place);
        while u32::try_from(at).is_ok_and(|file| self.is_removed(file)) {
            at += 1;
        }
        let file = u32::try_from(at).ok()?;
        (self.places.get(at) == Some(&place)).then_some(file)
    }
}

/// The files of the graph overlaid, the graph's and those added, as a tree
/// of their names: each name keyed by the folder that holds it. A file
/// above a path is found by one lookup for each of the path's folders, from
/// the top down, each reading that folder's own name and never the whole
/// path to it.
struct Folders<'text> {
    /// Each name, by the number of the folder that holds it, 0 for the
    /// top: the number of the folder that it names, and whether a file
    /// stands at it.
    names: HashMap<(usize, &'text str), (usize, bool)>,
}

impl<'text> Folders<'text> {
    /// Returns the tree of the names of `paths`.
    fn of(paths: impl Iterator<Item = &'text str>) -> Self {
        let mut names = HashMap::new();
        for path in paths {
            let mut folder = 0;
            let mut rest = path.split('/').peekable();
            while let Some(name) = rest.next() {
                read(name.len() + 1);
                let next = names.len() + 1;
                let entry: &mut (usize, bool) =
                    names.entry((folder, name)).or_insert((next, false));
                entry.1 |= rest.peek().is_none();
                folder = entry.0;
            }
        }
        Self { names }
    }

    /// Returns the first file, from the top down, that `path` stands
    /// under; none where no file of the tree holds it.
    fn file_above<'path>(&self, path: &'path str) -> Option<&'path str> {
        let mut folder = 0;
        let mut start = 0;
        for (end, _) in path.match_indices('/') {
            let name = path.get(start..end)?;
            read(name.len() + 1);
            let (inside, file) = *self.names.get(&(folder, name))?;
            if file {
                return path.get(..end);
            }
            (folder, start) = (inside, end + 1);
        }
        None
    }
}

#[cfg(test)]
thread_local! {
    /// How many bytes of paths the searches for nested paths of this
    /// thread have read.
    static READ: Cell<usize> = const { Cell::new(0) };
}

/// Counts `bytes` more bytes of paths read by a search for nested paths:
/// a name looked up or put in [`Folders`], or a path compared in a search,
/// counted at the length of the path asked.
fn read(bytes: usize) {
    #[cfg(test)]
    READ.with(|read| read.set(read.get() + bytes));
    #[cfg(not(test))]
    let _ = bytes;
}

/// Returns how many bytes of paths the searches for nested paths of this
/// thread have read, and starts the count again.
#[cfg(test)]
pub(super) fn bytes_read() -> usize {
    READ.with(Cell::take)
}
