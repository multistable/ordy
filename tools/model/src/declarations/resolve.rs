// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the `[[units]]` of a configuration make on a head's files: the units of each match and of their layers, the structural rules of each, and the findings of the declarations, each read from section 13 of `docs/spec/rules.md`.

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::{Followed, Kind, Point};
use crate::rules::{Forbids, Form, Grain, Rule, Subject, Universe};
use crate::selector::{self, Selector};

use super::places::{Head, matched, names_any, places};
use super::read::{Declaration, Declarations};
use super::units::{Level, Units};

/// A unit that declarations make on a head: its name, the path of its
/// folder or module, and its files, in the order of their paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    /// Its name.
    pub name: String,
    /// Its path, from the codebase's top.
    pub path: String,
    /// Its files.
    pub files: Vec<String>,
}

/// What a finding of the declarations about units says (13.9).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Says {
    /// A match, a layer, a level or a path of `reads` or `publishes` names
    /// nothing: what names it.
    MatchesNothing(String),
    /// A child of an exhaustive unit, or a unit of an exhaustive match on
    /// no level: its path, or `unit:` and its name.
    NotExhaustive(String),
    /// Two units have one name.
    SameName,
}

/// A finding of the declarations about units: its line, what it is about,
/// and what it says.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Found {
    /// The line of its `[[units]]`.
    pub line: u32,
    /// The unit, by its name, or the match, by its paths.
    pub code: String,
    /// What it says.
    pub says: Says,
}

/// What declarations make on a head.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resolved {
    /// The units, in the order of their names, but those of a name that
    /// two units have.
    pub units: Vec<Unit>,
    /// The structural rules, in the order of their ids.
    pub rules: Vec<Declaration>,
    /// The structural rules of a unit whose name, or a layer's, another
    /// unit has, judged on no graph, in the order of their ids.
    pub refused: Vec<Declaration>,
    /// The findings of the declarations.
    pub found: BTreeSet<Found>,
}

/// Returns the union of the units named `names`, in order; none where
/// there is none.
fn units_of<'n>(names: impl IntoIterator<Item = &'n String>) -> Option<Selector> {
    names
        .into_iter()
        .map(|name| Selector::Unit(name.clone()))
        .reduce(Selector::union)
}

/// Returns the forbid of each member of `levels`, whose units are named
/// `names`, level by level, with the member: from its files to the
/// members above it and, where its level is no open one, to its peers,
/// avoiding every other member (13.6, 13.7).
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
            let form = Form::Forbid {
                subject: Subject {
                    set: Selector::files_of(Selector::Unit(member.clone())),
                    grain: Grain::Files,
                },
                to,
                forbids: Forbids::Reaching,
                avoiding: units_of(others),
            };
            forms.push((form, member.clone()));
        }
    }
    forms
}

