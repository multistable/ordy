// SPDX-License-Identifier: MIT OR Apache-2.0
//! One import read on each way in which an order takes its name: the dotted name that it is looked up by, what that gives, and the file that is asked whether it makes the name imported (2.17, 2.21, 2.23 and 2.52 of `docs/spec/graph.md`).

use crate::graph::File;

use super::super::certainty::makes;
use super::super::codebase::{Imported, Origin};
use super::super::names::Named;
use super::super::order::{Allowed, Assumed};
use super::walk::{Walker, Way};
use super::{Given, Looked, Lookup};

/// One outcome of an import (2.54): how it is read on the orders of one
/// way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::written) struct Reading {
    /// The dotted name that the import is looked up by.
    pub(in crate::written) name: String,
    /// Whether the last part of that name is the name that `from a.b
    /// import c` imports: it is looked up as `a.b.c`, and not as `a.b`
    /// alone.
    pub(in crate::written) ends_with_the_imported: bool,
    /// What that name gives.
    pub(in crate::written) looked: Looked,
    /// For `from a.b import c` that names the file of `a.b.c`, the file
    /// that these orders give for `a.b`, which is asked whether it makes
    /// the name `c` (2.24, 2.52); none where `a.b` is a package with no
    /// file, and for every other reading.
    pub(in crate::written) binder: Option<File>,
    /// What the outcome assumes of the order.
    pub(in crate::written) assumed: Assumed,
    /// Where that name gives nothing, the paths at which the file of its
    /// missing part would stand (2.68).
    pub(in crate::written) would_be: Vec<String>,
}

impl Reading {
    /// Returns the file that the import names on this outcome (2.21,
    /// 2.27): the file that its name gives; none where that is a package
    /// with no file, or nothing, as where the statement fails.
    pub(in crate::written) fn names(&self) -> Option<&File> {
        match &self.looked.gives {
            Given::File(file) => Some(file),
            Given::Package | Given::Nothing => None,
        }
    }

    /// Returns whether the import loads `file` on this outcome: it names
    /// that file, or loads it on the way.
    pub(in crate::written) fn loads(&self, file: &File) -> bool {
        self.looked.gives == Given::File(file.clone()) || self.loads_before_the_last(file)
    }

    /// Returns whether `from a.b import c` loads `file` otherwise than as
    /// the module `a.b.c`: on the way to what `a.b.c` gives, or as what
    /// `a.b` gives where the import is looked up by that name alone.
    pub(in crate::written) fn loads_before_the_last(&self, file: &File) -> bool {
        let given = !self.ends_with_the_imported && self.looked.gives == Given::File(file.clone());
        given || self.looked.on_the_way.contains(file)
    }
}

/// An import read over the orders that count for its file.
pub(in crate::written) struct Read {
    /// The orders that are allowed for the import's name (2.36).
    pub(in crate::written) allowed: Allowed,
    /// Each outcome.
    pub(in crate::written) readings: Vec<Reading>,
}

/// Returns the dotted name that `origin` names, written in a file whose
/// module name is `named`: the name itself where it is written from the
/// top; and for a relative name the file's package, its module name
/// where the file is an `__init__.py` and that name less its last part
/// otherwise, less one part fewer than the level's count, and then what
/// follows the dots (2.23). `Err` holds the dots and the module named
/// after them, where the file has no package or the level drops every
/// part.
fn from_the_top(origin: &Origin, named: Option<&Named<'_>>) -> Result<String, String> {
    match origin {
        Origin::Absolute { module } => Ok(module.clone()),
        Origin::Relative { level, module } => {
            let dots = usize::try_from(level.get()).unwrap_or(usize::MAX);
            let written = || format!("{}{}", ".".repeat(dots), module.as_deref().unwrap_or(""));
            let (parts, init) = named.ok_or_else(written)?;
            let package = parts.len() - usize::from(!init && !parts.is_empty());
            let kept = package.checked_sub(dots - 1).filter(|kept| *kept > 0);
            let mut name: Vec<&str> = parts
                .iter()
                .take(kept.ok_or_else(written)?)
                .copied()
                .collect();
            name.extend(module.as_deref());
            Ok(name.join("."))
        }
    }
}

/// Returns the dot that joins a name to `written`, a relative name as
/// written: none after its dots alone.
fn dot(written: &str) -> &'static str {
    if written.ends_with('.') { "" } else { "." }
}

