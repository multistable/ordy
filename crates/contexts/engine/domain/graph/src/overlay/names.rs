// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table of names of a graph overlaid: what each dotted name gives, and each file's module name among them, written again where an overlay gives names, module names or removes files, and otherwise the graph's with each file at its place.
//!
//! An entry is a name and a file that it gives, or a name alone for a
//! package with no file; the entries stand in the order of their names and
//! then of their files, as a freeze keeps them. The entries of a name whose
//! giving the overlay gives are those given; every other name keeps the
//! graph's, less those of files removed. Each file's module name gives
//! the file, and a name that gives a file gives no package with no file.

use std::collections::BTreeMap;

use super::assumed::{Gives, Overlay};
use super::error::OverlayError;
use super::files::Files;
use crate::name::{after_dots, first_part, parent};
use crate::snapshot::{NONE, Section, Sections, Writer, between, place};

/// The table of names of a graph overlaid.
pub(super) struct Names<'text> {
    /// The entries overlaid, each its name and the place among the files
    /// overlaid of the file that it gives, or the number that stands for
    /// none; none where the table is the graph's, with each file at its
    /// place.
    entries: Option<Vec<(&'text str, u32)>>,
    /// For each file overlaid, the place among the entries of its module
    /// name with it, or the number that stands for none.
    modules: Vec<u32>,
}

impl<'text> Names<'text> {
    /// Returns the table of names of the graph whose sections are
    /// `sections`, overlaid by `overlay`, whose files overlaid are `files`.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::Unparented`] for the first name of the table
    /// overlaid, in order, whose parent has no entry in it, and
    /// [`OverlayError::TooLarge`] where a file or an entry is more than a
    /// snapshot counts.
    pub(super) fn of(
        sections: &Sections<'text>,
        files: &Files<'_>,
        overlay: &'text Overlay,
    ) -> Result<Self, OverlayError> {
        let renaming = !overlay.names.is_empty() || !overlay.modules.is_empty();
        if !renaming && files.removed.is_empty() {
            return Ok(Self {
                entries: None,
                modules: Vec::new(),
            });
        }
        let names = sections.texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        let gives = sections.numbers(Section::ModuleFiles);
        let mut entries: Vec<(&str, u32)> = Vec::with_capacity(gives.len());
        for (at, file) in gives.iter().enumerate() {
            let name = names.text(at).ok_or(OverlayError::TooLarge)?;
            if overlay.names.contains_key(name) {
                continue;
            }
            match file.get() {
                NONE => entries.push((name, NONE)),
                file if !files.is_removed(file) => entries.push((name, files.place(file))),
                _ => {}
            }
        }
        for (name, given) in &overlay.names {
            match given {
                Gives::Files(paths) => {
                    for path in paths {
                        let file = files.find(sections, path).ok_or(OverlayError::TooLarge)?;
                        entries.push((name, file));
                    }
                }
                Gives::Package => entries.push((name, NONE)),
                Gives::Nothing => {}
            }
        }
        let own = Self::own(sections, files, overlay)?;
        for (file, name) in &own {
            entries.push((name, *file));
        }
        entries.sort_unstable();
        entries.dedup();
        // A name that gives a file gives no package with no file, which
        // stands after its files.
        entries.dedup_by(|later, earlier| later.0 == earlier.0 && later.1 == NONE);
        let held = |name: &str| {
            entries
                .binary_search_by(|(held, _)| (*held).cmp(name))
                .is_ok()
        };
        let orphan = entries
            .iter()
            .find(|(name, _)| parent(name).is_some_and(|parent| !held(parent)));
        if let Some((name, _)) = orphan {
            return Err(OverlayError::Unparented {
                name: (*name).to_owned(),
            });
        }
        let mut modules = vec![NONE; place(files.count())];
        for (file, name) in own {
            let entry = entries.binary_search(&(name, file)).ok();
            let entry = entry.and_then(|entry| u32::try_from(entry).ok());
            if let Some(slot) = modules.get_mut(place(file)) {
                *slot = entry.ok_or(OverlayError::TooLarge)?;
            }
        }
        Ok(Self {
            entries: Some(entries),
            modules,
        })
    }

