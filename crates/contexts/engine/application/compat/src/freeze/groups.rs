// SPDX-License-Identifier: MIT OR Apache-2.0
//! Forbids that avoid a set read together as levels: those that share one set of elements, each one's member and set to avoid, are one group, read from what each of its members may not reach; its top level the elements that no forbid starts from, and each level below either elements that may not reach every element above them alone, or peers that may not reach those nor each other. An external package imports nothing, so no forbid starts from one, and where it stands is told by who may not reach it alone. One level of peers, beneath external packages or none, is an `independence` contract, and else the levels are the layers of a `layers` contract with no container.

use std::collections::{BTreeMap, BTreeSet};

use rules::Declaration;

use super::forbids::{Element, contract};
use super::frozen::{Contract, Kind, lines};
use super::settings::Settings;
use crate::ini::Text;
use crate::migrate::spelled;

/// An element read, with its rule and the rule's settings.
pub(super) type Held = (Element, Declaration, Settings);

/// A level read: its elements and whether they may not reach each other.
type Level = (BTreeSet<String>, bool);

/// Returns the levels of `group`, top first, whose elements are
/// `elements`, those of `external` external packages; none where its
/// forbids form none.
fn levels(
    group: &[&Held],
    elements: &BTreeSet<String>,
    external: &BTreeSet<String>,
) -> Option<Vec<Level>> {
    let mut to: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for (element, _, _) in group {
        let inside = element.to.difference(external).cloned().collect();
        if to.insert(element.member.as_str(), inside).is_some() {
            return None;
        }
    }
    let top: BTreeSet<String> = elements
        .difference(external)
        .filter(|element| !to.contains_key(element.as_str()))
        .cloned()
        .collect();
    let mut above = top.clone();
    let mut levels: Vec<Level> = Vec::new();
    if !top.is_empty() {
        levels.push((top, false));
    }
    let mut left: BTreeSet<&str> = to.keys().copied().collect();
    while !left.is_empty() {
        let below: BTreeSet<String> = left
            .iter()
            .filter(|element| to.get(**element).is_some_and(|reach| *reach == above))
            .map(|element| (*element).to_owned())
            .collect();
        let level = if below.is_empty() {
            peers(&to, &left, &above)?
        } else {
            (below, false)
        };
        for element in &level.0 {
            left.remove(element.as_str());
        }
        above.extend(level.0.iter().cloned());
        levels.push(level);
    }
    placed(levels, group, external)
}

/// Returns `levels` with each of `external` on a level of its own: above
/// the first level whose elements may not reach it, by `group`, and below
/// every level where each may; none where some of a level may, or of one
/// below a level that may not.
fn placed(
    mut levels: Vec<Level>,
    group: &[&Held],
    external: &BTreeSet<String>,
) -> Option<Vec<Level>> {
    let mut beside: Vec<(usize, &String)> = Vec::new();
    for package in external {
        let barred: BTreeSet<&String> = group
            .iter()
            .filter(|(element, _, _)| element.to.contains(package))
            .map(|(element, _, _)| &element.member)
            .collect();
        let at = levels
            .iter()
            .position(|(level, _)| level.iter().any(|element| barred.contains(element)))
            .unwrap_or(levels.len());
        let below = levels.iter().skip(at).flat_map(|(level, _)| level);
        if below.collect::<BTreeSet<_>>() != barred {
            return None;
        }
        beside.push((at, package));
    }
    beside.sort_unstable();
    for (at, package) in beside.into_iter().rev() {
        levels.insert(at, (BTreeSet::from([package.clone()]), false));
    }
    Some(levels)
}

/// Returns the level of peers among `left` below `above`: an element and
/// those beside `above` that it may not reach, each of which may not reach
/// `above` and every other of them; none where no element of `left` is so.
fn peers(
    to: &BTreeMap<&str, BTreeSet<String>>,
    left: &BTreeSet<&str>,
    above: &BTreeSet<String>,
) -> Option<Level> {
    left.iter().find_map(|first| {
        let reach = to.get(first)?;
        if !reach.is_superset(above) {
            return None;
        }
        let mut level: BTreeSet<String> = reach.difference(above).cloned().collect();
        level.insert((*first).to_owned());
        let each = level.iter().all(|peer| {
            let mut wanted: BTreeSet<String> = above.clone();
            wanted.extend(level.iter().filter(|other| *other != peer).cloned());
            left.contains(peer.as_str())
                && to.get(peer.as_str()).is_some_and(|held| *held == wanted)
        });
        (each && level.len() > 1).then_some((level, true))
    })
}

