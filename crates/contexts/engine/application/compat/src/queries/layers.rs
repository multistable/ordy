// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dependencies that break a layered architecture, as grimp 3.20 finds them: for each pair of layers that may not depend on each other, the chains between them that pass through no other layer, each split into the modules that start it, the route between and the modules that end it (7.12 to 7.14 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

use super::{ModuleGraph, Unqueried};
use crate::chains::{apart, exists};
use crate::modules::Scope;

/// A layer, as grimp takes one: the modules that stand side by side in
/// it, by their names below a container, or whole where there is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    /// The modules of the layer.
    pub modules: Vec<String>,
    /// Whether no module of the layer may depend on another of it.
    pub independent: bool,
    /// Whether every chain from a layer above it to a layer below it must
    /// pass through it.
    pub closed: bool,
}

/// A route of a dependency: the modules of the importing layer that start
/// it, those between, and the modules of the imported layer that end it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Route {
    /// The modules of the importing layer that import the route's first
    /// module between, or that import a module of the imported one
    /// directly, in the order of their names.
    pub heads: Vec<String>,
    /// The modules between, in the route's order; none where the import is
    /// direct.
    pub middle: Vec<String>,
    /// The modules of the imported layer that the route's last module
    /// between imports, or that are imported directly, in the order of
    /// their names.
    pub tails: Vec<String>,
}

/// A dependency of one layer's module on another's that the layers
/// forbid, with its routes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dependency {
    /// The module of the layer that depends.
    pub importer: String,
    /// The module of the layer depended on.
    pub imported: String,
    /// Its routes, in their order, each once.
    pub routes: Vec<Route>,
}

/// Returns the pairs of a layer's module that may not depend on another,
/// `levels` the layers' modules found, highest first: a lower layer's on
/// a higher one's; one module of an independent layer on another of it;
/// and a higher layer's on a lower one's where a closed layer stands
/// between them.
fn forbidden(levels: &[(Vec<String>, &Layer)]) -> BTreeSet<(String, String)> {
    let mut pairs = BTreeSet::new();
    for (index, (modules, layer)) in levels.iter().enumerate() {
        for module in modules {
            for (lower, _) in levels.iter().skip(index + 1) {
                for below in lower {
                    pairs.insert((below.clone(), module.clone()));
                }
            }
            if layer.independent {
                for sibling in modules.iter().filter(|sibling| *sibling != module) {
                    pairs.insert((module.clone(), sibling.clone()));
                }
            }
            let mut closed = false;
            for (higher, above) in levels.iter().take(index).rev() {
                if closed {
                    for over in higher {
                        pairs.insert((over.clone(), module.clone()));
                    }
                }
                closed |= above.closed;
            }
        }
    }
    pairs
}

/// Returns the modules of `end` that `joins` holds of, in the order of
/// their names.
fn joined(end: &BTreeSet<&str>, joins: impl Fn(&str) -> bool) -> Vec<String> {
    end.iter()
        .filter(|module| joins(module))
        .map(|module| (*module).to_owned())
        .collect()
}

impl ModuleGraph {
    /// Returns the dependencies that `layers`, highest first, forbid, in
    /// each container of `containers`, or among whole names where none is
    /// named, in their order: a layer's module that the graph does not
    /// hold is passed over, as grimp passes it over.
    ///
    /// # Errors
    ///
    /// [`Unqueried::TwoLayers`] where more than one layer names a module,
    /// [`Unqueried::NoContainer`] where the graph does not hold a
    /// container, and [`Unqueried::Shared`] where one layer's module
    /// stands below another's.
    pub fn illegal_for_layers(
        &self,
        layers: &[Layer],
        containers: &[String],
    ) -> Result<Vec<Dependency>, Unqueried> {
        let mut seen = BTreeSet::new();
        let twice: BTreeSet<String> = layers
            .iter()
            .flat_map(|layer| &layer.modules)
            .filter(|module| !seen.insert(module.as_str()))
            .cloned()
            .collect();
        if !twice.is_empty() {
            return Err(Unqueried::TwoLayers(twice.into_iter().collect()));
        }
        if let Some(missing) = containers.iter().find(|one| !self.nodes.contains_key(*one)) {
            return Err(Unqueried::NoContainer(missing.clone()));
        }
        let within: Vec<Option<&str>> = if containers.is_empty() {
            vec![None]
        } else {
            containers.iter().map(|one| Some(one.as_str())).collect()
        };
        let mut found = Vec::new();
        for container in within {
            let levels: Vec<(Vec<String>, &Layer)> = layers
                .iter()
                .map(|layer| {
                    let named = layer.modules.iter().map(|tail| {
                        container.map_or_else(|| tail.clone(), |above| format!("{above}.{tail}"))
                    });
                    let held = named.filter(|name| self.nodes.contains_key(name)).collect();
                    (held, layer)
                })
                .collect();
            let mut all = BTreeSet::new();
            for (modules, _) in &levels {
                for module in modules {
                    all.extend(self.with_descendants(module, Scope::Package)?);
                }
            }
            for pair in forbidden(&levels) {
                found.extend(self.dependency(&pair, &all)?);
            }
        }
        found.sort();
        found.dedup();
        Ok(found)
    }

    /// Returns the dependency of `importer` on `imported`, each with every
    /// module below it, through no other module of `all`, the layers'
    /// modules; none where there is no such chain.
    fn dependency(
        &self,
        (from, to): &(String, String),
        all: &BTreeSet<&str>,
    ) -> Result<Option<Dependency>, Unqueried> {
        let (starts, finishes) = self.ends((from, to), Scope::Package)?;
        if !self.searched((&starts, &finishes), &BTreeSet::new(), exists) {
            return Ok(None);
        }
        let avoided: BTreeSet<&str> = all
            .iter()
            .filter(|module| !starts.contains(*module) && !finishes.contains(*module))
            .copied()
            .collect();
        let chains = self.searched((&starts, &finishes), &avoided, apart);
        let mut routes = BTreeSet::new();
        for chain in &chains {
            let chain = self.named(chain);
            let (Some(head), Some(tail)) = (chain.first(), chain.last()) else {
                continue;
            };
            let middle: Vec<String> = chain
                .get(1..chain.len().saturating_sub(1))
                .unwrap_or_default()
                .iter()
                .map(|module| (*module).to_owned())
                .collect();
            let (heads, tails) = match (middle.first(), middle.last()) {
                (Some(first), Some(last)) => (
                    joined(&starts, |one| self.imports_of(one, first)),
                    joined(&finishes, |one| self.imports_of(last, one)),
                ),
                _ => (vec![(*head).to_owned()], vec![(*tail).to_owned()]),
            };
            routes.insert(Route {
                heads,
                middle,
                tails,
            });
        }
        Ok((!routes.is_empty()).then(|| Dependency {
            importer: from.clone(),
            imported: to.clone(),
            routes: routes.into_iter().collect(),
        }))
    }

    /// Returns whether `from` imports `to` directly.
    fn imports_of(&self, from: &str, to: &str) -> bool {
        self.imports
            .get(from)
            .is_some_and(|imports| imports.contains(to))
    }
}
