// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `layers` contract and an `independence` one drafted: each container a unit with the contract's layers, and else, as compat reads them, one forbid for each element, to the elements above it and to its peers in an independent layer, avoiding every other element (4.3 and 4.4 of `docs/spec/compat.md`).

use graph::Role;

use crate::contract::{Independence, Layers};
use crate::fields::Layer;
use crate::modules::Scope;

use super::Cause;
use super::drafts::{Drafted, Drafting, Form, Rule, Unit};
use super::sets::{Written, named, slug, written};

/// An element of a layered contract: its module, its level, top first,
/// and whether the elements of its level may not load each other.
struct Element {
    /// Its module.
    name: String,
    /// Its level.
    level: usize,
    /// Whether its level's elements are independent.
    independent: bool,
}

/// Drafts `elements` as compat reads a contract of them: one forbid for
/// each, on reaching, to the elements above it and to its peers in an
/// independent level, avoiding every other element.
fn forbids<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    elements: &[Element],
    drafted: &mut Drafted,
) {
    let each: Vec<Option<Written>> = elements
        .iter()
        .map(|element| written(drafting, &element.name, Scope::Package))
        .collect();
    for (at, element) in elements.iter().enumerate() {
        let Some(Some(from)) = each.get(at) else {
            continue;
        };
        let mut to = Written::default();
        let mut avoiding = Written::default();
        for (other, (of, held)) in elements.iter().zip(&each).enumerate() {
            let Some(held) = held.as_ref().filter(|_| other != at) else {
                continue;
            };
            avoiding.extend(held);
            let peer = of.level == element.level && element.independent;
            if of.level < element.level || peer {
                to.extend(held);
            }
        }
        if to.is_empty() {
            continue;
        }
        drafted.rules.push(Rule {
            id: format!("{}-{}", drafted.id, slug(&element.name)),
            form: Form::Forbid {
                from: from.texts.clone(),
                to: to.texts,
                avoiding: (!avoiding.is_empty()).then_some(avoiding.texts),
                direct: false,
            },
            subject: from.paths.clone(),
            second: to.paths,
            home: None,
        });
    }
}

/// Drafts `form`: its modules one independent level.
pub(super) fn independence<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    form: &Independence,
    drafted: &mut Drafted,
) {
    let elements: Vec<Element> = named(drafting, &form.modules)
        .into_iter()
        .map(|name| Element {
            name,
            level: 0,
            independent: true,
        })
        .collect();
    forbids(drafting, &elements, drafted);
}

/// Returns the elements of `stack` under the package `container`, none
/// for the layers named whole, each optional one that the codebase does
/// not hold left.
fn elements<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    stack: &[Layer],
    container: Option<&str>,
    drafted: &mut Drafted,
) -> Vec<Element> {
    let mut elements = Vec::new();
    for (level, layer) in stack.iter().enumerate() {
        for tail in &layer.tails {
            let name =
                container.map_or_else(|| tail.name.clone(), |c| format!("{c}.{}", tail.name));
            if tail.optional && !drafting.modules.holds(&name) {
                drafted.leave(Cause::OptionalAbsent, &name, None);
                continue;
            }
            elements.push(Element {
                name,
                level,
                independent: layer.independent,
            });
        }
    }
    elements
}

/// Drafts `form`: each container a unit at its folder with the contract's
/// layers, where no other contract's layers have taken that folder; and
/// else, and with no container, one forbid for each element.
pub(super) fn layers<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    form: &Layers,
    drafted: &mut Drafted,
) {
    if form.containers.is_empty() {
        let elements = elements(drafting, &form.stack, None, drafted);
        forbids(drafting, &elements, drafted);
        return;
    }
    let mut united = false;
    for container in named(drafting, &form.containers) {
        let folders = drafting.places.folders(&container);
        let taken = |folder: &String| {
            drafting
                .units
                .get(folder)
                .is_some_and(|unit| !unit.layers.is_empty())
        };
        match folders.as_slice() {
            [folder] if !taken(folder) => {
                let unit = unit(drafting, form, (&container, folder), drafted);
                drafting.units.insert(folder.clone(), unit);
                united = true;
            }
            _ => {
                let elements = elements(drafting, &form.stack, Some(&container), drafted);
                forbids(drafting, &elements, drafted);
            }
        }
    }
    if united {
        let id = drafted.id.clone();
        drafted.leave(Cause::UniverseNarrowed, &id, None);
    }
}

/// Returns the unit at `folder`, the folder of `container`, with the
/// layers of `form` that the codebase holds, each a path inside it, and
/// records the rules of its layers as the contract's.
fn unit<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    form: &Layers,
    (container, folder): (&str, &str),
    drafted: &mut Drafted,
) -> Unit {
    let mut levels: Vec<(Vec<String>, bool)> = Vec::new();
    for layer in &form.stack {
        let mut paths = Vec::new();
        for tail in &layer.tails {
            let name = format!("{container}.{}", tail.name);
            if !drafting.modules.holds(&name) {
                drafted.leave(Cause::OptionalAbsent, &name, None);
                continue;
            }
            paths.push(tail.name.replace('.', "/"));
        }
        if !paths.is_empty() {
            levels.push((paths, layer.independent));
        }
    }
    let mut ruled = Vec::new();
    let mut above = 0_usize;
    for (paths, independent) in &levels {
        let peers = *independent && paths.len() > 1;
        if above > 0 || peers {
            ruled.extend(paths.iter().cloned());
        }
        above += paths.len();
    }
    drafted.layered.push((folder.to_owned(), ruled));
    Unit {
        layers: levels,
        exhaustive: form.exhaustive.then(|| form.exhaustive_ignores.clone()),
        words: drafted.words.clone(),
    }
}