/// Returns what `declarations` make on a head whose files are at `paths`
/// (13.1 to 13.10 of the rules page).
#[must_use]
pub fn resolve(declarations: &Declarations, paths: &[String]) -> Resolved {
    let head = Head {
        places: places(paths),
        paths,
    };
    let mut made: Vec<(Unit, Option<usize>)> = Vec::new();
    let mut found = BTreeSet::new();
    for (at, units) in declarations.units.iter().enumerate() {
        made.extend(matched(units, at, &head, &mut found));
    }
    let mut counted: BTreeMap<&str, usize> = BTreeMap::new();
    for (unit, _) in &made {
        *counted.entry(unit.name.as_str()).or_default() += 1;
    }
    let twice = |name: &str| counted.get(name).is_some_and(|count| *count > 1);
    let every: BTreeSet<&str> = made.iter().map(|(unit, _)| unit.name.as_str()).collect();
    let mut resolved = Resolved::default();
    for (unit, at) in &made {
        let Some((at, units)) = at.and_then(|at| Some((at, declarations.units.get(at)?))) else {
            continue;
        };
        let layered = units.layers.iter().flat_map(|level| &level.members);
        let tangled = twice(&unit.name)
            || layered
                .into_iter()
                .any(|layer| twice(&format!("{}/{layer}", unit.name)));
        if twice(&unit.name) {
            found.insert(Found {
                line: units.line,
                code: unit.name.clone(),
                says: Says::SameName,
            });
        }
        let mine: BTreeSet<&str> = made
            .iter()
            .filter(|(_, of)| *of == Some(at))
            .map(|(unit, _)| unit.name.as_str())
            .collect();
        for rule in structural(units, unit, (&mine, &every), &head, &mut found) {
            if tangled {
                resolved.refused.push(rule);
            } else {
                resolved.rules.push(rule);
            }
        }
    }
    let mut units: Vec<Unit> = made
        .iter()
        .filter(|(unit, _)| !twice(&unit.name))
        .map(|(unit, _)| unit.clone())
        .collect();
    units.sort_by(|one, other| one.name.cmp(&other.name));
    resolved.units = units;
    resolved
        .rules
        .sort_by(|one, other| one.rule.id.cmp(&other.rule.id));
    resolved
        .refused
        .sort_by(|one, other| one.rule.id.cmp(&other.rule.id));
    resolved.found = found;
    resolved
}

/// Returns the rule `id` of `form` that `units` declares, following the
/// edges up to the point and of the labels of `followed`, with the words of
/// its kind, `words`.
fn declared(
    units: &Units,
    (id, form): (String, Form),
    (point, labels): (Point, &[String]),
    words: (&Option<String>, &Option<String>),
) -> Declaration {
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    Declaration {
        rule: Rule {
            id,
            form,
            followed: Followed::naming(point, &labels),
            universe: Universe::Sources,
        },
        mode: units.mode,
        why: words.0.clone(),
        fix: words.1.clone(),
        line: Some(units.line),
    }
}

/// Returns the structural rules of `unit`, which `units` declares, beside
/// the units of its match named `mine` and every unit made, named `every`;
/// and finds what of it is not exhaustive (13.4 to 13.9).
fn structural(
    units: &Units,
    unit: &Unit,
    (mine, every): (&BTreeSet<&str>, &BTreeSet<&str>),
    head: &Head<'_>,
    found: &mut BTreeSet<Found>,
) -> Vec<Declaration> {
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
    let followed = (point, units.mechanisms.layers.as_slice());
    let words = (&units.why.layers, &units.fix.layers);
    let prefix = format!("{}/", unit.name);
    let mut rules: Vec<Declaration> = ordered(&units.layers, &names)
        .into_iter()
        .map(|(form, member)| {
            let layer = member.strip_prefix(&prefix).unwrap_or(&member);
            let id = format!("{}/layers/{layer}", unit.name);
            declared(units, (id, form), followed, words)
        })
        .collect();
    if !units.levels.is_empty() {
        rules.extend(levelled(units, unit, mine, found));
    }
    if !units.open {
        rules.extend(closure(units, unit, head));
    }
    if let Some(except) = &units.exhaustive {
        found.extend(not_exhaustive(units, unit, except, head));
    }
    rules
}

/// Returns the rule of the level of `unit`, which `units` declares beside
/// the units of its match named `mine`; and finds `unit` on no level where
/// the match is exhaustive (13.7, 13.9).
fn levelled(
    units: &Units,
    unit: &Unit,
    mine: &BTreeSet<&str>,
    found: &mut BTreeSet<Found>,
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
    let followed = (point, units.mechanisms.levels.as_slice());
    let words = (&units.why.levels, &units.fix.levels);
    let rules = ordered(&units.levels, &on_levels)
        .into_iter()
        .filter(|(_, member)| *member == unit.name)
        .map(|(form, member)| declared(units, (format!("{member}/levels"), form), followed, words))
        .collect();
    let on_a_level = on_levels
        .iter()
        .flatten()
        .any(|member| *member == unit.name);
    if units.exhaustive.is_some() && !on_a_level {
        found.insert(Found {
            line: units.line,
            code: unit.name.clone(),
            says: Says::NotExhaustive(format!("unit:{}", unit.name)),
        });
    }
    rules
}

