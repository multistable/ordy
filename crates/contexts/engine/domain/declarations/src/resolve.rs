// SPDX-License-Identifier: MIT OR Apache-2.0
//! Declarations read on a head's files: the units that each match makes, with their layers, the structural rules of each, and the findings of the declarations that the units raise (section 13 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Followed, Point, Selector};
use rules::{Declaration, Forbids, Form, Grain, Rule, Subject, Universe};

use crate::aside::{Homes, homed, placed};
use crate::closure::closure;
pub use crate::findings::{Emptied, Found, Of, Says};
use crate::local::{Local, Within, added, unplaced};
use crate::places::{
    Unmatched, candidates, children, echoed_child, matched, names_any, units_of_match,
};
use crate::read::Declarations;
use crate::templates::{Instances, instances, of_template, record};
use crate::units::{Level, Units};

pub use crate::resolved::{Attached, Granted, Grants, Refused, Resolved, Unit};

/// Why a rule of a unit whose name another unit has is judged on no graph.
pub(crate) const SAME_NAME: &str = "Two units have this rule's unit's name, so the rule names no one unit. Give each unit a name of its own: with the `name` of its `[[units]]`, or, where no `*` of a `match` tells two of its paths apart, with a `[[units]]` for each.";

/// Returns what `declarations` make on a head whose files are at `paths`,
/// given in the order of their paths (13.2 to 13.8 of `docs/spec/rules.md`).
#[must_use]
pub fn resolve(declarations: &Declarations, paths: &[&str]) -> Resolved {
    let places = candidates(paths);
    let mut sorted = paths.to_vec();
    sorted.sort_unstable();
    let mut made: Vec<(Unit, usize)> = Vec::new();
    let mut found: Vec<Found> = Vec::new();
    let tables = tables(declarations, &places, (&mut made, &mut found));
    let twice = named_twice(&made);
    let every: BTreeSet<&str> = made.iter().map(|(unit, _)| unit.name.as_str()).collect();
    for (units, matched, names, held, children) in &tables {
        let unmatched = Unmatched {
            matched,
            names,
            held,
            children,
        };
        found.extend(unmatched.found(units, &sorted, &every));
    }
    for template in &declarations.templates {
        found.extend(of_template(template, &tables, (&sorted, &every)));
    }
    let mut by_declaration: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
    for (unit, at) in &made {
        by_declaration.entry(*at).or_default().insert(&unit.name);
    }
    let none = BTreeSet::new();
    let mut resolved = Resolved::default();
    let mut homes = Homes::new();
    let locals = declarations
        .locals
        .iter()
        .map(|local| (local.folder.as_str(), local));
    let locals: BTreeMap<&str, &Local> = locals.collect();
    for (unit, at) in &made {
        let declared = declarations.units.get(*at);
        let tangled = tangled(declared, &unit.name, &twice);
        let local = locals.get(unit.path.as_str()).copied();
        let weighed = ((sorted.as_slice(), paths, &every), tangled);
        let merged = added(
            unit,
            (declared, local),
            weighed,
            (&mut resolved, &mut found),
        );
        let Some(units) = merged.as_ref().or(declared) else {
            continue;
        };
        if twice.contains(&unit.name) {
            let unit = Selector::written_unit(&unit.name);
            found.push(Found::of(units, Says::SameName(unit)));
        }
        let mine = by_declaration.get(at).unwrap_or(&none);
        let named = (mine, &every);
        let mut grants = Vec::new();
        let raised = (&mut found, &mut grants);
        let mut rules = structural(units, unit, named, (&places, &sorted), raised);
        let (given, within) = given_to(declarations, (units, unit), &mut resolved.given);
        homed(&mut homes, declarations, (units, unit), (&rules, &given));
        rules.extend(given);
        kept(&mut resolved, (unit, tangled), (rules, within, grants));
    }
    let folders: BTreeSet<&str> = made.iter().map(|(unit, _)| unit.path.as_str()).collect();
    unplaced(declarations, &folders, (&mut resolved, &mut found));
    let units: Vec<&Unit> = made.iter().map(|(unit, _)| unit).collect();
    placed(declarations, homes, &units, (&mut resolved, &mut found));
    resolved.units = made
        .into_iter()
        .map(|(unit, _)| unit)
        .filter(|unit| !twice.contains(&unit.name))
        .collect();
    found.sort();
    found.dedup();
    resolved.found = found;
    settled(resolved)
}

