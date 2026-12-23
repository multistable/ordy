// SPDX-License-Identifier: MIT OR Apache-2.0
//! The basedirs that a file's statements are read through: the one that decides a name's first part, the file's own or else that of a conftest above it, as pytest's path holds them, the roots beside it, and each other basedir that holds the first part, or the file's own where it holds only a folder of that name; and what a statement gives through them (2.77 to 2.81 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::folders::Folders;
use crate::link::codebase::Codebase;
use crate::link::fold::Folded;
use crate::link::lookup::Lookup;

/// The mechanism of an edge that a statement gives through a basedir,
/// which pytest's path finds, and not Python's look-up on the roots alone
/// (2.7, 2.79).
pub const BASEDIR: &str = "basedir";

/// The basedirs of a codebase as its statements are read, each by its
/// folder's number, those that are roots left out (2.79): the one that
/// each file stands in, those of the conftests above it, and those that
/// hold something of each name.
pub(in crate::link) struct Basedirs<'given> {
    /// For each file, by its place in the codebase's list, the basedir
    /// that it stands in (2.78), by its number and its folder's path.
    own: Vec<Option<(u32, &'given str)>>,
    /// For each file that stands in a basedir, the basedirs of the
    /// conftests above it that are not its own, the nearest first, as
    /// pytest's path holds them after its own (2.79).
    above: Vec<Box<[u32]>>,
    /// For each name, the basedirs that hold something of it, in the
    /// order of their numbers, each with whether it holds a package or a
    /// module of it, and not only a folder with no `__init__.py`.
    holding: BTreeMap<&'given str, Vec<(u32, bool)>>,
}

/// The basedirs that one statement is read through (2.79, 2.80).
pub(in crate::link) struct Through {
    /// The basedir that decides the name's first part: the file's own
    /// where it holds a package or a module of it, and else the first of
    /// the basedirs of the conftests above the file that holds one; none
    /// for a first part of the standard library. Its edges are read with
    /// their own certainty, and the roots' beside them as possible (2.79).
    deciding: Option<u32>,
    /// The basedir that the file stands in, where it holds only a folder
    /// with no `__init__.py` of that first part: each edge read through
    /// it alone is possible (2.80).
    portion: Option<u32>,
    /// Each other basedir that holds that first part: each edge read
    /// through one alone is possible, where that reading names a file for
    /// the whole name (2.80).
    others: Vec<u32>,
}

impl Through {
    /// Returns the basedir that decides the name's first part (2.79).
    pub(in crate::link) const fn deciding(&self) -> Option<u32> {
        self.deciding
    }

    /// Returns what a statement gives through these basedirs, `reading`
    /// giving what it gives through one, and with none on the roots alone:
    /// through the basedir that decides, each edge by [`BASEDIR`] with its
    /// certainty, no external package, the roots' edges beside them as
    /// possible, and the missing import that the roots write only where no
    /// reading gives a file for the whole name (2.79); else on the roots
    /// alone; and each edge that a reading through the folder of the
    /// file's own or through another gives as possible, through another
    /// only where it names a file for the whole name, since Python's
    /// import fails there otherwise (2.80).
    pub(in crate::link) fn read(self, mut reading: impl FnMut(Option<u32>) -> Folded) -> Folded {
        let is_held = self.deciding.is_some() || self.portion.is_some() || !self.others.is_empty();
        let mut gives = reading(self.deciding);
        let mut others: Vec<Folded> = self
            .others
            .into_iter()
            .map(|other| reading(Some(other)))
            .collect();
        let mut whole = gives.is_whole() || others.iter().any(Folded::is_whole);
        others.retain(Folded::names_a_file);
        if self.deciding.is_some() {
            let roots = reading(None);
            whole |= roots.is_whole();
            gives.through_a_basedir(roots, &others);
        }
        if let Some(portion) = self.portion {
            let beside = reading(Some(portion));
            whole |= beside.is_whole();
            gives.possibly(beside);
        }
        gives.short = !whole && is_held;
        for also in others {
            gives.possibly(also);
        }
        gives
    }
}

