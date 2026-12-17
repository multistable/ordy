// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `layers` contract and an `independence` one drafted: each container a unit with the contract's layers where its structural rules, which judge the source files, judge what compat judges on the head; and else, as compat reads them, one forbid for each element, to the elements above it and to its peers in an independent layer, avoiding every other element, with an open unit at the container whose exhaustive set leaves out what compat finds undeclared (4.3 and 4.4 of `docs/spec/compat.md`, 13.6 and 13.9 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use graph::{Role, Selector};

use crate::contract::{Independence, Layers};
use crate::fields::Layer;
use crate::modules::Scope;

use super::Cause;
use super::drafts::{Drafted, Drafting, Form, Rule, Unit};
use super::homes::within;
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

/// What a container of a `layers` contract becomes.
enum Container {
    /// A unit at its one folder, with the layers that the codebase holds
    /// and its exhaustive set.
    Unit(String, Unit),
    /// One forbid for each element, and at each of its folders, where the
    /// contract is exhaustive, an open unit with its exhaustive set alone.
    Forbids(Vec<(String, Vec<String>)>),
}

/// Returns the levels of `form` in `container` that the codebase holds,
/// top first, each its layers' paths inside the container and whether they
/// are independent, with the optional layers that it does not hold.
fn levels<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    form: &Layers,
    container: &str,
) -> (Vec<(Vec<String>, bool)>, Vec<String>) {
    let mut levels = Vec::new();
    let mut absent = Vec::new();
    for layer in &form.stack {
        let mut paths = Vec::new();
        for tail in &layer.tails {
            let name = format!("{container}.{}", tail.name);
            if drafting.modules.holds(&name) {
                paths.push(tail.name.replace('.', "/"));
            } else {
                absent.push(name);
            }
        }
        if !paths.is_empty() {
            levels.push((paths, layer.independent));
        }
    }
    (levels, absent)
}

/// Returns whether `child`, a child of a unit, can be named in the unit's
/// `exhaustive.except`, which names a child by its text alone, read as a
/// selector: where it reads as its own path, and not as a word of a
/// selector, as `files` or `self` do, nor in quotes.
fn spelled(child: &str) -> bool {
    Selector::read(child, "").is_ok_and(|read| read.names_path(child) == Some(true))
        && !Selector::written_path(child).starts_with('"')
        && !child.contains('*')
}

/// Returns the children of the folder `folder`, of the container
/// `container`, that its exhaustive set leaves out: each child on the head
/// that holds none of `layers` and that compat does not find among
/// `undeclared`; none where a child that compat finds undeclared holds a
/// layer, which a unit with that layer cannot say.
///
/// # Errors
///
/// A child that compat finds undeclared and that is no child on the head,
/// or one that the exhaustive set must leave out and that no `except` can
/// spell, which no native form says.
fn excepted<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    (container, folder): (&str, &str),
    layers: &[String],
    undeclared: &[String],
) -> Result<Option<Vec<String>>, String> {
    let left: BTreeSet<&str> = undeclared
        .iter()
        .filter_map(|name| name.strip_prefix(container)?.strip_prefix('.'))
        .filter(|child| !child.contains('.'))
        .collect();
    let children = drafting.places.children(folder);
    if let Some(lost) = left.iter().find(|child| !children.contains(**child)) {
        return Err(format!(
            "compat finds `{container}.{lost}` undeclared, which is no child of `{folder}` on the head"
        ));
    }
    let mut except = Vec::new();
    for child in children {
        let layered = layers.iter().any(|layer| within(layer, &child));
        match (layered, left.contains(child.as_str())) {
            (true, true) => return Ok(None),
            (true, false) | (false, true) => {}
            (false, false) if !spelled(&child) => {
                return Err(format!(
                    "the exhaustive set of `{folder}` must leave out its child `{child}`, which no `except` can name"
                ));
            }
            (false, false) => except.push(child),
        }
    }
    Ok(Some(except))
}

