// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads an import statement: one import for each name that it imports, in
//! the form of its statement.

use std::num::NonZeroU32;

use facts::{Import, ImportText, Imported, Origin, Place};
use ruff_python_ast::{Alias, Stmt, StmtImport, StmtImportFrom};

use super::spelled::Spelled;
use super::statements::Walk;

/// What a `from` statement writes for every name of its module.
const STAR: &str = "*";

/// The module that pytest's `fixture` is imported from, and its name there.
const PYTEST: &str = "pytest";
/// See `PYTEST`.
pub(super) const FIXTURE: &str = "fixture";

/// What the imports of one statement share.
#[derive(Clone, Copy)]
struct Written {
    /// Where the statement starts.
    place: Place,
    /// Whether the statement is written with `lazy`.
    lazy: bool,
}

impl<'a> Walk<'a> {
    /// Reads `import a.b as c, d`: a module for each name.
    pub(super) fn import(&mut self, import: &'a StmtImport) {
        let written = Written {
            place: self.lines.place(import.range.start().to_usize()),
            lazy: import.is_lazy,
        };
        for alias in &import.names {
            let module = alias.name.id.as_str();
            if module.is_empty() {
                continue;
            }
            let imported = Imported::Module {
                module: module.to_owned(),
                alias: given(alias),
            };
            let text = ImportText::Module {
                module,
                alias: written_as(alias),
            };
            let binds = text.binds();
            self.imported(imported, binds, written, alias);
            // The import binds its name before it can give a spelling.
            if let Some(name) = binds
                && Spelled::binds_module(text)
            {
                self.spelled.module(name);
            }
        }
    }

    /// Reads `from a import b as c, d` and `from . import *`: a name of
    /// the origin for each name, or its star. A statement that writes no
    /// origin, which the grammar refuses, gives no import.
    pub(super) fn import_from(&mut self, import: &'a StmtImportFrom) {
        let written = Written {
            place: self.lines.place(import.range.start().to_usize()),
            lazy: import.is_lazy,
        };
        let module = import
            .module
            .as_ref()
            .map(|module| module.id.to_string())
            .filter(|module| !module.is_empty());
        let origin = match (NonZeroU32::new(import.level), module) {
            (Some(level), module) => Origin::Relative { level, module },
            (None, Some(module)) => Origin::Absolute { module },
            (None, None) => return,
        };
        for alias in &import.names {
            let name = alias.name.id.as_str();
            if name.is_empty() {
                continue;
            }
            let origin = origin.clone();
            if name == STAR {
                self.imported(Imported::Star { origin }, None, written, alias);
                continue;
            }
            let binds = ImportText::Name {
                name,
                alias: written_as(alias),
            }
            .binds();
            let gives = alias.asname.is_none()
                && matches!(&origin, Origin::Absolute { module } if Spelled::gives(module, name));
            let imported = Imported::Name {
                origin,
                name: name.to_owned(),
                alias: given(alias),
            };
            self.imported(imported, binds, written, alias);
            // The import binds its name before it can give a spelling.
            if gives {
                self.spelled.named();
            }
        }
    }

    /// Keeps one import of the statement `written`, with what the statement
    /// stands in. Where the statement runs while the module loads, the name
    /// that it binds waits for its first use; in a loop, a use that the
    /// loop's body already wrote is that use, since the loop runs it again.
    /// A name of a name list that the import binds is a change of that list
    /// that the text does not spell, and a spelling of `TYPE_CHECKING` that
    /// it binds otherwise ends. Where the name of the import, `alias`,
    /// starts is kept beside it, for the folded strings that it anchors.
    fn imported(
        &mut self,
        imported: Imported,
        binds: Option<&'a str>,
        written: Written,
        alias: &Alias,
    ) {
        let mut used = None;
        if let Some(name) = binds {
            self.rebinds(name);
            if self.idle == 0 {
                used = self.early.get(name).copied().filter(|_| self.loops > 0);
                if used.is_none() {
                    let at = self.found.imports.len();
                    self.waiting.entry(name).or_default().push(at);
                }
            }
        }
        let within = self.stands();
        self.aliases.push(alias.range.start().to_u32());
        self.found.imports.push(Import {
            imported,
            place: written.place,
            within,
            lazy: written.lazy,
            used_while_loading: used,
        });
    }
}

/// Returns the name that `as` gives `alias`, if its statement writes one.
pub(crate) fn written_as(alias: &Alias) -> Option<&str> {
    alias.asname.as_ref().map(|name| name.id.as_str())
}