/// Returns the two rules that close `unit`, which `units` declares: what
/// its files name outside it but what its
/// `reads` name, and what outsiders name of it but what its `publishes`
/// name, a glob of which names no module of its folder whose name opens
/// with `_`; a path that names nothing on the head is left out (13.4,
/// 13.5).
fn closure(units: &Units, unit: &Unit, head: &Head<'_>) -> Vec<Declaration> {
    let names_any = |set: &Selector| names_any(set, &head.places, head.paths);
    let read = |text: &String| selector::read(text, &unit.path).ok().filter(names_any);
    let own = Selector::Unit(unit.name.clone());
    let outside = |set: Selector, granted: &[Selector]| {
        granted
            .iter()
            .fold(set, |set, grant| Selector::difference(set, grant.clone()))
    };
    let reads: Vec<Selector> = units.reads.iter().filter_map(read).collect();
    let publishes: Vec<Selector> = units
        .publishes
        .iter()
        .filter_map(read)
        .map(|set| {
            let Selector::Paths(globs) = &set else {
                return set;
            };
            let [glob] = globs.as_slice() else {
                return set;
            };
            let (folder, last) = glob.rsplit_once('/').unwrap_or(("", glob));
            let skipped = if folder.is_empty() {
                format!("_{last}")
            } else {
                format!("{folder}/_{last}")
            };
            let underscored = selector::read(&format!("//{skipped}"), "")
                .ok()
                .filter(names_any);
            match underscored {
                Some(underscored) if last.starts_with('*') => {
                    Selector::difference(set.clone(), underscored)
                }
                Some(_) | None => set,
            }
        })
        .collect();
    let everyone = Selector::difference(Selector::Kind(Kind::Source), own.clone());
    let forbid = |subject, to| Form::Forbid {
        subject: Subject {
            set: subject,
            grain: Grain::Files,
        },
        to,
        forbids: Forbids::Naming,
        avoiding: None,
    };
    let (labels, why, fix) = (&units.mechanisms, &units.why, &units.fix);
    vec![
        declared(
            units,
            (
                format!("{}/reads", unit.name),
                forbid(
                    Selector::files_of(own.clone()),
                    outside(everyone.clone(), &reads),
                ),
            ),
            (Point::Mentioned, &labels.reads),
            (&why.reads, &fix.reads),
        ),
        declared(
            units,
            (
                format!("{}/publishes", unit.name),
                forbid(everyone, outside(own, &publishes)),
            ),
            (Point::Mentioned, &labels.publishes),
            (&why.publishes, &fix.publishes),
        ),
    ]
}

/// Returns the findings of each child of `unit`, an exhaustive unit of
/// `units`, a folder or a module one part below it, that is no layer,
/// holds none, and is not in `except` (13.9).
fn not_exhaustive(units: &Units, unit: &Unit, except: &[String], head: &Head<'_>) -> Vec<Found> {
    let prefix = format!("{}/", unit.path);
    let layers: Vec<&String> = units
        .layers
        .iter()
        .flat_map(|level| &level.members)
        .collect();
    head.places
        .keys()
        .filter_map(|path| {
            let last = path
                .strip_prefix(&prefix)
                .filter(|rest| !rest.contains('/'))?;
            let layered = layers
                .iter()
                .any(|layer| *layer == last || layer.starts_with(&format!("{last}/")));
            let excepted = except.iter().any(|path| path.trim_matches('/') == last);
            (!layered && !excepted).then(|| Found {
                line: units.line,
                code: unit.name.clone(),
                says: Says::NotExhaustive(path.clone()),
            })
        })
        .collect()
}