/// Returns the id that the forbids of `group` share: each's id, as its file
/// writes it, without its element, `-<element>`, where each has one and
/// they agree; else the first's.
fn base(group: &[&Held]) -> String {
    let bases: BTreeSet<String> = group
        .iter()
        .map(|(element, _, _)| {
            let id = element.id.rsplit('/').next().unwrap_or(&element.id);
            let suffix = format!("-{}", spelled(&element.member));
            id.strip_suffix(&suffix).unwrap_or(id).to_owned()
        })
        .collect();
    match (bases.len(), group.first()) {
        (1, _) => bases.into_iter().next().unwrap_or_default(),
        (_, Some((element, _, _))) => element
            .id
            .rsplit('/')
            .next()
            .unwrap_or(&element.id)
            .to_owned(),
        (_, None) => String::new(),
    }
}

/// Returns the contracts of the elements `held`, each group one; with the
/// rules of a group that forms no levels, each with why.
pub(super) fn contracts(held: &[Held]) -> (Vec<Contract>, Vec<(Declaration, String)>) {
    let mut grouped: BTreeMap<(BTreeSet<String>, String), Vec<&Held>> = BTreeMap::new();
    for one in held {
        let key = (one.0.elements.clone(), format!("{:?}", one.2.point));
        grouped.entry(key).or_default().push(one);
    }
    let mut made = Vec::new();
    let mut refused = Vec::new();
    for ((elements, _), group) in grouped {
        let external: BTreeSet<String> = group
            .iter()
            .flat_map(|(element, _, _)| element.external.iter().cloned())
            .collect();
        let Some(levels) = levels(&group, &elements, &external) else {
            let why = "It avoids a set, and its group of forbids forms no levels of a `layers` contract nor the modules of an `independence` one.";
            refused.extend(
                group
                    .iter()
                    .map(|(_, declaration, _)| (declaration.clone(), why.to_owned())),
            );
            continue;
        };
        let Some((_, first, settings)) = group.first() else {
            continue;
        };
        let outside = |(level, _): &Level| level.is_subset(&external);
        let options = if let [above @ .., (_, true)] = levels.as_slice()
            && above.iter().all(outside)
        {
            (
                Kind::Independence,
                vec![("modules", lines(elements.iter().cloned()))],
            )
        } else {
            let layers = levels.iter().map(|(level, independent)| {
                let names: Vec<&str> = level.iter().map(String::as_str).collect();
                names.join(if *independent { " | " } else { " : " })
            });
            (Kind::Layers, vec![("layers", lines(layers))])
        };
        let mut contract = contract(first, settings, options, elements.difference(&external));
        contract.external = external;
        contract.id = base(&group);
        contract.rules = group
            .iter()
            .map(|(element, _, _)| element.id.clone())
            .collect();
        made.push(contract);
    }
    (made, refused)
}

/// Returns the one module that the `protected` contract `contract`
/// protects, where it protects one.
fn one_protected(contract: &Contract) -> Option<&str> {
    match items(contract, "protected_modules")?.as_slice() {
        [(_, one)] => Some(one.as_str()),
        _ => None,
    }
}

/// Returns the items of the list `key` of `contract`.
fn items<'c>(contract: &'c Contract, key: &str) -> Option<&'c Vec<(Vec<String>, String)>> {
    contract
        .options
        .iter()
        .find_map(|(held, value)| match value {
            Text::Lines(items) if *held == key => Some(items),
            Text::Lines(_) | Text::One(_) => None,
        })
}

/// Adds to the list `key` of `contract` each of `more` that it does not
/// hold.
fn extend(contract: &mut Contract, key: &str, more: &[(Vec<String>, String)]) {
    for (held, value) in &mut contract.options {
        if let Text::Lines(items) = value
            && *held == key
        {
            for item in more {
                if !items.iter().any(|(_, text)| *text == item.1) {
                    items.push(item.clone());
                }
            }
        }
    }
}

/// Returns the allowed importers of `contract`, a `protected` contract of
/// the one module `module`, by their texts: none where it allows that
/// module alone, as it is written where nothing else may name it.
fn allowing(contract: &Contract, module: &str) -> BTreeSet<String> {
    items(contract, "allowed_importers")
        .into_iter()
        .flatten()
        .map(|(_, text)| text.clone())
        .filter(|text| text != module)
        .collect()
}

