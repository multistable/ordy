// SPDX-License-Identifier: MIT OR Apache-2.0
//! The root packages of the flat file: those that its contracts ask, and each top-level package that the source files of a contract that judges the codebase's source files reach by their imports, as a unit's does, so that a route through another package is judged as the native check judges it; never a module of one file, nor a package whose folder holds another's. Since import-linter judges every root package, a `protected` contract allows each that its rule does not judge, and another contract whose rule names its universe is listed widened where it imports one that no contract asks.

use std::collections::BTreeSet;

use super::frozen::{Contract, Kind};
use super::imports::Imports;
use super::names::Names;
use crate::ini::Text;

/// Returns the first part of `module`.
fn top(module: &str) -> &str {
    module.split('.').next().unwrap_or(module)
}

/// Returns the root packages of a file of `contracts` on `names` and
/// `imports`: those that the contracts ask, and each top-level package
/// that a source file of one that judges the codebase's source files
/// reaches, from one import of a source file to another.
pub(super) fn roots(names: &Names, imports: &Imports, contracts: &[Contract]) -> BTreeSet<String> {
    let packages = names.packages();
    let mut reached: BTreeSet<String> = contracts
        .iter()
        .filter(|contract| contract.sources)
        .flat_map(|contract| contract.roots.iter().cloned())
        .collect();
    loop {
        let more: BTreeSet<String> = names
            .sources()
            .filter(|module| reached.contains(top(module)))
            .flat_map(|module| imports.imported(module))
            .filter(|imported| names.source(imported))
            .map(top)
            .filter(|package| packages.contains(package) && !reached.contains(*package))
            .map(str::to_owned)
            .collect();
        if more.is_empty() {
            break;
        }
        reached.extend(more);
    }
    contracts
        .iter()
        .flat_map(|contract| contract.roots.iter().cloned())
        .chain(reached)
        .collect()
}

/// Lets each `protected` contract of `contracts`, in a file whose root
/// packages are `roots`, allow each root package that it does not ask,
/// with its modules, so that it judges no importer that its rule does not.
pub(super) fn allowed(contracts: &mut [Contract], roots: &BTreeSet<String>) {
    for contract in contracts
        .iter_mut()
        .filter(|contract| contract.kind == Kind::Protected)
    {
        let alone = contract.options.iter().any(
            |(key, value)| matches!(value, Text::One(text) if *key == "as_packages" && text == "False"),
        );
        let more: Vec<String> = roots
            .difference(&contract.roots)
            .flat_map(|root| {
                let below = alone.then(|| format!("{root}.**"));
                std::iter::once(root.clone()).chain(below)
            })
            .collect();
        for (key, value) in &mut contract.options {
            if let Text::Lines(items) = value
                && *key == "allowed_importers"
            {
                for module in &more {
                    if !items.iter().any(|(_, held)| held == module) {
                        items.push((Vec::new(), module.clone()));
                    }
                }
            }
        }
    }
}

/// Takes out of each `layers` and `independence` contract of `contracts`
/// the external packages, by their top names, that none of `read`, the
/// imports that import-linter reads of the root packages, is into: no import
/// of the head breaks its rule by one, and import-linter, whose graph lacks
/// it, refuses the whole file for it. Returns each contract, by its index,
/// that lacks one, with why.
pub(super) fn unimported(contracts: &mut [Contract], read: &Imports) -> Vec<(usize, String)> {
    let mut narrowed = Vec::new();
    for (at, contract) in contracts
        .iter_mut()
        .enumerate()
        .filter(|(_, contract)| matches!(contract.kind, Kind::Layers | Kind::Independence))
    {
        let imported =
            |package: &str| package.contains('.') || read.importing(package).next().is_some();
        let (held, absent) = std::mem::take(&mut contract.external)
            .into_iter()
            .partition::<BTreeSet<String>, _>(|package| imported(package));
        for (_, value) in &mut contract.options {
            if let Text::Lines(items) = value {
                items.retain(|(_, item)| !absent.contains(item));
            }
        }
        contract.external = held;
        narrowed.extend(absent.into_iter().map(|package| (at, format!("Its contract leaves out `{package}`, which nothing in the root packages imports at the head, since import-linter refuses the whole file for it."))));
    }
    narrowed
}

/// Returns, for each contract of `contracts` whose rule names its universe
/// and follows routes, why it is widened in a file whose root packages are
/// `roots`: where a module of the root packages that it asks imports one of
/// another, through which import-linter follows a route that its rule does
/// not; with its index. A `protected` one allows each root package beside
/// its own.
pub(super) fn widened(
    imports: &Imports,
    contracts: &[Contract],
    roots: &BTreeSet<String>,
) -> Vec<(usize, String)> {
    let mut widened = Vec::new();
    for (at, contract) in contracts.iter().enumerate() {
        let mut keys = contract.options.iter().map(|(key, _)| *key);
        let direct = keys.any(|key| key == "allow_indirect_imports");
        if contract.sources || contract.kind == Kind::Protected || direct {
            continue;
        }
        let beside = |module: &str| {
            let top = top(module);
            roots.contains(top) && !contract.roots.contains(top)
        };
        let entered: BTreeSet<&str> = imports
            .each()
            .filter(|(from, to)| contract.roots.contains(top(from)) && beside(to))
            .map(|(_, to)| top(to))
            .collect();
        if !entered.is_empty() {
            let named: Vec<String> = entered.iter().map(|root| format!("`{root}`")).collect();
            widened.push((
                at,
                format!(
                    "The file names {} as a root package, for another of its contracts or since a unit's files reach it; its universe leaves it out, a module of the root packages that it asks imports it, and import-linter follows a route through every root package.",
                    named.join(", ")
                ),
            ));
        }
    }
    widened
}
