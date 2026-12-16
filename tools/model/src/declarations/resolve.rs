// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the `[[units]]` of a configuration make on a head's files: the units of each match and of their layers, the structural rules of each, and the findings of the declarations, each read from section 13 of `docs/spec/rules.md`.

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::{Followed, Point};
use crate::rules::{Forbids, Form, Grain, Rule, Subject, Universe};
use crate::selector::Selector;

use super::closure::closure;
use super::local::{beside, unplaced};
use super::places::{Head, echoed_child, matched, matched_code, places, unmatched, written_unit};
use super::read::{Declaration, Declarations};
use super::templates::{Template, of_template};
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
    SameName(String),
    /// A local file in a folder that is no unit: the folder (15.1).
    NotAUnit(String),
    /// A local file's text of `publishes`, or `path`, that names no file of
    /// its unit, or none for a rule: and the unit's name (15.4, 15.5).
    Outside(Option<String>, String),
    /// More exceptions of a unit's rule than its template's limit: the
    /// limit, the template, what it limits and the line where it declares
    /// that (16.3).
    OverLimit(u64, String, String, u32),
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

/// An entry of a `[[units]]` that grants, as written: of its `reads`, of
/// its `publishes`, or the path of an entry of `publishes` with a `to`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grants {
    /// A text of `reads`.
    Reads(String),
    /// A text of `publishes`.
    Publishes(String),
    /// The path of an entry of `publishes` with a `to`.
    PublishesTo(String),
}

/// A grant that a `[[units]]` makes for one of its units: its entry, the
/// closure rule that it takes pairs out of, and those pairs, each a source
/// file of `from` that may name a source file of `to` (13.12, 13.13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Granted {
    /// The line of its `[[units]]`, or, of a template's entry, of the
    /// template's name.
    pub line: u32,
    /// The entry's text in its canonical form, read from the match.
    pub echoed: String,
    /// The entry.
    pub entry: Grants,
    /// The unit, by its name.
    pub unit: String,
    /// The id of the rule that it takes pairs out of.
    pub rule: String,
    /// The files that may name.
    pub from: Selector,
    /// The files that they may name.
    pub to: Selector,
}

impl Grants {
    /// Returns the entry's text, as written.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Reads(text) | Self::Publishes(text) | Self::PublishesTo(text) => text,
        }
    }
}

/// What declarations make on a head.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resolved {
    /// The units, in the order of their names, but those of a name that
    /// two units have.
    pub units: Vec<Unit>,
    /// The structural rules, in the order of their ids.
    pub rules: Vec<Declaration>,
    /// The rules of a unit whose name, or a layer's, another unit has,
    /// judged on no graph, each with the unit's name, in the order of their
    /// ids and units.
    pub refused: Vec<(Declaration, String)>,
    /// The findings of the declarations.
    pub found: BTreeSet<Found>,
    /// The grants of the units whose rules are judged, by their lines,
    /// entries and units.
    pub grants: Vec<Granted>,
    /// The rules that local files declare, made for their units, but those
    /// of a unit whose name another has, in the order of their ids.
    pub declared: Vec<Declaration>,
    /// Each local file, in the order of their paths: its path, the units
    /// whose folder holds it, the ids of its rules and how many grants it
    /// states.
    pub locals: Vec<Placed>,
    /// Each exception and accept, set aside, in the order of their files
    /// and lines (section 16).
    pub asides: Vec<super::aside::SetAside>,
}

/// A local file as a head places it: its path, the units whose folder
/// holds it, the ids of its rules and how many grants it states.
pub type Placed = (String, Vec<String>, Vec<String>, usize);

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
                granted: Vec::new(),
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
    let counted = counted(&made);
    let twice = |name: &str| counted.get(name).is_some_and(|count| *count > 1);
    let every: BTreeSet<&str> = made.iter().map(|(unit, _)| unit.name.as_str()).collect();
    for (at, units) in declarations.units.iter().enumerate() {
        let homes: Vec<&String> = made
            .iter()
            .filter(|(_, of)| *of == Some(at))
            .map(|(unit, _)| &unit.path)
            .collect();
        found.extend(unmatched(units, &homes, &head, &every));
    }
    for template in &declarations.templates {
        found.extend(of_template(template, declarations, (&made, &head), &every));
    }
    let mut resolved = Resolved::default();
    let mut homes_of = super::aside::Homes::new();
    for (unit, at) in &made {
        let declared_units = at.and_then(|at| declarations.units.get(at));
        let layered = declared_units.into_iter();
        let mut layered =
            layered.flat_map(|units| units.layers.iter().flat_map(|level| &level.members));
        let named_twice =
            twice(&unit.name) || layered.any(|layer| twice(&format!("{}/{layer}", unit.name)));
        let local = declarations
            .locals
            .iter()
            .find(|held| held.folder == unit.path);
        let added = local.map(|local| beside(declared_units, unit, local, (&head, &every)));
        let raised = (&mut resolved, &mut found);
        let merged = added_to(raised, (local, added), (unit, named_twice));
        let Some(at) = *at else {
            continue;
        };
        let Some(units) = merged.as_ref().or(declared_units) else {
            continue;
        };
        if twice(&unit.name) {
            found.insert(Found {
                line: units.line,
                code: matched_code(units),
                says: Says::SameName(written_unit(&unit.name)),
            });
        }
        let of_at = made.iter().filter(|(_, of)| *of == Some(at));
        let mine: BTreeSet<&str> = of_at.map(|(unit, _)| unit.name.as_str()).collect();
        let mut grants = Vec::new();
        let raised = (&mut found, &mut grants);
        let mut rules = structural(units, unit, (&mine, &every), &head, raised);
        let given = given(declarations, units, unit);
        super::aside::homed(&mut homes_of, declarations, (units, unit), (&rules, &given));
        rules.extend(given);
        if named_twice {
            resolved
                .refused
                .extend(rules.into_iter().map(|rule| (rule, unit.name.clone())));
        } else {
            resolved.rules.extend(rules);
            resolved.grants.extend(grants);
        }
    }
    let homes: Vec<&str> = made.iter().map(|(unit, _)| unit.path.as_str()).collect();
    unplaced(declarations, &homes, (&mut resolved.locals, &mut found));
    super::aside::placed(declarations, (homes_of, &made), (&mut resolved, &mut found));
    resolved.units = made
        .iter()
        .filter(|(unit, _)| !twice(&unit.name))
        .map(|(unit, _)| unit.clone())
        .collect();
    resolved.found = found;
    settled(resolved)
}