/// Returns `contracts` with the `protected` contracts of one module each,
/// whose ids are one id and their modules, `<id>-<module>`, and whose
/// points, roots, words and `as_packages` are alike, made one contract
/// under that id that protects each of their modules and allows each of
/// their importers: as import-linter reads a contract of several modules,
/// which its allowed importers alone may name. They are made one only where
/// each allows every importer that the others do, or its own module, so
/// that the one contract lets no import through that a rule refuses; else
/// each stays apart.
pub(super) fn protected(contracts: Vec<Contract>) -> Vec<Contract> {
    let mut made: Vec<Contract> = Vec::new();
    let mut groups: Vec<(String, Vec<(String, Contract)>)> = Vec::new();
    for contract in contracts {
        let module = one_protected(&contract)
            .filter(|_| contract.kind == Kind::Protected)
            .map(str::to_owned);
        let base = module.as_ref().and_then(|module| {
            contract
                .id
                .strip_suffix(&format!("-{}", spelled(module)))
                .map(str::to_owned)
        });
        let (Some(module), Some(base)) = (module, base) else {
            made.push(contract);
            continue;
        };
        let scope = |held: &Contract| -> Vec<(&'static str, Text)> {
            held.options
                .iter()
                .filter(|(key, _)| *key == "as_packages")
                .cloned()
                .collect()
        };
        let alike = groups.iter_mut().find(|(id, members)| {
            members.first().is_some_and(|(_, held)| {
                *id == base
                    && scope(held) == scope(&contract)
                    && (held.point, &held.roots, &held.words)
                        == (contract.point, &contract.roots, &contract.words)
            })
        });
        match alike {
            Some((_, members)) => members.push((module, contract)),
            None => groups.push((base, vec![(module, contract)])),
        }
    }
    for (base, members) in groups {
        made.extend(joined(base, members));
    }
    made
}

/// Returns the `protected` contracts `members`, each of one module, made
/// one under the id `base` where that lets no import through that one of
/// them refuses, and else each apart.
fn joined(base: String, members: Vec<(String, Contract)>) -> Vec<Contract> {
    let allowed: Vec<BTreeSet<String>> = members
        .iter()
        .map(|(module, contract)| allowing(contract, module))
        .collect();
    let every: BTreeSet<String> = allowed.iter().flatten().cloned().collect();
    let exact = members
        .iter()
        .zip(&allowed)
        .all(|((module, _), own)| every.difference(own).all(|importer| importer == module));
    if let [(_, _)] = members.as_slice() {
        return members
            .into_iter()
            .map(|(_, mut contract)| {
                contract.id.clone_from(&base);
                contract
            })
            .collect();
    }
    if every.is_empty() || !exact {
        return members.into_iter().map(|(_, contract)| contract).collect();
    }
    let mut members = members.into_iter().map(|(_, contract)| contract);
    let Some(mut held) = members.next() else {
        return Vec::new();
    };
    held.id = base;
    for (key, value) in &mut held.options {
        if *key == "allowed_importers" {
            *value = lines(every.iter().cloned());
        }
    }
    for mut contract in members {
        let more = items(&contract, "protected_modules")
            .cloned()
            .unwrap_or_default();
        extend(&mut held, "protected_modules", &more);
        held.rules.append(&mut contract.rules);
        held.external.append(&mut contract.external);
    }
    vec![held]
}

/// Returns the `layers` contracts of `units`, those whose layers,
/// exhaustiveness, points, words and settings are alike made one contract
/// whose containers are each of theirs, and whose exhaustive set leaves out
/// what each of theirs does: as a contract of several containers is
/// written, one `[[units]]` for each container.
pub(super) fn containers(units: Vec<(Contract, Settings)>) -> Vec<(Contract, Settings)> {
    let mut made: Vec<(Contract, Settings)> = Vec::new();
    for (mut contract, settings) in units {
        let options = |held: &Contract| -> Vec<(&'static str, Text)> {
            held.options
                .iter()
                .filter(|(key, _)| !matches!(*key, "containers" | "exhaustive_ignores"))
                .cloned()
                .collect()
        };
        let alike = made.iter_mut().find(|(held, kept)| {
            options(held) == options(&contract)
                && *kept == settings
                && (held.point, &held.words) == (contract.point, &contract.words)
        });
        match alike {
            Some((held, _)) => {
                for key in ["containers", "exhaustive_ignores"] {
                    let more = items(&contract, key).cloned().unwrap_or_default();
                    extend(held, key, &more);
                }
                held.rules.append(&mut contract.rules);
                held.units.append(&mut contract.units);
                held.roots.append(&mut contract.roots);
            }
            None => made.push((contract, settings)),
        }
    }
    made
}