/// Returns what `container`, a container of `form` whose folders are
/// `folders`, becomes: a unit where it has one folder that no other
/// contract's layers or exhaustive set hold, whose structural rules judge
/// what compat judges on the head, and whose exhaustive set can say what
/// compat finds undeclared; and else forbids.
///
/// # Errors
///
/// Where its exhaustive set can be written at none of its folders: one
/// that another contract's unit holds, or a child that no `except` says.
fn container<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    (form, undeclared): (&Layers, &[String]),
    (container, folders): (&str, &[String]),
) -> Result<Container, String> {
    let taken = |folder: &String| {
        drafting
            .units
            .get(folder)
            .is_some_and(|unit| !unit.layers.is_empty() || unit.exhaustive.is_some())
    };
    if let [folder] = folders
        && !taken(folder)
        && drafting.places.exact(folder)
    {
        let (levels, _) = levels(drafting, form, container);
        let paths: Vec<String> = levels.iter().flat_map(|(paths, _)| paths.clone()).collect();
        let exhaustive = if form.exhaustive {
            excepted(drafting, (container, folder), &paths, undeclared)?.map(Some)
        } else {
            Some(None)
        };
        if let Some(exhaustive) = exhaustive {
            let unit = Unit {
                layers: levels,
                exhaustive,
                words: (None, None),
            };
            return Ok(Container::Unit(folder.clone(), unit));
        }
    }
    let mut units = Vec::new();
    for folder in folders.iter().filter(|_| form.exhaustive) {
        if taken(folder) {
            return Err(format!(
                "its container `{folder}` is the unit of another contract's layers or exhaustive set"
            ));
        }
        let except = excepted(drafting, (container, folder), &[], undeclared)?;
        units.push((folder.clone(), except.unwrap_or_default()));
    }
    Ok(Container::Forbids(units))
}

/// Returns the paths of the layers of `levels` that make rules: each but
/// those of the top level, and those of a top level of independent peers.
fn ruled(levels: &[(Vec<String>, bool)]) -> Vec<String> {
    let mut ruled = Vec::new();
    let mut above = 0_usize;
    for (paths, independent) in levels {
        let peers = *independent && paths.len() > 1;
        if above > 0 || peers {
            ruled.extend(paths.iter().cloned());
        }
        above += paths.len();
    }
    ruled
}

/// Drafts `form`, whose containers' children compat finds `undeclared`
/// where it is exhaustive: each container as [`container`] says, each
/// optional layer and each item of `exhaustive_ignores` that the head does
/// not hold left; with no container, one forbid for each element; and the
/// contract not migrated where no native form says one of its containers.
pub(super) fn layers<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    (form, undeclared): (&Layers, &[String]),
    drafted: &mut Drafted,
) {
    if form.containers.is_empty() {
        let elements = elements(drafting, &form.stack, None, drafted);
        forbids(drafting, &elements, drafted);
        return;
    }
    let mut each = Vec::new();
    for name in named(drafting, &form.containers) {
        let folders = drafting.places.folders(&name);
        match container(drafting, (form, undeclared), (&name, &folders)) {
            Ok(made) => each.push((name, folders, made)),
            Err(why) => {
                drafted.not = Some(why);
                return;
            }
        }
    }
    for (name, folders, made) in each {
        match made {
            Container::Unit(folder, mut unit) => {
                for layer in levels(drafting, form, &name).1 {
                    drafted.leave(Cause::OptionalAbsent, &layer, None);
                }
                drafted.layered.push((folder.clone(), ruled(&unit.layers)));
                unit.words = drafted.words.clone();
                drafting.units.insert(folder, unit);
            }
            Container::Forbids(units) => {
                let elements = elements(drafting, &form.stack, Some(&name), drafted);
                forbids(drafting, &elements, drafted);
                for (folder, except) in units {
                    let unit = drafting.units.entry(folder.clone()).or_default();
                    unit.exhaustive = Some(except);
                    unit.words = drafted.words.clone();
                    drafted.layered.push((folder, Vec::new()));
                }
            }
        }
        let held = |item: &String| {
            let mut children = folders
                .iter()
                .map(|folder| drafting.places.children(folder));
            children.any(|children| children.contains(item))
        };
        let absent = form.exhaustive_ignores.iter().filter(|item| !held(item));
        let absent: Vec<String> = absent.map(|item| format!("{name}.{item}")).collect();
        for item in absent.iter().filter(|_| form.exhaustive) {
            drafted.leave(Cause::OptionalAbsent, item, None);
        }
    }
}
