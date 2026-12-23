// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a frozen graph keeps of the outside of its files: the external packages, the edges into them, the missing imports, the line that each edge and each missing import keeps, and how each missing import fails.

use std::num::NonZeroU32;

use facts::Raised;

use super::files::ids;
use super::view::Graph;
use crate::edge::{Certainty, Loads, Means, entry_byte, entry_of};
use crate::id::{ExternalId, FileId, Role};
use crate::line;
use crate::name::first_part;
use crate::snapshot::{Section, between, place};

/// An edge into an external package: the file `from` names the package, a
/// node that is no file, by an import statement, a declaration of loads or a
/// call that loads a module by its name. No edge leaves a package.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct External<R: Role> {
    /// The file that names the package.
    pub from: FileId<R>,
    /// The package.
    pub package: ExternalId<R>,
    /// The hop word of where the file names it.
    pub loads: Loads,
    /// What of the file names it.
    pub means: Means,
}

impl<R: Role> External<R> {
    /// Returns the edge from `from` into `package` whose hop word and means
    /// `byte` keeps; none where it keeps none.
    fn kept(from: FileId<R>, package: ExternalId<R>, byte: u8) -> Option<Self> {
        let (loads, means) = entry_of(byte)?;
        Some(Self {
            from,
            package,
            loads,
            means,
        })
    }

    /// Returns whether an import statement gives the edge, the one means
    /// that the compatible reading reads (2.76 of `docs/spec/graph.md`).
    #[must_use]
    pub fn is_by_a_statement(&self) -> bool {
        self.means == Means::Statement
    }
}

/// A missing import of a file: a statement that names something that
/// does not exist, kept by the name that was looked up, or by the name as
/// written where none was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Missing<'bytes, R: Role> {
    /// The file whose statement writes it.
    pub from: FileId<R>,
    /// The name, as it was given.
    pub name: &'bytes str,
    /// The hop word of where the statement stands.
    pub loads: Loads,
}

/// A missing import by its place among the graph's: what a hop into a
/// missing name shows, kept as an edge is, with no text of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MissingAt<R: Role> {
    /// The file whose statements write it.
    pub from: FileId<R>,
    /// The hop word of where they stand.
    pub loads: Loads,
    /// How sure it is that the name is missing: possible where the file of
    /// its missing part would stand at a path that the repository's own
    /// ignore rules ignore (2.68 of `docs/spec/graph.md`), and certain
    /// otherwise.
    pub certainty: Certainty,
    /// Its place among the graph's missing imports.
    place: usize,
}

/// What the tree declares a missing import's missing part (2.90 of
/// `docs/spec/graph.md`): nothing, or an extension module, a module that a
/// build compiles, which is no file with the ending `.py`, where a stub, or
/// a Cython source or a template of one, stands where the part's file
/// would stand. In the order of what declares it more surely.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Declared {
    /// Nothing that stands where the part's file would stand declares it.
    #[default]
    Nothing,
    /// A stub alone: an extension module, or a module whose source a
    /// change took away and left its stub ([`StubsLeft`](super::StubsLeft)).
    Stub,
    /// A Cython source or a template of one, with a stub or without.
    Cython,
}

impl Declared {
    /// Whether the tree declares the part a module, which the build makes,
    /// so that an import of it writes no missing name (1.16 of
    /// `docs/spec/selector.md`).
    #[must_use]
    pub const fn is_a_module(self) -> bool {
        match self {
            Self::Nothing => false,
            Self::Stub | Self::Cython => true,
        }
    }
}

/// How a missing import fails (2.60 to 2.62, 2.68 and 2.90 of
/// `docs/spec/graph.md`): whether it is caught, the class that it raises,
/// whether code may make it, a module that binds `__path__` or a file on
/// its way that installs names, whether the tree declares it an extension
/// module, and how sure it is that it fails, possible where a build may
/// write its file, at a path that the repository's own ignore rules
/// ignore.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fails {
    /// Whether every statement of its file that writes it at its hop word
    /// stands in a `try` clause whose statement catches the class that its
    /// failure raises, with no body of a function or a method between the
    /// two.
    pub caught: bool,
    /// Whether some order that counts looks its missing part up in a
    /// module, which is no package: a name that code may put in
    /// `sys.modules` while it runs.
    pub in_a_module: bool,
    /// The class that its failure raises: a plain `ImportError` where some
    /// statement that writes it raises one on some order.
    pub raised: Raised,
    /// Whether a file that Python loads on the way to its missing part, on
    /// some order that counts, reaches at import a file that installs
    /// names (2.62): code that may make the module while it loads.
    pub installed: bool,
    /// What the tree declares its missing part, on some order that counts
    /// (2.90).
    pub declared: Declared,
    /// How sure it is that it fails: possible where the file of its
    /// missing part would stand at a path that the repository's own ignore
    /// rules ignore, on some order that counts (2.68), a file that a build
    /// may write and no history holds; certain otherwise.
    pub certainty: Certainty,
}

