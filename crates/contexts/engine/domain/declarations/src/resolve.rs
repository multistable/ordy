// SPDX-License-Identifier: MIT OR Apache-2.0
//! Declarations read on a head's files: the units that each match makes, with their layers, the structural rules of each, and the findings of the declarations that the units raise (section 13 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Followed, Point, Selector};
use rules::{Declaration, Forbids, Form, Grain, Grant, Place, Rule, Subject, Universe};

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
    /// An entry of `publishes` with a `to` through which no file names
    /// another: its path, as written.
    Unused(String),
    /// A grant whose every pair another rule forbids: the entry, and that
    /// rule's id.
    Overridden {
        /// The entry.
        grant: Grants,
        /// The id of the rule that forbids its pairs.
        by: String,
    },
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

/// An entry of a `[[units]]` that grants, as written: of its `reads`, of
/// its `publishes`, or a path that its `publishes` gives a `to`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grants {
    /// A text of `reads`.
    Reads(String),
    /// A text of `publishes`.
    Publishes(String),
    /// The path of an entry of `publishes` with a `to`.
    PublishesTo(String),
}

/// A grant that a `[[units]]` makes for one of its units: an entry, the
/// closure rule that it takes pairs out of, and those pairs, each a source
/// file of `from` that may name a source file of `to` (13.4, 13.5 and
/// 13.12 of `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Granted {
    /// Where the `[[units]]` is declared.
    pub place: Place,
    /// The match, as a finding of its declaration names it.
    pub code: String,
    /// The entry.
    pub entry: Grants,
    /// The unit, by its name.
    pub unit: String,
    /// The id of the rule that the entry takes pairs out of.
    pub rule: String,
    /// The files that may name.
    pub from: Selector,
    /// The files that they may name.
    pub to: Selector,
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
    /// The grants of the units whose rules are judged, by their places,
    /// entries and units.
    pub grants: Vec<Granted>,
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
        let mut grants = Vec::new();
        let raised = (&mut found, &mut grants);
        for rule in structural(units, unit, named, (&places, paths), raised) {
            if tangled {
                resolved.refused.push((rule, SAME_NAME.to_owned()));
            } else {
                resolved.rules.push(rule);
            }
        }
        if !tangled {
            resolved.grants.extend(grants);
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
    resolved.grants.sort_by(|one, other| {
        let key = |grant: &Granted| (grant.place.line, grant.entry.clone(), grant.unit.clone());
        key(one).cmp(&key(other))
    });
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
        let (closed, granted) = closure(units, unit, &names_any, &declared);
        rules.extend(closed);
        grants.extend(granted);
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
                granted: Vec::new(),
            };
            forms.push((form, member.clone()));
        }
    }
    forms
}

/// Returns `set` less each of `granted`; none where the text so written is
/// no selector.
fn outside(set: &Selector, granted: &[&Selector]) -> Option<Selector> {
    let text = granted.iter().fold(format!("({set})"), |text, grant| {
        text + " except (" + &grant.to_string() + ")"
    });
    read(&text, "")
}

/// Returns the source files of `set` outside `own`.
fn sources_outside(set: &Selector, own: &Selector) -> Option<Selector> {
    let outside = outside(set, &[own])?;
    read(&format!("({outside}) intersect kind:source"), "")
}

/// What the entries of a unit's `reads` and `publishes` grant: the sets of
/// its `reads` and of its `publishes`, the grants of its rule of
/// `publishes`, one for each entry with a `to`, and the grant of each entry.
struct Entries {
    /// The sets of `reads` that name a file.
    reads: Vec<Selector>,
    /// The sets of `publishes` that name a file.
    publishes: Vec<Selector>,
    /// The grants of the entries with a `to`.
    granted: Vec<Grant>,
    /// The grant of each entry.
    grants: Vec<Granted>,
}

