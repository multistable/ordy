// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each exception and accept placed on a head: the rule that it sets aside, where its file may set that rule aside, the unit whose own file holds it, and each rule of a template whose unit's exceptions pass the template's limit (16.1 to 16.4 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use rules::{Declaration, Place};

use crate::findings::{Emptied, Found, Says};
use crate::read::Declarations;
use crate::resolve::{Resolved, Unit};
use crate::units::Units;

use super::{Aside, Taken};

/// Where the exceptions and the accepts of a rule stand (16.1 of
/// `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Home {
    /// The root: a rule that it declares, one that a `[[units]]` with no
    /// template makes, and the rule of a match's levels.
    Root,
    /// The local file at this path: a rule that it declares.
    File(String),
    /// The own file of the unit of this name, up to the template's limit: a
    /// rule that its template gives it, and its rules of `reads`,
    /// `publishes` and `layers`, which its template's keys make.
    Unit {
        /// The unit's name.
        unit: String,
        /// The template's limit.
        limited: Limited,
    },
}

/// The limit that a template sets on the exceptions of each unit's rule of
/// one kind or of one of its rules (14.3 of `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Limited {
    /// The most exceptions that each unit's rule may have.
    pub limit: u64,
    /// The template's name.
    pub template: String,
    /// What it limits: the id of the template's rule, or the kind of a
    /// unit's rule, `reads`, `publishes` or `layers`.
    pub rule: String,
    /// Where the template declares what it limits: its rule's table, or
    /// its own name for a kind of a unit's rule.
    pub place: Place,
}

/// Where the exceptions and the accepts of each rule stand, by its id.
pub(crate) type Homes = BTreeMap<String, Home>;

/// An exception or an accept placed on a head: the rule that it sets aside,
/// where its file may set that rule aside, and the unit whose own file
/// holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    /// The exception or the accept.
    pub aside: Aside,
    /// The id that it names: in the root as written, and in a local file
    /// after the name of the unit whose folder holds it and `/`.
    pub named: String,
    /// The rule that it sets aside; none where its file may set aside no
    /// rule of that id.
    pub rule: Option<String>,
    /// The unit whose own file holds it, of whose files each import that
    /// it masks has one end; none in the root (16.4 of
    /// `docs/spec/rules.md`).
    pub unit: Option<String>,
}

/// Records in `homes` where the exceptions and the accepts of each rule of
/// `unit` stand, which `units` of `declarations` makes: `made`, its rules of
/// `reads`, `publishes`, `layers` and `levels`, and `given`, those that its
/// template gives it.
pub(crate) fn homed(
    homes: &mut Homes,
    declarations: &Declarations,
    (units, unit): (&Units, &Unit),
    (made, given): (&[Declaration], &[Declaration]),
) {
    let prefix = format!("{}/", unit.name);
    let template = units.inherited.as_ref().and_then(|inherited| {
        let named = |template: &&crate::templates::Template| template.name == inherited.name;
        declarations.templates.iter().find(named)
    });
    for rule in made {
        let kind = rule.rule.id.strip_prefix(&prefix).unwrap_or_default();
        let kind = kind.split('/').next().unwrap_or_default();
        let limit = template.and_then(|template| match kind {
            "reads" => Some(template.limits.reads),
            "publishes" => Some(template.limits.publishes),
            "layers" => Some(template.limits.layers),
            _ => None,
        });
        let home = match (template, limit) {
            (Some(template), Some(limit)) => Home::Unit {
                unit: unit.name.clone(),
                limited: Limited {
                    limit,
                    template: template.name.clone(),
                    rule: kind.to_owned(),
                    place: template.place.clone(),
                },
            },
            (Some(_) | None, None) | (None, Some(_)) => Home::Root,
        };
        homes.insert(rule.rule.id.clone(), home);
    }
    for rule in given {
        let id = rule.rule.id.strip_prefix(&prefix).unwrap_or_default();
        let form = template.and_then(|template| {
            let given = template.given.iter().find(|given| given.id == id)?;
            Some((template, given))
        });
        if let Some((template, given)) = form {
            let limited = Limited {
                limit: given.limit,
                template: template.name.clone(),
                rule: given.id.clone(),
                place: given.place.clone(),
            };
            let unit = unit.name.clone();
            homes.insert(rule.rule.id.clone(), Home::Unit { unit, limited });
        }
    }
}

