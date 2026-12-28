// SPDX-License-Identifier: MIT OR Apache-2.0
//! What linking reads of each file of a codebase once, before it reads the names that the file's statements write, and then only reads: what every piece of a codebase linked apart shares.

use super::super::codebase::Codebase;
use super::super::lazy::LazyModules;
use super::super::makes::Makes;
use super::super::names::Named;
use super::super::order::{Group, NOTHING};
use super::super::statement::{Reader, Statement, whole};
use super::super::walk::Lookups;

/// What linking reads of each file of a codebase before it reads the names
/// that its statements write: its module name, the orders that count for
/// it, its imports as they are written and what it makes. It is made once,
/// and then only read, by every piece of the codebase linked apart.
pub(in crate::link) struct Files<'given> {
    /// Each file's module name, by the file's place; none for a path
    /// given before, which is read once.
    pub(super) named: Vec<Option<Named<'given>>>,
    /// For each file, the orders that count among those that have its
    /// own project first (2.56).
    pub(super) own: Vec<Group>,
    /// Each file's imports, as they are written, but for one whose name
    /// is not whole, which is not read (2.34); none for a path given
    /// before.
    pub(super) statements: Vec<Vec<Statement<'given>>>,
    /// What each file makes at its top level whatever the order (2.24).
    pub(super) makes: Vec<Makes<'given>>,
    /// Whether each file's facts are read, by the file's place: a file
    /// whose facts are not read has no module name, statement or name
    /// that it makes here.
    pub(super) read: Vec<bool>,
}

impl<'given> Files<'given> {
    /// Returns what linking reads of each file of `codebase` whose facts
    /// `read` says are read, its module name and the orders that count for
    /// it found by `lookups`, and its imports read as they are written,
    /// each whose name is whole: none for a path given before, which says
    /// what its first file says and is read once. A file whose facts are not read costs nothing
    /// more than its place.
    pub(in crate::link) fn of(
        codebase: &Codebase<'given>,
        lookups: &mut Lookups<'_, 'given>,
        read: Vec<bool>,
    ) -> Self {
        let files = codebase.files.len();
        let mut named = Vec::with_capacity(files);
        let mut own = Vec::with_capacity(files);
        let mut statements: Vec<Vec<Statement<'given>>> = Vec::with_capacity(files);
        for (place, file) in codebase.files.iter().enumerate() {
            if !read.get(place).copied().unwrap_or(false) {
                named.push(None);
                own.push(NOTHING);
                statements.push(Vec::new());
                continue;
            }
            let name = Named::of(file.path, place, lookups);
            let module = name.as_ref().map(Named::module);
            let first = lookups.index().stands_first(place);
            own.push(lookups.counted(first, place, module.as_deref()));
            let lazy = LazyModules::of(file.facts);
            let reader = Reader {
                facts: file.facts,
                named: name.as_ref(),
                lazy: &lazy,
                mode: codebase.lazy,
            };
            let read = |import| Statement::read(import, &reader);
            let once = lookups.index().first(file.path) == Some(place);
            let imports = file.facts.imports.iter().filter(|_| once);
            let imports = imports.filter(|import| whole(&import.imported));
            statements.push(imports.map(read).collect());
            named.push(name);
        }
        let made = codebase.files.iter().zip(&statements).zip(&read);
        let makes = made
            .map(|((file, own), read)| read.then(|| Makes::of(file.facts, own)).unwrap_or_default())
            .collect();
        Self {
            named,
            own,
            statements,
            makes,
            read,
        }
    }
}
