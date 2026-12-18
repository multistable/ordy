// SPDX-License-Identifier: MIT OR Apache-2.0
//! Acyclic rules read for their flat form: each the generation of an ancestor's descendants at one depth, its members the units at that depth below the ancestor's folder, which its universe is, less what import-linter does not read, and its set to avoid the rest of that folder; the generations of one ancestor, from the first, one `acyclic_siblings` contract whose depth is one less than their count, and whose skipped packages are those of a generation whose children the next one does not hold.

use std::collections::{BTreeMap, BTreeSet};

use declarations::Unit;
use graph::{Outline, Selector};
use rules::{Declaration, Form, Universe};

use super::forbids::contract;
use super::frozen::{Contract, Kind, lines};
use super::names::Names;
use super::sets::kept_paths;
use super::settings::Settings;
use crate::ini::Text;
use crate::migrate::spelled;

/// The generation of an ancestor's descendants that an acyclic rule keeps
/// acyclic.
#[derive(Clone, Debug)]
pub(super) struct Generation {
    /// The rule.
    pub(super) declaration: Declaration,
    /// Its settings.
    pub(super) settings: Settings,
    /// The ancestor.
    pub(super) ancestor: String,
    /// How many levels below it, from 1.
    pub(super) depth: usize,
    /// The modules of its members.
    pub(super) members: BTreeSet<String>,
}

/// Returns whether the unit name `name` is one that `pattern` names, each
/// `*` one part and each `**` any number of them.
fn named_by(pattern: &[&str], name: &[&str]) -> bool {
    match (pattern.split_first(), name.split_first()) {
        (Some((&"**", rest)), _) => {
            (0..=name.len()).any(|skip| name.get(skip..).is_some_and(|tail| named_by(rest, tail)))
        }
        (None, None) => true,
        (None, Some(_)) | (Some(_), None) => false,
        (Some((part, rest)), Some((held, after))) => {
            (*part == "*" || part == held) && named_by(rest, after)
        }
    }
}

/// Returns the paths of the units that `selector` names among `units`: a
/// unit, or a union of them.
pub(super) fn unit_paths<'u>(selector: &Selector, units: &'u [Unit]) -> Option<Vec<&'u str>> {
    match selector.outline() {
        Outline::Unit(pattern) => {
            let pattern: Vec<&str> = pattern.split('/').collect();
            let paths: Vec<&str> = units
                .iter()
                .filter(|unit| named_by(&pattern, &unit.name.split('/').collect::<Vec<_>>()))
                .map(|unit| unit.path.as_str())
                .collect();
            (!paths.is_empty()).then_some(paths)
        }
        Outline::Union(operands) => {
            let mut paths = Vec::new();
            for operand in &operands {
                paths.extend(unit_paths(operand, units)?);
            }
            Some(paths)
        }
        Outline::Path(_)
        | Outline::External(_)
        | Outline::Member
        | Outline::Siblings
        | Outline::Except(..)
        | Outline::Other => None,
    }
}

/// Returns the one folder that `universe` is, less paths at which
/// import-linter reads nothing on `names`, as a migration leaves them out
/// where a route through them breaks the rule; none where it is another set.
fn folder(names: &Names, universe: &Selector) -> Option<String> {
    match universe.outline() {
        Outline::Path(top) => Some(top.to_owned()),
        Outline::Except(kept, taken) => {
            let mut left = Vec::new();
            kept_paths(&taken, &mut left)?;
            folder(names, &kept).filter(|_| left.iter().all(|path| names.unread(path)))
        }
        Outline::Union(_)
        | Outline::Unit(_)
        | Outline::External(_)
        | Outline::Member
        | Outline::Siblings
        | Outline::Other => None,
    }
}

/// Returns the generation that the acyclic rule `declaration`, whose
/// settings are `settings`, keeps acyclic, read on `names` and `units`.
///
/// # Errors
///
/// Why it is none: its universe is no one folder of a module, less what
/// import-linter does not read, its set to avoid is not the rest of that
/// folder, or its members are no units at one depth below it.
pub(super) fn generation(
    (names, units): (&Names, &[Unit]),
    declaration: &Declaration,
    settings: &Settings,
) -> Result<Generation, String> {
    let alone = "It is no generation of the descendants of one ancestor, which alone an `acyclic_siblings` contract keeps acyclic.";
    let Form::Acyclic { subject, avoiding } = &declaration.rule.form else {
        return Err(alone.to_owned());
    };
    let Universe::Named(universe) = &declaration.rule.universe else {
        return Err(alone.to_owned());
    };
    let top = folder(names, universe.selector()).ok_or_else(|| alone.to_owned())?;
    let rest = avoiding.as_ref().map(Selector::outline);
    if !matches!(&rest, Some(Outline::Except(kept, _)) if kept.outline() == Outline::Path(&top)) {
        return Err(alone.to_owned());
    }
    let ancestor = names.named(&top).ok_or_else(|| alone.to_owned())?.module;
    let paths = unit_paths(&subject.set, units).ok_or_else(|| alone.to_owned())?;
    let prefix = format!("{top}/");
    let mut depths = BTreeSet::new();
    let mut members = BTreeSet::new();
    for path in paths.into_iter().filter(|path| !names.unread(path)) {
        let below = path.strip_prefix(&prefix).ok_or_else(|| alone.to_owned())?;
        depths.insert(below.split('/').count());
        members.insert(names.named(path).ok_or_else(|| alone.to_owned())?.module);
    }
    let [depth] = depths.into_iter().collect::<Vec<_>>()[..] else {
        return Err(alone.to_owned());
    };
    Ok(Generation {
        declaration: declaration.clone(),
        settings: settings.clone(),
        ancestor,
        depth,
        members,
    })
}