/// Returns what `imported` asks, written in a file whose module name is
/// `named`: the dotted name of the module, from the top, and the name
/// that a `from` statement imports from it, where it imports one. `Err`
/// holds a relative name that names nothing, by its dots, the module
/// named after them and the name imported (2.23, 2.27).
fn asked<'i>(
    imported: &'i Imported,
    named: Option<&Named<'_>>,
) -> Result<(String, Option<&'i str>), String> {
    match imported {
        Imported::Module { module } => Ok((module.clone(), None)),
        Imported::Star { origin } => Ok((from_the_top(origin, named)?, None)),
        Imported::Name { origin, name } => {
            let module = from_the_top(origin, named)
                .map_err(|written| format!("{written}{}{name}", dot(&written)))?;
            Ok((module, Some(name)))
        }
    }
}

impl Walker<'_> {
    /// Returns how the import of `name` from `module`, or of `module`
    /// itself where `name` is none, is read on `way`, a way of the name
    /// of `parts`: the module's parts, and then the name. `import a.b.c`
    /// and a star are read by the module's name. `from a.b import c` is
    /// read by `a.b.c`; or, where that name gives nothing at its last
    /// part alone and `a.b` gives a file, by `a.b`, whose file the
    /// statement then names (2.17, 2.21), save where the failure is open
    /// and that file does not make the name, in the sense in which 2.24
    /// says that a file makes one, which is then an external package's
    /// (2.26).
    fn reading(&self, module: &str, name: Option<&str>, parts: &[&str], way: &Way) -> Reading {
        let looked = Looked::of(parts, way);
        let would_be = way.would_be(parts);
        let alone = |name: String, looked: Looked, binder: Option<File>| Reading {
            ends_with_the_imported: name.len() > module.len(),
            name,
            looked,
            binder,
            assumed: way.assumed.clone(),
            would_be: Vec::new(),
        };
        let lacking = |name: String, looked: Looked, binder: Option<File>| Reading {
            would_be: would_be.clone(),
            ..alone(name, looked, binder)
        };
        let (Some(name), Some((_, of_module))) = (name, parts.split_last()) else {
            return lacking(module.to_owned(), looked, None);
        };
        let whole = format!("{module}.{name}");
        let package = way.taken.get(of_module.len().wrapping_sub(1));
        let binder = package.and_then(|part| part.as_ref().map(|(_, file)| file.clone()));
        match binder {
            Some(file) if way.lacks => {
                if looked.outside.is_none() || makes(&file, name, self.codebase) {
                    let package = Looked::of(of_module, &way.before_it_lacks());
                    alone(module.to_owned(), package, None)
                } else {
                    lacking(whole, looked, None)
                }
            }
            binder => lacking(whole, looked, binder),
        }
    }

    /// Returns each outcome of `imported` on the orders of `assumed`,
    /// written in a file that those orders run as the module `named`,
    /// or as no module. `Err` holds a relative name that names nothing.
    pub(in crate::written) fn read_on(
        &self,
        imported: &Imported,
        named: Option<&Named<'_>>,
        assumed: &Assumed,
    ) -> Result<Vec<Reading>, String> {
        let (module, name) = asked(imported, named)?;
        let parts: Vec<&str> = module.split('.').chain(name).collect();
        let ways = self.ways(&parts, assumed);
        let read = |way| self.reading(&module, name, &parts, way);
        Ok(ways.iter().map(read).collect())
    }
}

impl Lookup<'_> {
    /// Returns `imported`, written in the file, read over the orders
    /// that are allowed for its name and count for the file (2.36,
    /// 2.56), one reading for each outcome. `Err` holds a relative name
    /// that names nothing.
    pub(in crate::written) fn read(&self, imported: &Imported) -> Result<Read, String> {
        let (module, name) = asked(imported, self.named())?;
        let parts: Vec<&str> = module.split('.').chain(name).collect();
        let outcomes = self.outcomes(&parts);
        let walker = self.walker(&outcomes.allowed);
        let read = |way| walker.reading(&module, name, &parts, way);
        let readings = outcomes.ways.iter().map(read).collect();
        Ok(Read {
            allowed: outcomes.allowed,
            readings,
        })
    }
}