    /// Returns the module name of each file overlaid that has one, by the
    /// file's place: the one that the overlay gives, or the graph's.
    fn own(
        sections: &Sections<'text>,
        files: &Files<'_>,
        overlay: &'text Overlay,
    ) -> Result<BTreeMap<u32, &'text str>, OverlayError> {
        let names = sections.texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        let held = sections.numbers(Section::FileModules);
        let mut own = BTreeMap::new();
        for (file, entry) in (0..files.held()).zip(held) {
            if entry.get() == NONE || files.is_removed(file) {
                continue;
            }
            let name = names
                .text(place(entry.get()))
                .ok_or(OverlayError::TooLarge)?;
            own.insert(files.place(file), name);
        }
        for (path, name) in &overlay.modules {
            let file = files.find(sections, path).ok_or(OverlayError::TooLarge)?;
            match name {
                Some(name) => own.insert(file, &**name),
                None => own.remove(&file),
            };
        }
        Ok(own)
    }

    /// Returns, as a freeze refuses it, the first missing import whose
    /// name is written from the top and whose first part has no entry in
    /// the table overlaid: of those that `overlay` gives, in the order of
    /// their files' paths and then of their names; and, where the table is
    /// written again, of those that each other file of the graph keeps, in
    /// the order of the files and then of the names.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::MissingName`] for that missing import.
    pub(super) fn judge_missing(
        &self,
        sections: &Sections<'_>,
        files: &Files<'_>,
        overlay: &Overlay,
    ) -> Result<(), OverlayError> {
        let modules = sections.texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        let gives = |name: &str| {
            self.holds(name)
                .unwrap_or_else(|| modules.find(name).is_some())
        };
        let rooted = |name: &str| after_dots(name).1 || gives(first_part(name));
        let unrooted = |path: &str, name: &str| OverlayError::MissingName {
            path: path.to_owned(),
            name: name.to_owned(),
        };
        for (path, missing) in &overlay.missing {
            if let Some((name, ..)) = missing.iter().find(|(name, ..)| !rooted(name)) {
                return Err(unrooted(path, name));
            }
        }
        if self.same() {
            return Ok(());
        }
        let offsets = sections.numbers(Section::MissingOffsets);
        let names = sections.texts(Section::MissingNameOffsets, Section::MissingNameText);
        let paths = sections.texts(Section::PathOffsets, Section::PathText);
        let given_whole = |file: u32| {
            let path = paths.text(place(file)).unwrap_or_default();
            overlay.missing.contains_key(path)
        };
        let kept = |file: &u32| !files.is_removed(*file) && !given_whole(*file);
        for file in (0..files.held()).filter(kept) {
            for at in between(offsets, place(file)).unwrap_or_default() {
                let name = names.text(at).unwrap_or_default();
                if !rooted(name) {
                    let path = paths.text(place(file)).unwrap_or_default();
                    return Err(unrooted(path, name));
                }
            }
        }
        Ok(())
    }

    /// Returns whether the table is the graph's, with each file at its
    /// place.
    pub(super) const fn same(&self) -> bool {
        self.entries.is_none()
    }

    /// Returns whether `name` has an entry in the table overlaid; none
    /// where the table is the graph's.
    pub(super) fn holds(&self, name: &str) -> Option<bool> {
        let entries = self.entries.as_ref()?;
        Some(
            entries
                .binary_search_by(|(held, _)| (*held).cmp(name))
                .is_ok(),
        )
    }

    /// Writes the section of the names' offsets.
    pub(super) fn offsets(&self, writer: &mut Writer, sections: &Sections<'_>) -> Option<()> {
        match &self.entries {
            None => writer.copied(sections.bytes(Section::ModuleNameOffsets)),
            Some(entries) => writer.offsets(entries.iter().map(|(name, _)| name.len()))?,
        }
        Some(())
    }

    /// Writes the section of the file that each entry gives, where the
    /// entries are written again; none where they are the graph's.
    pub(super) fn files(&self, writer: &mut Writer) -> Option<()> {
        let entries = self.entries.as_ref()?;
        writer.numbers(entries.iter().map(|(_, file)| *file));
        Some(())
    }

    /// Writes the section of each file's module name, where the entries
    /// are written again; none where they are the graph's.
    pub(super) fn modules(&self, writer: &mut Writer) -> Option<()> {
        self.entries.as_ref()?;
        writer.numbers(self.modules.iter().copied());
        Some(())
    }

    /// Writes the section of the names' text.
    pub(super) fn text(&self, writer: &mut Writer, sections: &Sections<'_>) {
        match &self.entries {
            None => writer.copied(sections.bytes(Section::ModuleNameText)),
            Some(entries) => {
                let names: Vec<&str> = entries.iter().map(|(name, _)| *name).collect();
                writer.texts(&names);
            }
        }
    }
}