/// Returns the rules that the template of `units`, of `declarations`, gives
/// `unit`, each also as a rule that speaks for the unit; and adds each to
/// `given`, with the rule that gives it (14.4 and 15.5 of
/// `docs/spec/rules.md`).
fn given_to(
    declarations: &Declarations,
    (units, unit): (&Units, &Unit),
    given: &mut Vec<Instances>,
) -> (Vec<Declaration>, Vec<Within>) {
    let instances = instances(declarations, units, unit);
    let mut within = Vec::new();
    for (instances, made) in &instances {
        record(given, instances, made);
        let by = (
            instances.code.clone(),
            instances.id.clone(),
            instances.place.clone(),
        );
        within.push(Within {
            rule: made.rule.id.clone(),
            unit: unit.name.clone(),
            given: Some(by),
        });
    }
    let made = instances.into_iter().map(|(_, made)| made).collect();
    (made, within)
}

/// Adds to `resolved` the rules of `unit`, its grants and its rules that
/// speak for it: judged, or, where `tangled` says that its name, or a
/// layer's, another unit has, its rules judged on no graph and nothing else.
fn kept(
    resolved: &mut Resolved,
    (unit, tangled): (&Unit, bool),
    (rules, within, grants): (Vec<Declaration>, Vec<Within>, Vec<Granted>),
) {
    if !tangled {
        resolved.rules.extend(rules);
        resolved.within.extend(within);
        resolved.grants.extend(grants);
        return;
    }
    resolved
        .refused
        .extend(rules.into_iter().map(|rule| Refused {
            declaration: rule,
            unit: unit.name.clone(),
            why: SAME_NAME.to_owned(),
        }));
}

/// Returns whether the rules of `unit`, which `units` declares where a
/// match's, are judged on no graph: where its name, or one of its layers',
/// is among the names that two units have, `twice`.
fn tangled(units: Option<&Units>, unit: &str, twice: &BTreeSet<String>) -> bool {
    let layers = units.into_iter().flat_map(|units| &units.layers);
    let mut layered = layers.flat_map(|level| &level.members);
    twice.contains(unit) || layered.any(|layer| twice.contains(&format!("{unit}/{layer}")))
}

/// Returns the names that two units of `made` have.
fn named_twice(made: &[(Unit, usize)]) -> BTreeSet<String> {
    let mut counted: BTreeMap<&str, usize> = BTreeMap::new();
    for (unit, _) in made {
        *counted.entry(&unit.name).or_default() += 1;
    }
    counted
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(name, _)| name.to_owned())
        .collect()
}

/// Returns `resolved` with its units in the order of their names, its rules
/// in the order of their ids, those judged on no graph of their ids and
/// units, and its grants of their places, entries and units.
fn settled(mut resolved: Resolved) -> Resolved {
    resolved
        .units
        .sort_by(|one, other| one.name.cmp(&other.name));
    resolved
        .rules
        .sort_by(|one, other| one.rule.id.cmp(&other.rule.id));
    resolved.refused.sort_by(|one, other| {
        let key = |refused: &Refused| (refused.declaration.rule.id.clone(), refused.unit.clone());
        key(one).cmp(&key(other))
    });
    resolved.given.sort_by(|one, other| {
        (&one.place, &one.template, &one.id).cmp(&(&other.place, &other.template, &other.id))
    });
    resolved.grants.sort_by(|one, other| {
        let (key, other_key) = (
            (one.place.line, &one.entry, &one.unit),
            (other.place.line, &other.entry, &other.unit),
        );
        key.cmp(&other_key)
    });
    resolved
        .declared
        .sort_by(|one, other| one.rule.id.cmp(&other.rule.id));
    resolved
        .within
        .sort_by(|one, other| (&one.rule, &one.unit).cmp(&(&other.rule, &other.unit)));
    resolved.within.dedup();
    resolved
        .locals
        .sort_by(|one, other| (&one.file, &one.units).cmp(&(&other.file, &other.units)));
    // A file in the folder of two units, which nest both ways, is told once,
    // with each unit and the rules that it makes for each.
    resolved.locals.dedup_by(|later, first| {
        let same = later.file == first.file;
        if same {
            first.units.append(&mut later.units);
            first.rules.append(&mut later.rules);
            first.rules.sort();
        }
        same
    });
    resolved
}

/// What one `[[units]]` makes on a head: the paths that its match names,
/// with their captures, the names of its units, the layers that one of
/// them holds, and, where it is exhaustive, its units' children by their
/// last parts.
pub(crate) type Table<'u> = (
    &'u Units,
    Vec<(String, Vec<String>)>,
    BTreeSet<String>,
    BTreeSet<&'u String>,
    BTreeSet<String>,
);

