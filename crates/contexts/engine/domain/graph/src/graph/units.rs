// SPDX-License-Identifier: MIT OR Apache-2.0
//! The units of a frozen graph: each by its id, its name and its files, the unit that holds it, and the smallest unit of a file; those of the snapshot, or those given after the freeze (4.2 of `docs/spec/graph.md`).

use super::files::ids;
use super::forest::Forest;
use super::view::Graph;
use crate::id::{FileId, Role, UnitId};
use crate::snapshot::{NONE, Section, between, place};

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the graph's units, in the order of their names.
    pub fn units(&self) -> impl ExactSizeIterator<Item = UnitId<R>> + use<R> {
        let count = self.forest.map_or_else(
            || {
                self.sections
                    .texts(Section::UnitNameOffsets, Section::UnitNameText)
                    .len()
            },
            Forest::len,
        );
        ids(count, UnitId::new)
    }

    /// Returns the unit named `name`; none where the graph has none of
    /// that name.
    #[must_use]
    pub fn unit(&self, name: &str) -> Option<UnitId<R>> {
        if let Some(forest) = self.forest {
            return forest.unit(name);
        }
        let names = self
            .sections
            .texts(Section::UnitNameOffsets, Section::UnitNameText);
        Some(UnitId::new(u32::try_from(names.find(name)?).ok()?))
    }

    /// Returns the name of `unit`; none where the graph holds no such unit.
    #[must_use]
    pub fn unit_name(&self, unit: UnitId<R>) -> Option<&'bytes str> {
        if let Some(forest) = self.forest {
            return forest.name(unit);
        }
        self.sections
            .texts(Section::UnitNameOffsets, Section::UnitNameText)
            .text(place(unit.index()))
    }

    /// Returns the files of `unit`, every file that it holds, those of the
    /// units inside it among them, in the order of their paths; none for a
    /// unit that the graph does not hold.
    pub fn unit_files(
        &self,
        unit: UnitId<R>,
    ) -> impl ExactSizeIterator<Item = FileId<R>> + use<'bytes, R> {
        if let Some(forest) = self.forest {
            return forest.files(unit).to_vec().into_iter();
        }
        let offsets = self.sections.numbers(Section::UnitFileOffsets);
        let range = between(offsets, place(unit.index())).unwrap_or_default();
        let files = self.sections.numbers(Section::UnitFiles).get(range);
        files
            .unwrap_or_default()
            .iter()
            .map(|file| FileId::new(file.get()))
            .collect::<Vec<_>>()
            .into_iter()
    }

    /// Returns the smallest unit that holds `file`; none where the file is
    /// in no unit, or the graph holds no such file. Every other unit that
    /// holds the file holds this one (4.2 of `docs/spec/graph.md`).
    #[must_use]
    pub fn unit_of(&self, file: FileId<R>) -> Option<UnitId<R>> {
        if let Some(forest) = self.forest {
            return forest.smallest(file);
        }
        let units = self.sections.numbers(Section::FileUnits);
        let unit = units.get(place(file.index()))?.get();
        (unit != NONE).then_some(UnitId::new(unit))
    }

    /// Returns the smallest other unit that holds every file of `unit`;
    /// none where no other does, as of every unit of a snapshot, whose units
    /// do not nest.
    #[must_use]
    pub fn unit_parent(&self, unit: UnitId<R>) -> Option<UnitId<R>> {
        self.forest.and_then(|forest| forest.parent(unit))
    }

    /// Returns each unit that holds `file`: its smallest, then each that
    /// holds that one, outward.
    pub fn units_of(
        &self,
        file: FileId<R>,
    ) -> impl Iterator<Item = UnitId<R>> + use<'_, 'bytes, R> {
        std::iter::successors(self.unit_of(file), |unit| self.unit_parent(*unit))
    }
}
