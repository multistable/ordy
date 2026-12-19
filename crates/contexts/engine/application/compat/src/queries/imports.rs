// SPDX-License-Identifier: MIT OR Apache-2.0
//! The imports of the module graph: those of a module or a package, a module's import of itself among them, upstream and downstream of one, and each import's line (7.6 to 7.8, 7.16 and 7.17 of `docs/spec/compat.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use super::{ModuleGraph, Unqueried};
use crate::modules::Scope;

impl ModuleGraph {
    /// Returns whether a module of the importing end imports one of the
    /// imported end directly: one module at both ends, as modules, where it
    /// imports itself.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold a module, and,
    /// as packages alone, [`Unqueried::Shared`] where the two ends share
    /// one, as grimp refuses them.
    pub fn direct_import_exists(
        &self,
        (from, to): (&str, &str),
        scope: Scope,
    ) -> Result<bool, Unqueried> {
        let (starts, finishes) = match scope {
            Scope::Package => self.ends((from, to), scope)?,
            Scope::Module => (
                self.with_descendants(from, scope)?,
                self.with_descendants(to, scope)?,
            ),
        };
        Ok(starts.iter().any(|module| {
            self.imports
                .get(*module)
                .is_some_and(|imports| imports.iter().any(|one| finishes.contains(one.as_str())))
        }))
    }

    /// Returns the modules that a module imports, or that import it, from
    /// `map`: of the module alone, itself among them where it imports
    /// itself, or of the module and every module below it, but those, where
    /// `scope` is [`Scope::Package`].
    fn direct<'s>(
        &'s self,
        map: &'s BTreeMap<String, BTreeSet<String>>,
        name: &str,
        scope: Scope,
    ) -> Result<Vec<&'s str>, Unqueried> {
        let own = self.with_descendants(name, scope)?;
        let found: BTreeSet<&str> = own
            .iter()
            .filter_map(|module| map.get(*module))
            .flatten()
            .map(String::as_str)
            .filter(|module| scope == Scope::Module || !own.contains(module))
            .collect();
        Ok(found.into_iter().collect())
    }

    /// Returns the modules that the module `name` imports directly, or the
    /// package `name` with every module below it, those excluded, where
    /// `scope` is [`Scope::Package`]; in the order of their names.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold the module.
    pub fn imported_by(&self, name: &str, scope: Scope) -> Result<Vec<&str>, Unqueried> {
        self.direct(&self.imports, name, scope)
    }

    /// Returns the modules that import the module `name` directly, or the
    /// package, as [`ModuleGraph::imported_by`] reads it.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold the module.
    pub fn importing(&self, name: &str, scope: Scope) -> Result<Vec<&str>, Unqueried> {
        self.direct(&self.importers, name, scope)
    }

    /// Returns the modules that a walk on `map` reaches from the module
    /// `name`, or from the package, as [`ModuleGraph::imported_by`] reads
    /// it, but those it starts from.
    fn reached<'s>(
        &'s self,
        map: &'s BTreeMap<String, BTreeSet<String>>,
        name: &str,
        scope: Scope,
    ) -> Result<Vec<&'s str>, Unqueried> {
        let start = self.with_descendants(name, scope)?;
        let mut seen: BTreeSet<&str> = start.clone();
        let mut next: Vec<&str> = start.iter().copied().collect();
        while let Some(module) = next.pop() {
            for one in map.get(module).into_iter().flatten() {
                if seen.insert(one.as_str()) {
                    next.push(one.as_str());
                }
            }
        }
        Ok(seen.difference(&start).copied().collect())
    }

    /// Returns every module that the module `name` imports, directly or
    /// not, or that the package does, as [`ModuleGraph::imported_by`]
    /// reads it; in the order of their names.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold the module.
    pub fn upstream(&self, name: &str, scope: Scope) -> Result<Vec<&str>, Unqueried> {
        self.reached(&self.imports, name, scope)
    }

    /// Returns every module that imports the module `name`, directly or
    /// not, or the package, as [`ModuleGraph::imported_by`] reads it; in
    /// the order of their names.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold the module.
    pub fn downstream(&self, name: &str, scope: Scope) -> Result<Vec<&str>, Unqueried> {
        self.reached(&self.importers, name, scope)
    }

    /// Returns the line that the import of `to` by `from` is
    /// kept at: the least of its statements' lines; `Some(None)` where the
    /// graph keeps none, and none where there is no such import.
    #[must_use]
    pub fn line(&self, from: &str, to: &str) -> Option<Option<NonZeroU32>> {
        self.lines.get(&(from.to_owned(), to.to_owned())).copied()
    }
}