/// Returns the id that the generations of one contract share: the rule's
/// id, as its file writes it, without the ancestor and the depth that
/// migrate adds to it, `-<ancestor>-<depth>`; or without the depth alone.
fn base(generation: &Generation) -> String {
    let id = &generation.declaration.rule.id;
    let id = id.rsplit('/').next().unwrap_or(id);
    let depth = format!("-{}", generation.depth);
    let Some(less) = id.strip_suffix(&depth) else {
        return id.to_owned();
    };
    let ancestor = format!("-{}", spelled(&generation.ancestor));
    less.strip_suffix(&ancestor).unwrap_or(less).to_owned()
}

/// Returns the packages of `generations`, those of one ancestor in their
/// order of depth, whose descendants the generation below does not hold.
fn skipped(names: &Names, generations: &[&Generation]) -> BTreeSet<String> {
    let mut skipped = BTreeSet::new();
    for pair in generations.windows(2) {
        let [above, below] = pair else {
            continue;
        };
        for member in &above.members {
            let children = names.children(member);
            if !children.is_empty() && children.iter().all(|child| !below.members.contains(*child))
            {
                skipped.insert(member.clone());
            }
        }
    }
    skipped
}

/// Returns the `acyclic_siblings` contracts of `generations`: those of one
/// id and settings, and of each ancestor every depth from the first, one
/// contract over every ancestor that has as many; with the rules whose
/// generations are not so, each with why.
pub(super) fn contracts(
    names: &Names,
    generations: Vec<Generation>,
) -> (Vec<Contract>, Vec<(Declaration, String)>) {
    let mut grouped: BTreeMap<(String, String), BTreeMap<String, Vec<Generation>>> =
        BTreeMap::new();
    for generation in generations {
        let key = (
            base(&generation),
            format!("{:?}", generation.settings.point),
        );
        grouped
            .entry(key)
            .or_default()
            .entry(generation.ancestor.clone())
            .or_default()
            .push(generation);
    }
    let mut made: Vec<Contract> = Vec::new();
    let mut refused = Vec::new();
    for ((id, _), ancestors) in grouped {
        let mut by_depth: BTreeMap<usize, Contract> = BTreeMap::new();
        for (ancestor, mut held) in ancestors {
            held.sort_by_key(|generation| generation.depth);
            let ordered: Vec<&Generation> = held.iter().collect();
            let whole = ordered
                .iter()
                .enumerate()
                .all(|(at, generation)| generation.depth == at + 1);
            if !whole {
                let why = "Its generations are not each of the depths from the first below its ancestor, which an `acyclic_siblings` contract keeps.";
                refused.extend(
                    held.iter()
                        .map(|one| (one.declaration.clone(), why.to_owned())),
                );
                continue;
            }
            let Some(first) = ordered.first() else {
                continue;
            };
            let depth = ordered.len().saturating_sub(1);
            let skip = skipped(names, &ordered);
            let rules = held.iter().map(|one| one.declaration.rule.id.clone());
            if let Some(contract) = by_depth.get_mut(&depth) {
                contract.rules.extend(rules);
                contract
                    .roots
                    .extend(first.settings.roots.clone().unwrap_or_default());
                for (key, value) in &mut contract.options {
                    if let ("ancestors" | "skip_descendants", Text::Lines(items)) = (*key, value) {
                        let more = if *key == "ancestors" {
                            vec![ancestor.clone()]
                        } else {
                            skip.iter().cloned().collect()
                        };
                        items.extend(more.into_iter().map(|item| (Vec::new(), item)));
                    }
                }
            } else {
                let options = vec![
                    ("ancestors", lines([ancestor.clone()])),
                    ("depth", Text::One(depth.to_string())),
                    ("skip_descendants", lines(skip)),
                ];
                let modules = [ancestor.clone()];
                let mut contract = contract(
                    &first.declaration,
                    &first.settings,
                    (Kind::Siblings, options),
                    &modules,
                );
                contract.id.clone_from(&id);
                contract.rules = rules.collect();
                by_depth.insert(depth, contract);
            }
        }
        made.extend(by_depth.into_values());
    }
    (made, refused)
}
