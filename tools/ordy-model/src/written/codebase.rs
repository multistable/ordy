// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written: its files, what is found of its roots, and each file's imports as their statements write them, each with the line on which its statement starts (1.7, 1.16, 2.18 and 2.30 of `docs/spec/graph.md`).

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use crate::graph::{File, Loads};

use super::roots::Found;

/// The root that is the codebase's top: every file stands under it.
pub const TOP: &str = ".";

/// A codebase as written: what the edges of its graph are read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Codebase {
    /// The files, each by its path from the top, in the order given.
    pub files: Vec<File>,
    /// What is found of its roots: those given, in the order given, or
    /// each project with how it is rooted (1.16, 1.17). The codebase's
    /// roots in their order are [`Codebase::roots`], and each file's search
    /// order is read from it (2.36).
    pub found: Found,
    /// Each import, with the file whose statement writes it, in the order
    /// given.
    pub imports: Vec<(File, Import)>,
    /// Each name that a file binds at its top level by a definition or by
    /// an assignment, with the file, and none bound in the body of an
    /// `if TYPE_CHECKING:`. A function `__getattr__` there is the name
    /// `__getattr__` (2.24). A name that an import binds is given with
    /// the import, as [`Import::binds`], since whether that import names
    /// the module of the name is asked on each order; a name given here
    /// is bound on every order.
    pub binds: Vec<Bound>,
    /// The files that install names at load: whose text writes, anywhere
    /// in it, to `sys.modules`, `sys.meta_path` or `sys.path_hooks`
    /// (2.62).
    pub installs: Vec<File>,
}

/// One name that a file binds at its top level by a definition or by an
/// assignment.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bound {
    /// The file that binds the name.
    pub file: File,
    /// The name, as written.
    pub name: String,
    /// The line of the file on which the name is written, counted from 1,
    /// as [`Import::line`] counts: a statement `from a.b import c` of the
    /// file finds the name bound where this line is above the line on
    /// which the statement starts, or is that line (2.24).
    pub line: NonZeroU32,
}

impl Bound {
    /// Returns the name `name` as `file` binds it on the line `line`.
    #[must_use]
    pub fn on_line(file: &str, name: &str, line: NonZeroU32) -> Self {
        Self {
            file: file.to_owned(),
            name: name.to_owned(),
            line,
        }
    }
}

impl Codebase {
    /// Returns whether `file` binds the name `name` at its top level by a
    /// definition or by an assignment, on any line.
    #[must_use]
    pub fn binds(&self, file: &str, name: &str) -> bool {
        let named = |binding: &Bound| binding.file == file && binding.name == name;
        self.binds.iter().any(named)
    }

    /// Returns the files that reach at import a file that installs names,
    /// those of [`Codebase::installs`] among them (2.62): each file from
    /// which an edge of `at_import`, each a file and the file that it loads
    /// at import, leads to one of them, and so on back.
    pub(super) fn tainted(&self, at_import: &[(&File, &File)]) -> BTreeSet<File> {
        let mut tainted: BTreeSet<File> = self.installs.iter().cloned().collect();
        loop {
            let reached: Vec<File> = at_import
                .iter()
                .filter(|(from, to)| tainted.contains(*to) && !tainted.contains(*from))
                .map(|(from, _)| (*from).clone())
                .collect();
            if reached.is_empty() {
                return tainted;
            }
            tainted.extend(reached);
        }
    }
}

/// One import: one name that an import statement imports, as written, with
/// the hop word of where its statement stands (2.6, 2.18). A statement that
/// imports several names is one import for each.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Import {
    /// What the import names.
    pub imported: Imported,
    /// The hop word that the order of 2.6 reads where its statement stands.
    pub loads: Loads,
    /// Which statement of its file writes it, by a number that the caller
    /// gives each statement of the file, as where it stands does, the
    /// imports of one statement sharing it (2.18); none where the caller
    /// numbers no statement, and the import is then a statement of its
    /// own.
    pub statement: Option<NonZeroU32>,
    /// The line of its file on which its statement starts, counted from 1,
    /// the imports of one statement sharing it wherever each name is
    /// written (2.30). Every import has one, as every statement of a file
    /// has.
    pub line: NonZeroU32,
    /// The name that the import binds at the top level of its file, where
    /// its statement stands where it binds one and not in the body of an
    /// `if TYPE_CHECKING:`: the name after `as`, else the first part of
    /// `import a.b`, else the name that a `from` statement imports; none
    /// for a star, and none where the caller gives none (2.24).
    pub binds: Option<String>,
    /// Which failures the `try` clauses that its statement stands in
    /// catch, with no body of a function or of a method between (2.60);
    /// none where the caller says nothing.
    pub caught: Caught,
}

/// Which of an import's failures the `try` clauses around its statement
/// catch (2.60).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Caught {
    /// None.
    #[default]
    Nothing,
    /// Those that raise `ModuleNotFoundError`: a handler of it alone.
    ModuleNotFoundError,
    /// Every one: a handler of `ImportError` or wider, or with no type.
    ImportError,
}