impl Default for Fails {
    /// Returns how a missing import fails that is not caught, is looked up
    /// in no module, raises `ModuleNotFoundError`, has no file on its way
    /// that installs names, is declared no extension module, and surely
    /// fails.
    fn default() -> Self {
        Self {
            caught: false,
            in_a_module: false,
            raised: Raised::default(),
            installed: false,
            declared: Declared::Nothing,
            certainty: Certainty::Certain,
        }
    }
}

impl Fails {
    /// Returns the byte that a snapshot keeps it as: 1 where it is not
    /// caught, plus 2 where it is looked up in a module, plus 4 where its
    /// failure raises a plain `ImportError`, plus 8 where a file on its way
    /// reaches one that installs names, plus 16 where it is possible, its
    /// file at an ignored path, plus 32 where the tree declares it an
    /// extension module and 64 more where a Cython source does. Two
    /// givings of one missing import are kept as the two bytes joined by
    /// `|`: caught where both are, possible where either is, declared as the
    /// surer of the two, and each of the others where either is.
    #[must_use]
    pub const fn byte(self) -> u8 {
        let plain = matches!(self.raised, Raised::ImportError);
        (!self.caught as u8)
            | ((self.in_a_module as u8) << 1)
            | ((plain as u8) << 2)
            | ((self.installed as u8) << 3)
            | ((matches!(self.certainty, Certainty::Possible) as u8) << 4)
            | match self.declared {
                Declared::Nothing => 0,
                Declared::Stub => 0b0010_0000,
                Declared::Cython => 0b0110_0000,
            }
    }