/// Returns what each `[[units]]` of `declarations` makes on a head whose
/// folders and modules are `places`, adding to `made` its units and to
/// `found` each path of a match that names nothing.
fn tables<'u>(
    declarations: &'u Declarations,
    places: &BTreeMap<String, Vec<usize>>,
    (made, found): (&mut Vec<(Unit, usize)>, &mut Vec<Found>),
) -> Vec<Table<'u>> {
    let mut tables = Vec::new();
    for (at, units) in declarations.units.iter().enumerate() {
        let paths = matched(units, places, found);
        let (names, held) = units_of_match(units, (at, &paths), places, made);
        let children: BTreeSet<String> = if units.exhaustive.is_some() {
            let children = paths.iter().flat_map(|(path, _)| children(path, places));
            let last = children.filter_map(|child| child.rsplit('/').next().map(str::to_owned));
            last.collect()
        } else {
            BTreeSet::new()
        };
        tables.push((units, paths, names, held, children));
    }
    tables
}

/// Returns the selector that `text` writes, from the folder at `home`.
pub(crate) fn read(text: &str, home: &str) -> Option<Selector> {
    Selector::read(text, home).ok()
}

/// Returns the union of the units named `names`, each written as it must
/// be whatever its name holds; none where there is none.
pub(crate) fn units_of<'n>(names: impl IntoIterator<Item = &'n String>) -> Option<Selector> {
    names
        .into_iter()
        .map(|name| Selector::unit(name))
        .reduce(Selector::or)
}

/// Returns the files of the unit named `name`: the subject of a
/// structural rule, judged file by file, as a layers contract is read.
pub(crate) fn files_of(name: &str) -> Selector {
    Selector::unit(name).files()
}

/// Returns the structural rules of `unit`, which `units` declares, beside
/// the units `made`; and finds what of its layers and levels is not
/// exhaustive or matches nothing.
fn structural(
    units: &Units,
    unit: &Unit,
    (mine, every): (&BTreeSet<&str>, &BTreeSet<&str>),
    (places, paths): (&BTreeMap<String, Vec<usize>>, &[&str]),
    (found, grants): (&mut Vec<Found>, &mut Vec<Granted>),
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
            let held = level
                .members
                .iter()
                .filter(|layer| places.contains_key(&format!("{}/{layer}", unit.path)));
            held.map(|layer| format!("{}/{layer}", unit.name)).collect()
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
        let names_any = |selector: &Selector| names_any(selector, paths, every);
        let (closed, granted) = closure(units, unit, &names_any, &declared);
        rules.extend(closed);
        grants.extend(granted);
    }
    if let Some(except) = &units.exhaustive {
        found.extend(not_exhaustive(units, unit, except, (places, paths)));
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
        .map(|(form, id)| Declaration {
            mode: units
                .inherited
                .as_ref()
                .map_or(units.mode, |held| held.mode),
            ..declared(format!("{id}/levels"), form, point.clone(), words)
        })
        .collect();
    let on_a_level = on_levels
        .iter()
        .flatten()
        .any(|member| *member == unit.name);
    if units.exhaustive.is_some() && !on_a_level {
        found.push(exhaustive(units, Selector::written_unit(&unit.name)));
    }
    rules
}

/// Returns the finding of `units`, exhaustive, that `child`, a child or a
/// unit in its canonical form, is in it on no layer or level, with the
/// words of its `why.exhaustive` and `fix.exhaustive` (13.9 of
/// `docs/spec/rules.md`).
fn exhaustive(units: &Units, child: String) -> Found {
    Found {
        why: units.why.exhaustive.clone(),
        fix: units.fix.exhaustive.clone(),
        ..Found::of(units, Says::NotExhaustive(child))
    }
}

/// Returns the findings of each child of `unit`, an exhaustive unit of
/// `units`, that is no layer, holds none, and is not in `except`, each
/// echoed from the top as the head's files, `paths` in their order, hold
/// it (13.9 of `docs/spec/rules.md`).
fn not_exhaustive(
    units: &Units,
    unit: &Unit,
    except: &[String],
    (places, paths): (&BTreeMap<String, Vec<usize>>, &[&str]),
) -> Vec<Found> {
    let mut found = Vec::new();
    for child in children(&unit.path, places) {
        let last = child.rsplit('/').next().unwrap_or(&child);
        let layered = layers(&units.layers)
            .any(|layer| layer == last || layer.starts_with(&format!("{last}/")));
        let excepted = except.iter().any(|path| path.trim_matches('/') == last);
        if !layered && !excepted {
            found.push(exhaustive(units, echoed_child(&child, paths)));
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
            let (subject, avoiding) = (files_of(member), units_of(others));
            let form = Form::Forbid {
                subject: Subject {
                    set: subject,
                    grain: Grain::Files,
                },
                to,
                forbids: Forbids::Reaching,
                avoiding,
                granted: Vec::new(),
            };
            forms.push((form, member.clone()));
        }
    }
    forms
}