/// Adds to `resolved` each exception and accept of `declarations`, its
/// root's and its local files', placed among the rules of `homes` and the
/// units `made`; and to `found` each rule whose unit's exceptions pass its
/// template's limit, at the first exception past it (16.1 to 16.4 of
/// `docs/spec/rules.md`).
pub(crate) fn placed(
    declarations: &Declarations,
    mut homes: Homes,
    made: &[&Unit],
    (resolved, found): (&mut Resolved, &mut Vec<Found>),
) {
    for rule in &declarations.rules {
        homes.insert(rule.rule.id.clone(), Home::Root);
    }
    for rule in &resolved.declared {
        let file = rule.place.as_ref().map(|place| place.file.clone());
        homes.insert(rule.rule.id.clone(), Home::File(file.unwrap_or_default()));
    }
    let mut placed: Vec<Placed> = declarations
        .asides
        .iter()
        .map(|aside| {
            let home = homes.get(&aside.rule);
            Placed {
                aside: aside.clone(),
                named: aside.rule.clone(),
                rule: matches!(home, Some(Home::Root)).then(|| aside.rule.clone()),
                unit: None,
            }
        })
        .collect();
    for local in &declarations.locals {
        let mut units: Vec<&Unit> = made
            .iter()
            .filter(|unit| unit.path == local.folder)
            .copied()
            .collect();
        units.sort_by(|one, other| one.name.cmp(&other.name));
        for aside in &local.asides {
            placed.push(local_placed(aside, &units, &homes, &local.file));
        }
    }
    found.extend(over_limit(&placed, &homes));
    placed.sort_by(|one, other| one.aside.place.cmp(&other.aside.place));
    resolved.asides = placed;
}

/// Returns `aside`, of the local file at `file` in the folder of `units`,
/// placed: the rule of the first of them, by its name, that the file may
/// set aside.
fn local_placed(aside: &Aside, units: &[&Unit], homes: &Homes, file: &str) -> Placed {
    let id = |unit: &Unit| format!("{}/{}", unit.name, aside.rule);
    let mine = units.iter().find(|unit| match homes.get(&id(unit)) {
        Some(Home::File(home)) => home == file,
        Some(Home::Unit { unit: home, .. }) => *home == unit.name,
        Some(Home::Root) | None => false,
    });
    let first = mine.or_else(|| units.first());
    Placed {
        aside: aside.clone(),
        named: first.map_or_else(|| aside.rule.clone(), |unit| id(unit)),
        rule: mine.map(|unit| id(unit)),
        unit: first.map(|unit| unit.name.clone()),
    }
}

/// Returns a finding of each rule of `homes` that a template limits, whose
/// exceptions among `placed` are more than its limit: at the first past
/// it, in the order of their places.
fn over_limit(placed: &[Placed], homes: &Homes) -> Vec<Found> {
    let mut by_rule: BTreeMap<&str, Vec<&Place>> = BTreeMap::new();
    for each in placed {
        if let (Some(rule), Taken::Exception(_)) = (&each.rule, &each.aside.taken) {
            by_rule.entry(rule).or_default().push(&each.aside.place);
        }
    }
    let mut found = Vec::new();
    for (rule, mut places) in by_rule {
        let Some(Home::Unit { limited, .. }) = homes.get(rule) else {
            continue;
        };
        places.sort();
        let past = usize::try_from(limited.limit)
            .ok()
            .and_then(|limit| places.get(limit));
        if let Some(place) = past {
            found.push(Found {
                place: (*place).clone(),
                code: rule.to_owned(),
                says: Says::OverLimit(limited.clone()),
                why: None,
                fix: None,
                alone: Emptied::Nothing,
            });
        }
    }
    found
}