/// Returns how many units of `made` have each name.
fn counted(made: &[(Unit, Option<usize>)]) -> BTreeMap<&str, usize> {
    let mut counted: BTreeMap<&str, usize> = BTreeMap::new();
    for (unit, _) in made {
        *counted.entry(unit.name.as_str()).or_default() += 1;
    }
    counted
}

/// Adds to `resolved` and `found` what `local`, the local file of `unit`,
/// adds to it, `added`: its rules, judged on no graph where the unit's
/// name, or a layer's, another unit has, as `twice` says; its findings; and
/// the file with its unit, rules and grants. Returns the unit's declaration
/// with the file's grants, where the unit has one.
fn added_to(
    (resolved, found): (&mut Resolved, &mut BTreeSet<Found>),
    (local, added): (Option<&super::local::Local>, Option<super::local::Added>),
    (unit, twice): (&Unit, bool),
) -> Option<Units> {
    let (merged, rules, told) = added.unwrap_or_default();
    found.extend(told);
    if let Some(local) = local {
        let ids = rules.iter().map(|rule| rule.rule.id.clone()).collect();
        let grants = local.reads.len() + local.publishes.len() + local.publishes_to.len();
        let named = vec![unit.name.clone()];
        resolved
            .locals
            .push((local.file.clone(), named, ids, grants));
    }
    for rule in rules {
        if twice {
            resolved.refused.push((rule, unit.name.clone()));
        } else {
            resolved.declared.push(rule);
        }
    }
    merged
}

/// Returns `resolved` with its units in the order of their names, its rules
/// in the order of their ids, those judged on no graph in the order of
/// their ids and units, and its grants in that of their lines, entries and
/// units.
fn settled(mut resolved: Resolved) -> Resolved {
    resolved
        .units
        .sort_by(|one, other| one.name.cmp(&other.name));
    resolved
        .rules
        .sort_by(|one, other| one.rule.id.cmp(&other.rule.id));
    resolved
        .refused
        .sort_by(|one, other| (&one.0.rule.id, &one.1).cmp(&(&other.0.rule.id, &other.1)));
    resolved.grants.sort_by(|one, other| {
        let key = |grant: &Granted| (grant.line, grant.entry.clone(), grant.unit.clone());
        key(one).cmp(&key(other))
    });
    resolved
        .declared
        .sort_by(|one, other| one.rule.id.cmp(&other.rule.id));
    resolved.locals.sort();
    resolved.locals.dedup_by(|later, first| {
        let same = later.0 == first.0;
        if same {
            first.1.append(&mut later.1);
            first.2.append(&mut later.2);
            first.2.sort();
        }
        same
    });
    resolved
}

/// Returns the rules that the template of `units`, of `declarations`, gives
/// `unit` (14.4).
fn given(declarations: &Declarations, units: &Units, unit: &Unit) -> Vec<Declaration> {
    let template = units.inherited.as_ref().and_then(|inherited| {
        let named = |template: &&Template| template.name == inherited.name;
        declarations.templates.iter().find(named)
    });
    let given = template.into_iter().flat_map(|template| &template.given);
    given
        .filter_map(|given| given.made(&unit.name, &unit.path))
        .collect()
}

/// Returns the rule `id` of `form` that `units` declares, following the
/// edges up to the point and of the labels of `followed`, with the words of
/// its kind, `words`.
pub(super) fn declared(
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
        file: None,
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
    (found, grants): (&mut BTreeSet<Found>, &mut Vec<Granted>),
) -> Vec<Declaration> {
    let names: Vec<Vec<String>> = units
        .layers
        .iter()
        .map(|level| {
            let present = level
                .members
                .iter()
                .filter(|layer| head.places.contains_key(&format!("{}/{layer}", unit.path)));
            present
                .map(|layer| format!("{}/{layer}", unit.name))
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
        let (closed, granted) = closure(units, unit, head, every);
        rules.extend(closed);
        grants.extend(granted);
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
        .map(|(form, member)| Declaration {
            mode: units
                .inherited
                .as_ref()
                .map_or(units.mode, |held| held.mode),
            ..declared(units, (format!("{member}/levels"), form), followed, words)
        })
        .collect();
    let on_a_level = on_levels
        .iter()
        .flatten()
        .any(|member| *member == unit.name);
    if units.exhaustive.is_some() && !on_a_level {
        found.insert(Found {
            line: units.line,
            code: matched_code(units),
            says: Says::NotExhaustive(written_unit(&unit.name)),
        });
    }
    rules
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
                code: matched_code(units),
                says: Says::NotExhaustive(echoed_child(path, head.paths)),
            })
        })
        .collect()
}