/// The class that Python raises for an import's failure (2.60).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Raised {
    /// `ModuleNotFoundError`: a module that the statement asks for is
    /// found nowhere.
    #[default]
    ModuleNotFoundError,
    /// A plain `ImportError`: a module is found and lacks the name imported
    /// from it, or a relative name goes beyond the top of its package.
    ImportError,
}

impl Caught {
    /// Returns whether clauses that catch so catch a failure that raises
    /// `raised`.
    #[must_use]
    pub const fn covers(self, raised: Raised) -> bool {
        match (self, raised) {
            (Self::ImportError, _) | (Self::ModuleNotFoundError, Raised::ModuleNotFoundError) => {
                true
            }
            (Self::Nothing, _) | (Self::ModuleNotFoundError, Raised::ImportError) => false,
        }
    }
}

/// What an import names, in its statement's form (2.18).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Imported {
    /// `import a.b.c`: a module, named from the top.
    Module {
        /// The module's dotted name as written, `a.b.c`.
        module: String,
    },
    /// `from a import b`, or `from .a import b`: one name of a module.
    Name {
        /// The module that `from` names.
        origin: Origin,
        /// The name imported from it, `b`.
        name: String,
    },
    /// `from a import *`: every public name of a module.
    Star {
        /// The module that `from` names.
        origin: Origin,
    },
}

/// The module that a `from` statement imports from, as written (2.18).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    /// `from a.b import …`: a module named from the top.
    Absolute {
        /// The module's dotted name as written, `a.b`.
        module: String,
    },
    /// `from .a import …` or `from .. import …`: a module named from the
    /// package of the file, by its dots.
    Relative {
        /// How many dots stand before the module: 1 for `.`, 2 for `..`.
        level: NonZeroU32,
        /// The dotted name written after the dots, if any: `a` for `.a`.
        module: Option<String>,
    },
}

impl Codebase {
    /// Returns the codebase's roots, in their order, each the path of a
    /// folder from the top, or [`TOP`] for the top itself (1.7): a folder
    /// that is found twice is one root, at its first place (1.20).
    #[must_use]
    pub fn roots(&self) -> Vec<String> {
        self.found
            .roots()
            .into_iter()
            .map(|root| root.folder)
            .collect()
    }
}

impl Import {
    /// Returns the import of the module `module`, `import a.b.c`, whose
    /// statement stands where `loads` says, on the first line of its file;
    /// [`Import::on_line`] puts it on another.
    #[must_use]
    pub fn module(module: &str, loads: Loads) -> Self {
        Self {
            imported: Imported::Module {
                module: module.to_owned(),
            },
            loads,
            statement: None,
            line: NonZeroU32::MIN,
            binds: None,
            caught: Caught::Nothing,
        }
    }

    /// Returns the import of `name` from the module `module`, named from
    /// the top: `from a.b import c`, on the first line of its file.
    #[must_use]
    pub fn name(module: &str, name: &str, loads: Loads) -> Self {
        Self {
            imported: Imported::Name {
                origin: Origin::Absolute {
                    module: module.to_owned(),
                },
                name: name.to_owned(),
            },
            loads,
            statement: None,
            line: NonZeroU32::MIN,
            binds: None,
            caught: Caught::Nothing,
        }
    }

    /// Returns the import of `name` from the module that `level` dots and
    /// then `module` name, where it is not empty: `from ..a import b`, on
    /// the first line of its file.
    #[must_use]
    pub fn relative(level: NonZeroU32, module: &str, name: &str, loads: Loads) -> Self {
        Self {
            imported: Imported::Name {
                origin: Origin::Relative {
                    level,
                    module: (!module.is_empty()).then(|| module.to_owned()),
                },
                name: name.to_owned(),
            },
            loads,
            statement: None,
            line: NonZeroU32::MIN,
            binds: None,
            caught: Caught::Nothing,
        }
    }

    /// Returns this import as one that the statement numbered `statement`
    /// of its file writes (2.18).
    #[must_use]
    pub fn in_statement(self, statement: NonZeroU32) -> Self {
        Self {
            statement: Some(statement),
            ..self
        }
    }

    /// Returns this import as one that binds `name` at the top level of
    /// its file (2.24).
    #[must_use]
    pub fn binding(self, name: &str) -> Self {
        Self {
            binds: Some(name.to_owned()),
            ..self
        }
    }

    /// Returns this import as one whose statement stands in a `try`
    /// clause that catches every failure of an import (2.60).
    #[must_use]
    pub fn caught(self) -> Self {
        self.caught_as(Caught::ImportError)
    }

    /// Returns this import as one whose statement stands in `try` clauses
    /// that catch as `caught` says (2.60).
    #[must_use]
    pub fn caught_as(self, caught: Caught) -> Self {
        Self { caught, ..self }
    }

    /// Returns this import as one whose statement starts on the line
    /// `line` of its file (2.30).
    #[must_use]
    pub fn on_line(self, line: NonZeroU32) -> Self {
        Self { line, ..self }
    }
}