impl<'given> Basedirs<'given> {
    /// Returns the basedirs of `codebase`, whose folders `lookup` holds.
    pub(in crate::link) fn of(codebase: &Codebase<'given>, lookup: &Lookup<'given>) -> Self {
        let paths: BTreeSet<&str> = codebase.files.iter().map(|file| file.path).collect();
        let folders = Folders::of(&paths);
        let basedirs = folders.basedirs(&paths);
        let number = |folder: &str| basedirs.contains(folder).then(|| lookup.basedir(folder));
        let mut own = Vec::with_capacity(codebase.files.len());
        let mut above = Vec::with_capacity(codebase.files.len());
        for file in &codebase.files {
            let folder = folders.basedir(file.path);
            let stands = number(folder).flatten();
            let mut theirs: Vec<u32> = Vec::new();
            for conftest in stands.map_or_else(Vec::new, |_| folders.conftests(file.path)) {
                let at = number(folders.basedir(conftest)).flatten();
                if let Some(at) = at.filter(|at| Some(*at) != stands && !theirs.contains(at)) {
                    theirs.push(at);
                }
            }
            own.push(stands.map(|number| (number, folder)));
            above.push(theirs.into_boxed_slice());
        }
        let mut holding: BTreeMap<&str, Vec<(u32, bool)>> = BTreeMap::new();
        for folder in basedirs.iter().filter_map(|folder| lookup.basedir(folder)) {
            for name in lookup.names_in(folder) {
                if let Some(held) = lookup.in_basedir(folder, name) {
                    let entry = (folder, held.file().is_some());
                    holding.entry(name).or_default().push(entry);
                }
            }
        }
        for held in holding.values_mut() {
            held.sort_unstable();
        }
        Self {
            own,
            above,
            holding,
        }
    }

    /// Returns the basedir that the file at `file` stands in (2.78), by
    /// its number and its folder's path, the top's being the empty path;
    /// none for a file that stands in no basedir.
    pub(in crate::link) fn stands_in(&self, file: usize) -> Option<(u32, &'given str)> {
        self.own.get(file).copied().flatten()
    }

    /// Returns whether a basedir holds something of `name` that a run may
    /// load for the file at `file`, which stands in no basedir and is read
    /// through none (section 5, item 26): a package or a module of its first
    /// part, or a folder of that part with no `__init__.py`, where the name
    /// goes on below it and its first part is no module of the standard
    /// library.
    pub(in crate::link) fn holds_unread(&self, file: usize, name: &str) -> bool {
        let first = name.split('.').next().unwrap_or(name);
        let of_a_folder = first != name && !crate::standard_library(first);
        let held = self.holding.get(first).map_or(&[][..], Vec::as_slice);
        self.stands_in(file).is_none() && held.iter().any(|(_, file)| *file || of_a_folder)
    }

    /// Returns the basedirs that a statement of the file at `file`, which
    /// asks the dotted `name`, is read through (2.79, 2.80): none for a
    /// file that stands in no basedir, and none for a name that no
    /// basedir holds. A basedir holds a package or a module of a first
    /// part of the standard library only as another does: Python has
    /// mostly loaded that module before pytest reads a test.
    pub(in crate::link) fn through(&self, file: usize, name: &str) -> Through {
        let Some((own, _)) = self.stands_in(file) else {
            return Through {
                deciding: None,
                portion: None,
                others: Vec::new(),
            };
        };
        let first = name.split('.').next().unwrap_or(name);
        let holding = self.holding.get(first).map_or(&[][..], Vec::as_slice);
        let holds = |folder: u32| {
            holding
                .iter()
                .find(|held| held.0 == folder)
                .map(|held| held.1)
        };
        let theirs = self.above.get(file).map_or(&[][..], |above| &above[..]);
        let library = crate::standard_library(first);
        let mut path = std::iter::once(own).chain(theirs.iter().copied());
        let deciding = path
            .find(|at| holds(*at) == Some(true))
            .filter(|_| !library);
        let portion = holds(own) == Some(false) && !library;
        let others = holding.iter().filter(|(at, file)| {
            let elsewhere = Some(*at) != deciding && (*at != own || library);
            elsewhere && (*file || !library)
        });
        Through {
            deciding,
            portion: portion.then_some(own),
            others: others.map(|held| held.0).collect(),
        }
    }
}