/// Returns the name that `as` gives `alias`, if its statement writes one,
/// owned.
fn given(alias: &Alias) -> Option<String> {
    written_as(alias).map(str::to_owned)
}

/// The names that the imports of a module bind, at any depth, each as
/// `ImportText::binds` states the name that an import binds; those of them
/// that a `from pytest import fixture` binds, under its alias or not; and
/// those that an `import` binds to `typing` or `typing_extensions`, as
/// `spelled.rs` says. Each list is sorted, once each, so that a name is
/// looked up among the few that a file binds by halving; each name is the
/// text's own, so that reading them allocates nothing but the lists.
#[derive(Default)]
pub(super) struct BoundNames<'a> {
    /// Every name that an import binds.
    pub(super) names: Vec<&'a str>,
    /// The names that bind pytest's `fixture`.
    pub(super) fixtures: Vec<&'a str>,
    /// The names that bind one of the modules that give `TYPE_CHECKING`.
    pub(super) modules: Vec<&'a str>,
}

impl<'a> BoundNames<'a> {
    /// Adds the names that `import`, an `import` statement, binds, and
    /// those of them that bind one of the modules that give
    /// `TYPE_CHECKING`.
    fn import(&mut self, import: &'a StmtImport) {
        for alias in &import.names {
            let text = ImportText::Module {
                module: alias.name.id.as_str(),
                alias: written_as(alias),
            };
            let Some(binds) = text.binds() else {
                continue;
            };
            if Spelled::binds_module(text) {
                self.modules.push(binds);
            }
            self.names.push(binds);
        }
    }

    /// Adds the names that `import`, a `from` statement, binds, and those
    /// of them that bind pytest's `fixture`.
    fn import_from(&mut self, import: &'a StmtImportFrom) {
        let pytest = import.level == 0
            && import
                .module
                .as_ref()
                .is_some_and(|module| module.id.as_str() == PYTEST);
        for alias in &import.names {
            let name = alias.name.id.as_str();
            let binding = if name == STAR {
                ImportText::Star
            } else {
                ImportText::Name {
                    name,
                    alias: written_as(alias),
                }
            };
            let Some(binds) = binding.binds() else {
                continue;
            };
            if pytest && name == FIXTURE {
                self.fixtures.push(binds);
            }
            self.names.push(binds);
        }
    }
}

/// Returns what the imports among `statements` bind, at any depth.
pub(super) fn bound(statements: &[Stmt]) -> BoundNames<'_> {
    let mut bound = BoundNames::default();
    let mut bodies = vec![statements];
    while let Some(body) = bodies.pop() {
        for statement in body {
            match statement {
                Stmt::Import(import) => bound.import(import),
                Stmt::ImportFrom(import) => bound.import_from(import),
                Stmt::FunctionDef(function) => bodies.push(&function.body),
                Stmt::ClassDef(class) => bodies.push(&class.body),
                Stmt::If(branches) => {
                    bodies.push(&branches.body);
                    bodies.extend(
                        branches
                            .elif_else_clauses
                            .iter()
                            .map(|clause| clause.body.as_slice()),
                    );
                }
                Stmt::Try(attempt) => {
                    bodies.extend([attempt.body.as_slice(), &attempt.orelse, &attempt.finalbody]);
                    bodies.extend(attempt.handlers.iter().map(|handler| {
                        let ruff_python_ast::ExceptHandler::ExceptHandler(handler) = handler;
                        handler.body.as_slice()
                    }));
                }
                Stmt::With(with) => bodies.push(&with.body),
                Stmt::For(each) => bodies.extend([each.body.as_slice(), &each.orelse]),
                Stmt::While(during) => bodies.extend([during.body.as_slice(), &during.orelse]),
                Stmt::Match(matched) => {
                    bodies.extend(matched.cases.iter().map(|case| case.body.as_slice()));
                }
                Stmt::Return(_)
                | Stmt::Delete(_)
                | Stmt::TypeAlias(_)
                | Stmt::Assign(_)
                | Stmt::AugAssign(_)
                | Stmt::AnnAssign(_)
                | Stmt::Raise(_)
                | Stmt::Assert(_)
                | Stmt::Global(_)
                | Stmt::Nonlocal(_)
                | Stmt::Expr(_)
                | Stmt::Pass(_)
                | Stmt::Break(_)
                | Stmt::Continue(_)
                | Stmt::IpyEscapeCommand(_) => {}
            }
        }
    }
    for list in [&mut bound.names, &mut bound.fixtures, &mut bound.modules] {
        list.retain(|name| !name.is_empty());
        list.sort_unstable();
        list.dedup();
    }
    bound
}
