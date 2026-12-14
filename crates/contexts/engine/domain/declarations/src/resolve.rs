// SPDX-License-Identifier: MIT OR Apache-2.0
//! Declarations read on a head's files: the units that each match makes, with their layers, the structural rules of each, and the findings of the declarations that the units raise (section 13 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Followed, Point, Selector};
use rules::{Declaration, Forbids, Form, Grain, Place, Rule, Subject, Universe};

use crate::places::{Unmatched, candidates, children, matched, names_any, units_of_match};
use crate::read::Declarations;
use crate::units::{Level, Units};

/// A unit that declarations make on a head: its name, its path, and its
/// files, by their places among the head's paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    /// Its name.
    pub name: String,
    /// The path of its folder or module, from the codebase's top.
    pub path: String,
    /// Its files, by their places among the paths given, in their order.
    pub files: Vec<usize>,
}

/// What a finding of the declarations about units says (13.9 of
/// `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Says {
    /// A match, a layer or a level names nothing on the head: the pattern,
    /// in its canonical form.
    MatchesNothing(String),
    /// A child of an exhaustive unit that is no layer and holds none, or a
    /// unit of an exhaustive match on no level: its path, or `unit:` and its
    /// name.
    NotExhaustive(String),
    /// Two units of one name.
    SameName,
}

/// A finding of the declarations about units: what it is about, by a
/// unit's name, what it says, and where it is declared.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Found {
    /// Where it is declared.
    pub place: Place,
    /// The unit, by its name; or the match, by its path.
    pub code: String,
    /// What it says.
    pub says: Says,
}

/// What declarations make on a head.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resolved {
    /// The units, in the order of their names: none of a name that two
    /// hold.
    pub units: Vec<Unit>,
    /// The structural rules of the units, in the order of their ids.
    pub rules: Vec<Declaration>,
    /// The structural rules judged on no graph, with why: those of a unit
    /// whose name another unit has.
    pub refused: Vec<(Declaration, String)>,
    /// The findings of the declarations, in the order of their places.
    pub found: Vec<Found>,
}

/// Why a rule of a unit whose name another unit has is judged on no graph.
const SAME_NAME: &str = "Two units have this rule's unit's name, so the rule names no one unit. Give each unit a name of its own with `name`.";

/// Returns what `declarations` make on a head whose files are at `paths`,
/// given in the order of their paths (13.2 to 13.8 of `docs/spec/rules.md`).
#[must_use]
pub fn resolve(declarations: &Declarations, paths: &[&str]) -> Resolved {
    let places = candidates(paths);
    let mut made: Vec<(Unit, usize)> = Vec::new();
    let mut found: Vec<Found> = Vec::new();
    for (at, units) in declarations.units.iter().enumerate() {
        let matched = matched(units, &places, &mut found);
        let (names, held) = units_of_match(units, (at, &matched), &places, &mut made);
        let unmatched = Unmatched {
            matched: &matched,
            names: &names,
            held: &held,
        };
        found.extend(unmatched.found(units, &places, paths));
    }
    let mut counted: BTreeMap<&str, usize> = BTreeMap::new();
    for (unit, _) in &made {
        *counted.entry(&unit.name).or_default() += 1;
    }
    let twice: BTreeSet<String> = counted
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(name, _)| name.to_owned())
        .collect();
    let every: BTreeSet<&str> = made.iter().map(|(unit, _)| unit.name.as_str()).collect();
    let mut by_declaration: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
    for (unit, at) in &made {
        by_declaration.entry(*at).or_default().insert(&unit.name);
    }
    let mut resolved = Resolved::default();
    for (unit, at) in &made {
        let Some(units) = declarations.units.get(*at) else {
            continue;
        };
        let layers = units.layers.iter().flat_map(|level| &level.members);
        let mut layered = layers.map(|layer| format!("{}/{layer}", unit.name));
        let tangled = twice.contains(&unit.name) || layered.any(|name| twice.contains(&name));
        if twice.contains(&unit.name) {
            found.push(Found {
                place: units.place.clone(),
                code: unit.name.clone(),
                says: Says::SameName,
            });
        }
        let mine = by_declaration.get(at).cloned().unwrap_or_default();
        let named = (&mine, &every);
        for rule in structural(units, unit, named, (&places, paths), &mut found) {
            if tangled {
                resolved.refused.push((rule, SAME_NAME.to_owned()));
            } else {
                resolved.rules.push(rule);
            }
        }
    }
    let mut units: Vec<Unit> = made
        .into_iter()
        .map(|(unit, _)| unit)
        .filter(|unit| !twice.contains(&unit.name))
        .collect();
    units.sort_by(|one, other| one.name.cmp(&other.name));
    resolved.units = units;
    resolved
        .rules
        .sort_by(|one, other| one.rule.id.cmp(&other.rule.id));
    resolved
        .refused
        .sort_by(|one, other| one.0.rule.id.cmp(&other.0.rule.id));
    found.sort();
    found.dedup();
    resolved.found = found;
    resolved
}