    /// Returns what `byte` keeps, where it is one that [`Fails::byte`]
    /// gives.
    #[must_use]
    pub const fn of(byte: u8) -> Option<Self> {
        let declared = match byte & 0b0110_0000 {
            0 => Declared::Nothing,
            0b0010_0000 => Declared::Stub,
            0b0110_0000 => Declared::Cython,
            _ => return None,
        };
        if byte > 127 {
            return None;
        }
        Some(Self {
            caught: byte & 1 == 0,
            in_a_module: byte & 2 != 0,
            raised: if byte & 4 == 0 {
                Raised::ModuleNotFoundError
            } else {
                Raised::ImportError
            },
            installed: byte & 8 != 0,
            declared,
            certainty: if byte & 16 == 0 {
                Certainty::Certain
            } else {
                Certainty::Possible
            },
        })
    }
}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the graph's external packages, in the order of their
    /// names.
    pub fn externals(&self) -> impl ExactSizeIterator<Item = ExternalId<R>> + use<R> {
        let roots = self
            .sections
            .texts(Section::ExternalNameOffsets, Section::ExternalNameText);
        ids(roots.len(), ExternalId::new)
    }

    /// Returns the external package named `root`, one part, its import
    /// root, or the dotted name down to the part that a namespace
    /// package lacks; none where no edge of the graph goes into such a
    /// package.
    #[must_use]
    pub fn external(&self, root: &str) -> Option<ExternalId<R>> {
        let roots = self
            .sections
            .texts(Section::ExternalNameOffsets, Section::ExternalNameText);
        Some(ExternalId::new(u32::try_from(roots.find(root)?).ok()?))
    }

    /// Returns the name of `package`: one part, or the dotted name down
    /// to the part that a namespace package lacks (2.26 of
    /// `docs/spec/graph.md`); none where the graph holds no such package.
    #[must_use]
    pub fn external_name(&self, package: ExternalId<R>) -> Option<&'bytes str> {
        self.sections
            .texts(Section::ExternalNameOffsets, Section::ExternalNameText)
            .text(place(package.index()))
    }

    /// Returns the import root of `package`, the first part of its name;
    /// none where the graph holds no such package.
    #[must_use]
    pub fn import_root(&self, package: ExternalId<R>) -> Option<&'bytes str> {
        self.external_name(package).map(first_part)
    }

    /// Returns the edges that go from `file` into external packages, by
    /// their package, then their hop word and then their means; none for a
    /// file that the graph does not hold.
    pub fn externals_from(
        &self,
        file: FileId<R>,
    ) -> impl Iterator<Item = External<R>> + use<'bytes, R> {
        let offsets = self.sections.numbers(Section::ExternalOffsets);
        let range = between(offsets, place(file.index())).unwrap_or_default();
        let packages = self.sections.numbers(Section::ExternalTargets);
        let loads = self.sections.bytes(Section::ExternalLoads);
        let packages = packages.get(range.clone()).unwrap_or_default();
        let loads = loads.get(range).unwrap_or_default();
        packages
            .iter()
            .zip(loads)
            .filter_map(move |(package, byte)| {
                External::kept(file, ExternalId::new(package.get()), *byte)
            })
    }

    /// Returns the edges from `file` into `package`, by their hop word and
    /// then their means, found by binary search among the file's edges into
    /// packages, which stand by their package.
    pub(crate) fn externals_between(
        &self,
        file: FileId<R>,
        package: ExternalId<R>,
    ) -> impl Iterator<Item = External<R>> + use<'bytes, R> {
        let offsets = self.sections.numbers(Section::ExternalOffsets);
        let range = between(offsets, place(file.index())).unwrap_or_default();
        let packages = self.sections.numbers(Section::ExternalTargets);
        let loads = self.sections.bytes(Section::ExternalLoads);
        let packages = packages.get(range.clone()).unwrap_or_default();
        let loads = loads.get(range).unwrap_or_default();
        let first = packages.partition_point(|held| held.get() < package.index());
        let after = packages.partition_point(|held| held.get() <= package.index());
        loads
            .get(first..after.max(first))
            .unwrap_or_default()
            .iter()
            .filter_map(move |byte| External::kept(file, package, *byte))
    }

    /// Returns the edges into `package`, by their file, then their hop word
    /// and then their means; none for a package that the graph does not
    /// hold. The first ask of a graph's snapshot derives the edges into
    /// every package, once.
    pub fn externals_to(
        &self,
        package: ExternalId<R>,
    ) -> impl Iterator<Item = External<R>> + use<'bytes, R> {
        let offsets = self.sections.numbers(Section::ExternalOffsets);
        let loads = self.sections.bytes(Section::ExternalLoads);
        let edges = self.entering().edges_into(place(package.index()));
        edges.iter().filter_map(move |edge| {
            let after = offsets.partition_point(|start| start.get() <= *edge);
            let from = FileId::new(u32::try_from(after.checked_sub(1)?).ok()?);
            External::kept(from, package, *loads.get(place(*edge))?)
        })
    }

    /// Returns the missing imports of `file`, by their name and then their
    /// hop word; none for a file that the graph does not hold.
    pub fn missing_from(
        &self,
        file: FileId<R>,
    ) -> impl Iterator<Item = Missing<'bytes, R>> + use<'bytes, R> {
        let offsets = self.sections.numbers(Section::MissingOffsets);
        let range = between(offsets, place(file.index())).unwrap_or_default();
        let names = self
            .sections
            .texts(Section::MissingNameOffsets, Section::MissingNameText);
        let loads = self.sections.bytes(Section::MissingLoads);
        range.filter_map(move |at| {
            Some(Missing {
                from: file,
                name: names.text(at)?,
                loads: Loads::of(*loads.get(at)?)?,
            })
        })
    }

    /// Returns the missing imports by which `file` writes a missing name
    /// (1.16 of `docs/spec/selector.md`), by their name and then their hop
    /// word: those not caught, whose missing part is looked up in no module,
    /// on whose way no file reaches one that installs names (2.60 to 2.62
    /// of `docs/spec/graph.md`) and that the tree does not declare an
    /// extension module (2.90), and none where the file has no module name
    /// (1.10); each possible where its file would stand at an ignored path
    /// (2.68), or where its stub is left ([`Graph::with_left`]), and
    /// certain otherwise.
    pub fn writing_from(
        &self,
        file: FileId<R>,
    ) -> impl Iterator<Item = MissingAt<R>> + use<'bytes, R> {
        let offsets = self.sections.numbers(Section::MissingOffsets);
        let named = self.module(file).is_some();
        let range = between(offsets, place(file.index()))
            .filter(|_| named)
            .unwrap_or_default();
        let loads = self.sections.bytes(Section::MissingLoads);
        let graph = *self;
        range.filter_map(move |at| {
            let fails = graph.fails_at(at)?;
            let writes = !fails.caught && !fails.in_a_module && !fails.installed;
            (writes && !fails.declared.is_a_module()).then_some(())?;
            Some(MissingAt {
                from: file,
                loads: Loads::of(*loads.get(at)?)?,
                certainty: fails.certainty,
                place: at,
            })
        })
    }

    /// Returns the name that `missing` writes, as the graph keeps it.
    #[must_use]
    pub fn written(&self, missing: MissingAt<R>) -> Option<&'bytes str> {
        self.sections
            .texts(Section::MissingNameOffsets, Section::MissingNameText)
            .text(missing.place)
    }

    /// Returns the line that `missing` keeps, as [`Graph::missing_line`]
    /// gives it.
    #[must_use]
    pub fn written_line(&self, missing: MissingAt<R>) -> Option<NonZeroU32> {
        let lines = self.sections.numbers(Section::MissingLines);
        line::of(lines.get(missing.place)?.get())
    }

    /// Returns the line that `edge`, an edge into an external package,
    /// keeps: the least line of what of its file gives it (2.32 of
    /// `docs/spec/graph.md`); none where nothing with a line does, and for
    /// an edge that the graph does not hold.
    #[must_use]
    pub fn external_line(&self, edge: External<R>) -> Option<NonZeroU32> {
        let offsets = self.sections.numbers(Section::ExternalOffsets);
        let range = between(offsets, place(edge.from.index()))?;
        let packages = self.sections.numbers(Section::ExternalTargets);
        let loads = self.sections.bytes(Section::ExternalLoads);
        let lines = self.sections.numbers(Section::ExternalLines);
        let asked = (edge.package.index(), entry_byte((edge.loads, edge.means)));
        let at = range.into_iter().find(|at| {
            let held = packages.get(*at).zip(loads.get(*at));
            held.is_some_and(|(package, byte)| (package.get(), *byte) == asked)
        })?;
        line::of(lines.get(at)?.get())
    }

    /// Returns the line that `missing`, a missing import, keeps: the least
    /// line of the statements of its file that write it at its hop word
    /// (2.35 of `docs/spec/graph.md`); none where no statement writes it,
    /// and for a missing import that the graph does not hold.
    #[must_use]
    pub fn missing_line(&self, missing: Missing<'_, R>) -> Option<NonZeroU32> {
        let offsets = self.sections.numbers(Section::MissingOffsets);
        let range = between(offsets, place(missing.from.index()))?;
        let names = self
            .sections
            .texts(Section::MissingNameOffsets, Section::MissingNameText);
        let loads = self.sections.bytes(Section::MissingLoads);
        let lines = self.sections.numbers(Section::MissingLines);
        let at = range.into_iter().find(|at| {
            names.text(*at) == Some(missing.name) && loads.get(*at) == Some(&missing.loads.byte())
        })?;
        line::of(lines.get(at)?.get())
    }

    /// Returns how `missing`, a missing import, fails (2.60 to 2.62, 2.68
    /// and 2.90 of `docs/spec/graph.md`), as one whose stub is left fails
    /// where it is ([`Graph::with_left`]); none for a missing import that
    /// the graph does not hold.
    #[must_use]
    pub fn missing_fails(&self, missing: Missing<'_, R>) -> Option<Fails> {
        self.fails_at(self.place_of(missing)?)
    }

    /// Returns whether `missing` is a missing import whose stub is left
    /// ([`Graph::with_left`]).
    #[must_use]
    pub fn stub_left(&self, missing: Missing<'_, R>) -> bool {
        let left = self.place_of(missing).zip(self.left);
        left.is_some_and(|(at, left)| left.holds(at))
    }

    /// Returns where `missing` stands among the graph's missing imports.
    fn place_of(&self, missing: Missing<'_, R>) -> Option<usize> {
        let offsets = self.sections.numbers(Section::MissingOffsets);
        let range = between(offsets, place(missing.from.index()))?;
        let names = self
            .sections
            .texts(Section::MissingNameOffsets, Section::MissingNameText);
        let loads = self.sections.bytes(Section::MissingLoads);
        range.into_iter().find(|at| {
            names.text(*at) == Some(missing.name) && loads.get(*at) == Some(&missing.loads.byte())
        })
    }

    /// Returns how the missing import at `at` fails, as its byte keeps it;
    /// where its stub is left, as one that the tree declares nothing of and
    /// that fails possibly.
    fn fails_at(&self, at: usize) -> Option<Fails> {
        let fails = Fails::of(*self.sections.bytes(Section::MissingFails).get(at)?)?;
        let left = self.left.is_some_and(|left| left.holds(at));
        Some(if left {
            Fails {
                declared: Declared::Nothing,
                certainty: Certainty::Possible,
                ..fails
            }
        } else {
            fails
        })
    }

    /// Returns how many missing imports the graph keeps.
    #[must_use]
    pub fn missing_count(&self) -> usize {
        self.sections.bytes(Section::MissingLoads).len()
    }
}