/// Returns what the entries of `unit`, which `units` declares, grant, each
/// read from the unit's folder where it names a file, as `names_any` says:
/// its own files being `files`, of the unit `own`, and the source files
/// outside it `everyone` (13.4, 13.5, 13.12 of `docs/spec/rules.md`).
fn entries(
    units: &Units,
    unit: &Unit,
    names_any: &impl Fn(&Selector) -> bool,
    (own, files, everyone): (&Selector, &Selector, Option<&Selector>),
) -> Entries {
    let mut made = Entries {
        reads: Vec::new(),
        publishes: Vec::new(),
        granted: Vec::new(),
        grants: Vec::new(),
    };
    let mut grant = |entry: Grants, rule: &str, from: Option<Selector>, to: Selector| {
        if let Some(from) = from {
            made.grants.push(Granted {
                place: units.place.clone(),
                code: units.matched.join(", "),
                entry,
                unit: unit.name.clone(),
                rule: format!("{}/{rule}", unit.name),
                from,
                to,
            });
        }
    };
    let read_here = |text: &String| read(text, &unit.path).filter(names_any);
    let mut reads = Vec::new();
    for text in &units.reads {
        if let Some(set) = read_here(text) {
            if let Some(to) = sources_outside(&set, own) {
                grant(
                    Grants::Reads(text.clone()),
                    "reads",
                    Some(files.clone()),
                    to,
                );
            }
            reads.push(set);
        }
    }
    let mut publishes = Vec::new();
    for text in &units.publishes {
        if let Some(set) = read_here(text).map(|set| skipping(set, names_any)) {
            let from = everyone.cloned();
            grant(
                Grants::Publishes(text.clone()),
                "publishes",
                from,
                set.clone(),
            );
            publishes.push(set);
        }
    }
    let mut granted = Vec::new();
    for entry in &units.publishes_to {
        let path = read_here(&entry.path).map(|set| skipping(set, names_any));
        let to = entry.to.iter().filter_map(read_here).reduce(Selector::or);
        if let (Some(path), Some(to)) = (path, to) {
            let from = sources_outside(&to, own);
            grant(
                Grants::PublishesTo(entry.path.clone()),
                "publishes",
                from,
                path.clone(),
            );
            granted.push(Grant { path, to });
        }
    }
    made.reads = reads;
    made.publishes = publishes;
    made.granted = granted;
    made
}

/// Returns the two rules that close `unit`, which `units` declares: what
/// it names outside it, but what its `reads` name, and what outsiders name
/// of it, but what its `publishes` name, a glob of which names no path
/// whose last part opens with `_`, and what an entry with `to` names for
/// the files of its `to` (13.4, 13.5 of `docs/spec/rules.md`); and the
/// grants of each entry, each the pairs that it takes out of its rule
/// (13.12).
fn closure(
    units: &Units,
    unit: &Unit,
    names_any: &impl Fn(&Selector) -> bool,
    declared: &impl Fn(String, Form, Followed, (&Option<String>, &Option<String>)) -> Declaration,
) -> (Vec<Declaration>, Vec<Granted>) {
    let (Some(own), Some(sources)) = (units_of([&unit.name]), read("kind:source", "")) else {
        return (Vec::new(), Vec::new());
    };
    let files = files_of(&unit.name).unwrap_or_else(|| own.clone());
    let everyone = outside(&sources, &[&own]);
    let made = entries(units, unit, names_any, (&own, &files, everyone.as_ref()));
    let forbid = |set, to, granted| Form::Forbid {
        subject: Subject {
            set,
            grain: Grain::Files,
        },
        to,
        forbids: Forbids::Naming,
        avoiding: None,
        granted,
    };
    let mut rules = Vec::new();
    let reads: Vec<&Selector> = made.reads.iter().collect();
    if let Some(to) = everyone
        .as_ref()
        .and_then(|everyone| outside(everyone, &reads))
    {
        rules.push(declared(
            format!("{}/reads", unit.name),
            forbid(files, to, Vec::new()),
            Followed::naming(Point::Mentioned, &units.mechanisms.reads),
            (&units.why.reads, &units.fix.reads),
        ));
    }
    let publishes: Vec<&Selector> = made.publishes.iter().collect();
    if let (Some(from), Some(to)) = (everyone, outside(&own, &publishes)) {
        rules.push(declared(
            format!("{}/publishes", unit.name),
            forbid(from, to, made.granted),
            Followed::naming(Point::Mentioned, &units.mechanisms.publishes),
            (&units.why.publishes, &units.fix.publishes),
        ));
    }
    (rules, made.grants)
}

/// Returns `selector`, a path of `publishes`, less the modules whose name
/// opens with `_` where it is a glob whose last part opens with `*` (13.5
/// of `docs/spec/rules.md`), of those that `names_any` says are named.
fn skipping(selector: Selector, names_any: &impl Fn(&Selector) -> bool) -> Selector {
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
}