/// Returns the selector that `text` writes, from the folder at `home`.
fn read(text: &str, home: &str) -> Option<Selector> {
    Selector::read(text, home).ok()
}

/// Returns the union of the units named `names`; none where there is none.
fn units_of<'n>(names: impl IntoIterator<Item = &'n String>) -> Option<Selector> {
    names
        .into_iter()
        .filter_map(|name| read(&format!("unit:{name}"), ""))
        .reduce(Selector::or)
}

/// Returns the files of the unit named `name`: the subject of a
/// structural rule, judged file by file, as a layers contract is read.
fn files_of(name: &str) -> Option<Selector> {
    read(&format!("files(unit:{name})"), "")
}

/// Returns the structural rules of `unit`, which `units` declares, beside
/// the units `made`; and finds what of its layers and levels is not
/// exhaustive or matches nothing.
fn structural(
    units: &Units,
    unit: &Unit,
    (mine, every): (&BTreeSet<&str>, &BTreeSet<&str>),
    (places, paths): (&BTreeMap<String, Vec<usize>>, &[&str]),
    found: &mut Vec<Found>,
) -> Vec<Declaration> {
    let declared = |id: String,
                    form: Form,
                    followed: Followed,
                    (why, fix): (&Option<String>, &Option<String>)| {
        Declaration {
            rule: Rule {
                id,
                form,
                followed,
                universe: Universe::Sources,
            },
            mode: units.mode,
            why: why.clone(),
            fix: fix.clone(),
            place: Some(units.place.clone()),
        }
    };
    let mut rules = Vec::new();
    let names: Vec<Vec<String>> = units
        .layers
        .iter()
        .map(|level| {
            let layers = level.members.iter();
            let layers = layers.map(|layer| format!("{}/{layer}", unit.name));
            layers
                .filter(|layer| every.contains(layer.as_str()))
                .collect()
        })
        .collect();
    let point = units.when_layers.unwrap_or(Point::Loaded);
    let point = Followed::naming(point, &units.mechanisms.layers);
    let prefix = format!("{}/", unit.name);
    for (form, member) in ordered(&units.layers, &names) {
        let layer = member.strip_prefix(&prefix).unwrap_or(&member);
        let id = format!("{}/layers/{layer}", unit.name);
        rules.push(declared(
            id,
            form,
            point.clone(),
            (&units.why.layers, &units.fix.layers),
        ));
    }
    if !units.levels.is_empty() {
        rules.extend(levelled(units, unit, mine, found, &declared));
    }
    if !units.open {
        let names_any = |selector: &Selector| names_any(selector, places, paths);
        rules.extend(closure(units, unit, &names_any, &declared));
    }
    if let Some(except) = &units.exhaustive {
        found.extend(not_exhaustive(units, unit, except, places));
    }
    rules
}

/// Returns the rule of `unit`'s level, which `units` declares beside the
/// units of its match named `mine`, made by `declared`; and finds `unit`
/// on no level where the match is exhaustive (13.7, 13.9 of
/// `docs/spec/rules.md`).
fn levelled(
    units: &Units,
    unit: &Unit,
    mine: &BTreeSet<&str>,
    found: &mut Vec<Found>,
    declared: &impl Fn(String, Form, Followed, (&Option<String>, &Option<String>)) -> Declaration,
) -> Vec<Declaration> {
    let on_levels: Vec<Vec<String>> = units
        .levels
        .iter()
        .map(|level| {
            let members = level.members.iter();
            members
                .filter(|member| mine.contains(member.as_str()))
                .cloned()
                .collect()
        })
        .collect();
    let point = units.when_levels.unwrap_or(Point::Loaded);
    let point = Followed::naming(point, &units.mechanisms.levels);
    let words = (&units.why.levels, &units.fix.levels);
    let rules = ordered(&units.levels, &on_levels)
        .into_iter()
        .filter(|(_, id)| *id == unit.name)
        .map(|(form, id)| declared(format!("{id}/levels"), form, point.clone(), words))
        .collect();
    let on_a_level = on_levels
        .iter()
        .flatten()
        .any(|member| *member == unit.name);
    if units.exhaustive.is_some() && !on_a_level {
        found.push(Found {
            place: units.place.clone(),
            code: unit.name.clone(),
            says: Says::NotExhaustive(format!("unit:{}", unit.name)),
        });
    }
    rules
}

