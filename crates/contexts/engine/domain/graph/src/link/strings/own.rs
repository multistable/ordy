// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that name a codebase's own function, and so load nothing by
//! their names: a call by a name alone that its file binds by imports
//! alone, every one from a module of the codebase whose every file defines
//! the name itself, by a `def` or a `class` at its top, and binds it no
//! other way, under any guard and in any scope, an import of it in a
//! function among them (2.83 of `docs/spec/graph.md`). The extractor, which
//! reads one file, takes such a name as its library's; linking knows the
//! files.

use std::collections::BTreeMap;

use facts::{Call, Defined, Facts, Imported};

use crate::link::names::Named;
use crate::link::read::Linking;
use crate::link::statement::from_the_top;

/// The files of each module name of the codebase.
pub(super) struct Owners<'given> {
    /// The facts of each file that bears each module name.
    modules: BTreeMap<String, Vec<&'given Facts>>,
}

impl<'given> Owners<'given> {
    /// Returns the files of each module name that `linking` gives them.
    pub(super) fn of(linking: &Linking<'_, 'given>) -> Self {
        let mut modules: BTreeMap<String, Vec<&'given Facts>> = BTreeMap::new();
        for (file, written) in linking.codebase.files.iter().enumerate() {
            if let Some(Some(named)) = linking.named.get(file) {
                modules
                    .entry(named.module())
                    .or_default()
                    .push(written.facts);
            }
        }
        Self { modules }
    }

    /// Returns whether `call`, of the file of `facts` whose module name is
    /// `named`, calls by its name alone a function that the codebase
    /// defines itself, as this file's doc says.
    pub(super) fn own(&self, call: &Call, facts: &Facts, named: Option<&Named<'_>>) -> bool {
        let Some(called) = call
            .called
            .as_deref()
            .filter(|called| !called.contains('.'))
        else {
            return false;
        };
        if bound(facts, called) {
            return false;
        }
        let mut binding = facts
            .imports
            .iter()
            .filter_map(|import| match &import.imported {
                Imported::Name {
                    origin,
                    name,
                    alias,
                } => (alias.as_deref().unwrap_or(name) == called).then_some(Some((origin, name))),
                Imported::Star { .. } => Some(None),
                Imported::Module { .. } => None,
            });
        let mut any = false;
        let every = binding.all(|import| {
            any = true;
            import.is_some_and(|(origin, name)| {
                from_the_top(origin, named)
                    .ok()
                    .and_then(|module| self.modules.get(&module))
                    .is_some_and(|files| files.iter().all(|defining| defines(defining, name)))
            })
        });
        any && every
    }
}

/// Returns whether the file of `facts` binds `name` by a definition, a
/// `def`, a `class` or an assignment, under any guard and in any scope.
fn bound(facts: &Facts, name: &str) -> bool {
    facts
        .definitions
        .iter()
        .any(|definition| definition.name == name)
}

/// Returns whether the file of `facts` defines `name` itself at its top, by
/// a `def` or a `class`, and binds it no other way: by no other definition
/// and no import, under any guard and in any scope.
fn defines(facts: &Facts, name: &str) -> bool {
    let mut defined = false;
    for definition in facts.definitions.iter().filter(|each| each.name == name) {
        match (definition.defined, definition.within) {
            (Defined::Function | Defined::Class, None) => defined = true,
            (Defined::Function | Defined::Class | Defined::Assignment, _) => return false,
        }
    }
    let imported = facts.imports.iter().any(|import| match &import.imported {
        Imported::Name {
            name: imported,
            alias,
            ..
        } => alias.as_deref().unwrap_or(imported) == name,
        Imported::Module { module, alias } => {
            alias
                .as_deref()
                .unwrap_or_else(|| module.split('.').next().unwrap_or(module))
                == name
        }
        Imported::Star { .. } => true,
    });
    defined && !imported
}