/// Returns the findings of each child of `unit`, an exhaustive unit of
/// `units`, that is no layer, holds none, and is not in `except` (13.9 of
/// `docs/spec/rules.md`).
fn not_exhaustive(
    units: &Units,
    unit: &Unit,
    except: &[String],
    places: &BTreeMap<String, Vec<usize>>,
) -> Vec<Found> {
    let mut found = Vec::new();
    for child in children(&unit.path, places) {
        let last = child.rsplit('/').next().unwrap_or(&child);
        let layered = layers(&units.layers)
            .any(|layer| layer == last || layer.starts_with(&format!("{last}/")));
        let excepted = except.iter().any(|path| path.trim_matches('/') == last);
        if !layered && !excepted {
            found.push(Found {
                place: units.place.clone(),
                code: unit.name.clone(),
                says: Says::NotExhaustive(child.clone()),
            });
        }
    }
    found
}

/// Returns the paths of `levels`' members inside their unit, level by
/// level, top first.
fn layers(levels: &[Level]) -> impl Iterator<Item = &str> {
    levels
        .iter()
        .flat_map(|level| level.members.iter().map(String::as_str))
}

/// Returns the forbid of each member of `levels`, whose members' units are
/// named `names`, level by level, top first, with the member's name: from
/// the member to the members of every level above it and, where its level
/// is not open, to its peers, avoiding every other member, judging what it
/// loads (13.6, 13.7 of `docs/spec/rules.md`).
fn ordered(levels: &[Level], names: &[Vec<String>]) -> Vec<(Form, String)> {
    let mut forms = Vec::new();
    for (at, (level, members)) in levels.iter().zip(names).enumerate() {
        for member in members {
            let above = names.iter().take(at).flatten();
            let peers = members.iter().filter(|peer| *peer != member && !level.open);
            let Some(to) = units_of(above.chain(peers)) else {
                continue;
            };
            let others = names.iter().flatten().filter(|other| *other != member);
            let (Some(subject), avoiding) = (files_of(member), units_of(others)) else {
                continue;
            };
            let form = Form::Forbid {
                subject: Subject {
                    set: subject,
                    grain: Grain::Files,
                },
                to,
                forbids: Forbids::Reaching,
                avoiding,
            };
            forms.push((form, member.clone()));
        }
    }
    forms
}

/// Returns the two rules that close `unit`, which `units` declares: what
/// it names outside it, but what its `reads` name, and what outsiders name
/// of it, but what its `publishes` name, a glob of which names no path
/// whose last part opens with `_` (13.4, 13.5 of `docs/spec/rules.md`).
fn closure(
    units: &Units,
    unit: &Unit,
    names_any: &impl Fn(&Selector) -> bool,
    declared: &impl Fn(String, Form, Followed, (&Option<String>, &Option<String>)) -> Declaration,
) -> Vec<Declaration> {
    let Some(own) = units_of([&unit.name]) else {
        return Vec::new();
    };
    let Some(sources) = read("kind:source", "") else {
        return Vec::new();
    };
    let outside = |set: Selector, granted: &[Selector]| {
        let text = granted.iter().fold(format!("({set})"), |text, grant| {
            text + " except (" + &grant.to_string() + ")"
        });
        read(&text, "")
    };
    let reads: Vec<Selector> = units
        .reads
        .iter()
        .filter_map(|text| read(text, &unit.path))
        .filter(names_any)
        .collect();
    let publishes: Vec<Selector> = units
        .publishes
        .iter()
        .filter_map(|text| read(text, &unit.path))
        .filter(names_any)
        .map(|selector| {
            let skipped = selector.glob().and_then(|glob| {
                let (folder, last) = glob.rsplit_once('/').unwrap_or(("", glob));
                let skipped = if folder.is_empty() {
                    format!("_{last}")
                } else {
                    format!("{folder}/_{last}")
                };
                let underscored = read(&format!("//{skipped}"), "").filter(names_any)?;
                last.starts_with('*')
                    .then(|| read(&format!("({selector}) except ({underscored})"), ""))
                    .flatten()
            });
            skipped.unwrap_or(selector)
        })
        .collect();
    let everyone = outside(sources, std::slice::from_ref(&own));
    let mut rules = Vec::new();
    if let Some(to) = everyone
        .as_ref()
        .and_then(|everyone| outside(everyone.clone(), &reads))
    {
        let form = Form::Forbid {
            subject: Subject {
                set: files_of(&unit.name).unwrap_or_else(|| own.clone()),
                grain: Grain::Files,
            },
            to,
            forbids: Forbids::Naming,
            avoiding: None,
        };
        rules.push(declared(
            format!("{}/reads", unit.name),
            form,
            Followed::naming(Point::Mentioned, &units.mechanisms.reads),
            (&units.why.reads, &units.fix.reads),
        ));
    }
    if let (Some(from), Some(to)) = (everyone, outside(own, &publishes)) {
        let form = Form::Forbid {
            subject: Subject {
                set: from,
                grain: Grain::Files,
            },
            to,
            forbids: Forbids::Naming,
            avoiding: None,
        };
        rules.push(declared(
            format!("{}/publishes", unit.name),
            form,
            Followed::naming(Point::Mentioned, &units.mechanisms.publishes),
            (&units.why.publishes, &units.fix.publishes),
        ));
    }
    rules
}
