// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `[[units]]` read for its flat form: its layers a `layers` contract whose containers are the modules that its match names, and its levels, of the units of one match `<F>/*`, a `layers` contract whose container is F's module and whose layers are the units' names below it; a layer that a unit lacks optional, as a unit that lacks a layer has none; each exhaustive as the units are, what need be in no layer, and each folder that holds a layer below it, its `exhaustive_ignores`; and an exhaustive `[[units]]` with neither, a `layers` contract whose one layer is what its `except` names, exhaustive. What a closed unit may name, and what of it others may, has no flat form.

use std::collections::BTreeSet;

use declarations::{Level, Unit, Units};
use graph::{Point, Selector};

use super::frozen::{Contract, Kind, lines};
use super::names::Names;
use super::settings::{Settings, held, sourced, tops};
use crate::ini::Text;
use crate::migrate::spelled;

/// What reading a `[[units]]` reads it on.
pub(super) struct Reading<'a> {
    /// The module names of the head.
    pub(super) names: &'a Names,
    /// The units that the declarations make on the head.
    pub(super) units: &'a [Unit],
    /// The ids of the rules that the units are judged by.
    pub(super) rules: &'a [String],
}

/// What a `[[units]]` freezes to: its contracts, with what each writes
/// otherwise than it says, and what has no flat form, each by its id and
/// with why.
#[derive(Debug, Default)]
pub(super) struct Read {
    /// Its contracts.
    pub(super) contracts: Vec<(Contract, Settings)>,
    /// What has no flat form.
    pub(super) left: Vec<(String, String)>,
    /// What is written so that the file refuses less than it does.
    pub(super) narrowed: Vec<(String, String)>,
}

/// Returns the units of `reading` that `units` makes: those at a path that
/// a path or glob of its match names, and not below it.
fn made<'u>(reading: &Reading<'u>, units: &Units) -> Vec<&'u Unit> {
    let globs: Vec<(Selector, usize, bool)> = units
        .matched
        .iter()
        .filter_map(|path| {
            let glob = Selector::read(&Selector::written_path(path), "").ok()?;
            Some((glob, path.split('/').count(), path.contains("**")))
        })
        .collect();
    let at = |unit: &Unit, (glob, parts, deep): &(Selector, usize, bool)| {
        glob.names_path(&unit.path) == Some(true)
            && (*deep || unit.path.split('/').count() == *parts)
    };
    reading
        .units
        .iter()
        .filter(|unit| globs.iter().any(|glob| at(unit, glob)))
        .collect()
}

/// Returns `level` as a layer of a contract, each member's name made by
/// `named`: one name, or names joined as peers or as siblings that may
/// load each other.
fn layer(level: &Level, named: impl Fn(&str) -> Option<String>) -> Option<String> {
    let written: Option<Vec<String>> = level.members.iter().map(|member| named(member)).collect();
    Some(written?.join(if level.open { " : " } else { " | " }))
}

/// Returns the rule ids of `reading` that the units `made` are judged by
/// with `suffix` after their names: `/layers/` or `/levels`.
fn ruled(reading: &Reading<'_>, made: &[&Unit], suffix: &str) -> Vec<String> {
    reading
        .rules
        .iter()
        .filter(|id| {
            made.iter().any(|unit| {
                id.strip_prefix(&unit.name)
                    .is_some_and(|rest| rest.starts_with(suffix))
            })
        })
        .cloned()
        .collect()
}

/// Returns a `layers` contract of `units` with `options`, its id `id`.
fn contract(
    units: &Units,
    (id, rules): (String, Vec<String>),
    (options, containers): (Vec<(&'static str, Text)>, &BTreeSet<String>),
    (point, words): (Option<Point>, (Option<String>, Option<String>)),
) -> Contract {
    Contract {
        id: spelled(&id),
        kind: Kind::Layers,
        options,
        ignores: Vec::new(),
        words,
        rules,
        units: units.matched.clone(),
        place: units.place.clone(),
        point,
        roots: tops(containers),
        sources: true,
        external: BTreeSet::new(),
    }
}

/// Returns the options that `units` makes exhaustive, where it is.
fn exhaustive(units: &Units, nested: BTreeSet<String>) -> Vec<(&'static str, Text)> {
    units.exhaustive.as_ref().map_or_else(Vec::new, |except| {
        let ignored: BTreeSet<String> = except.iter().cloned().chain(nested).collect();
        vec![
            ("exhaustive", Text::One("True".to_owned())),
            ("exhaustive_ignores", lines(ignored)),
        ]
    })
}

/// Returns the folders of a unit that hold a layer of `members` below them
/// and are no layer: a unit is exhaustive of them, and a contract judges
/// each child that no layer names.
fn nested(members: &[&String]) -> BTreeSet<String> {
    members
        .iter()
        .filter_map(|member| member.split_once('/'))
        .map(|(top, _)| top.to_owned())
        .filter(|top| !members.contains(&top))
        .collect()
}

/// Returns the id of the contract of `units`, whose units are `made`: its
/// one unit's name, or else the name that it gives, or its first path.
fn id_of(units: &Units, made: &[&Unit]) -> String {
    match made {
        [one] => one.name.clone(),
        _ => units
            .name
            .clone()
            .or_else(|| units.matched.first().cloned())
            .unwrap_or_default(),
    }
}

/// Returns the modules that the match of `units` names, its contracts'
/// containers.
///
/// # Errors
///
/// Where a path of its match holds no module.
fn containers(reading: &Reading<'_>, units: &Units) -> Result<BTreeSet<String>, String> {
    let containers: Option<BTreeSet<String>> = units
        .matched
        .iter()
        .map(|path| reading.names.named(path).map(|named| named.module))
        .collect();
    containers.ok_or_else(|| {
        "Its match names a path that holds no module, which a contract's containers cannot."
            .to_owned()
    })
}

/// Returns `member`, a path inside each unit of `made`, as a layer writes
/// it: its module below the unit, optional where a unit lacks it, as a unit
/// that lacks a layer has none.
fn member(reading: &Reading<'_>, made: &[&Unit], member: &str) -> String {
    let held = made.iter().all(|unit| {
        let path = format!("{}/{member}", unit.path);
        reading.names.named(&path).is_some()
    });
    let module = member.replace('/', ".");
    if held { module } else { format!("({module})") }
}

/// Returns the contract of an exhaustive `units` with neither layers nor
/// levels, whose units `made` are: a `layers` contract of its units whose
/// one layer is what its `except` names, as siblings that may load each
/// other, exhaustive, so that each other child of a unit is undeclared, as
/// it is not exhaustive. It judges no import, and so follows whatever
/// point the file does.
///
/// # Errors
///
/// Why it has no flat form: a path of its match that holds no module, or
/// an `except` that names nothing, since a contract has one layer at
/// least.
fn exhausted(
    reading: &Reading<'_>,
    units: &Units,
    made: &[&Unit],
) -> Result<(Contract, Settings), String> {
    let except: Vec<String> = units.exhaustive.clone().unwrap_or_default();
    if except.is_empty() {
        return Err("It is exhaustive with no layer and nothing in its `except`, and a `layers` contract has one layer at least, so that no child of its units is found undeclared.".to_owned());
    }
    let containers = containers(reading, units)?;
    let level = Level {
        members: except.clone(),
        open: true,
    };
    let written = layer(&level, |path| Some(member(reading, made, path)));
    let members: Vec<&String> = except.iter().collect();
    let mut options = vec![
        ("layers", lines(written)),
        ("containers", lines(containers.iter().cloned())),
        ("exhaustive", Text::One("True".to_owned())),
    ];
    options.push(("exhaustive_ignores", lines(nested(&members))));
    let words = (units.why.exhaustive.clone(), units.fix.exhaustive.clone());
    let contract = contract(
        units,
        (id_of(units, made), Vec::new()),
        (options, &containers),
        (None, words),
    );
    let settings = Settings {
        point: Point::Mentioned,
        roots: None,
        listed: Vec::new(),
        outward: false,
    };
    Ok((contract, settings))
}

/// Returns the contract of the layers of `units`: a layer that a unit of
/// `made` lacks is optional, as a unit that lacks a layer has none.
fn layered(
    reading: &Reading<'_>,
    units: &Units,
    made: &[&Unit],
) -> Result<(Contract, Settings), String> {
    let mut settings = held(
        units.mode,
        units.when_layers.unwrap_or(Point::Loaded),
        units.mechanisms.layers.iter().copied(),
    )?;
    settings.listed.push(sourced());
    let containers = containers(reading, units)?;
    let layers: Option<Vec<String>> = units
        .layers
        .iter()
        .map(|level| layer(level, |path| Some(member(reading, made, path))))
        .collect();
    let mut options = vec![
        ("layers", lines(layers.unwrap_or_default())),
        ("containers", lines(containers.iter().cloned())),
    ];
    let members: Vec<&String> = units
        .layers
        .iter()
        .flat_map(|level| level.members.iter())
        .collect();
    options.extend(exhaustive(units, nested(&members)));
    let rules = ruled(reading, made, "/layers/");
    let words = (units.why.layers.clone(), units.fix.layers.clone());
    let contract = contract(
        units,
        (id_of(units, made), rules),
        (options, &containers),
        (Some(settings.point), words),
    );
    Ok((contract, settings))
}

/// Returns the contract of the levels of `units`, whose one match is
/// `<F>/*`.
fn levelled(
    reading: &Reading<'_>,
    units: &Units,
    made: &[&Unit],
) -> Result<(Contract, Settings), String> {
    let mut settings = held(
        units.mode,
        units.when_levels.unwrap_or(Point::Loaded),
        units.mechanisms.levels.iter().copied(),
    )?;
    settings.listed.push(sourced());
    let alone = "Its levels are of a match that is no one folder's children, `<folder>/*`, which a `layers` contract's container holds.";
    let [matched] = units.matched.as_slice() else {
        return Err(alone.to_owned());
    };
    let folder = matched.strip_suffix("/*").ok_or_else(|| alone.to_owned())?;
    let container = reading
        .names
        .named(folder)
        .ok_or_else(|| alone.to_owned())?
        .module;
    let prefix = format!("{container}.");
    let named = |name: &str| {
        let unit = made.iter().find(|unit| unit.name == name)?;
        let module = reading.names.named(&unit.path)?.module;
        module.strip_prefix(&prefix).map(str::to_owned)
    };
    let layers: Option<Vec<String>> = units
        .levels
        .iter()
        .map(|level| layer(level, named))
        .collect();
    let layers = layers.ok_or_else(|| alone.to_owned())?;
    let containers = BTreeSet::from([container]);
    let mut options = vec![
        ("layers", lines(layers)),
        ("containers", lines(containers.iter().cloned())),
    ];
    options.extend(exhaustive(units, BTreeSet::new()));
    let rules = ruled(reading, made, "/levels");
    let words = (units.why.levels.clone(), units.fix.levels.clone());
    let id = format!("{}-levels", id_of(units, made));
    let contract = contract(
        units,
        (id, rules),
        (options, &containers),
        (Some(settings.point), words),
    );
    Ok((contract, settings))
}

/// Returns what `units` freezes to, read on `reading`.
pub(super) fn units(reading: &Reading<'_>, units: &Units) -> Read {
    let made = made(reading, units);
    let mut read = Read::default();
    let named = id_of(units, &made);
    if !units.open {
        read.left.push((
            named.clone(),
            "Its units are closed, and what each may name outside it, and what of it others may name, has no flat form.".to_owned(),
        ));
    }
    if !units.layers.is_empty() {
        match layered(reading, units, &made) {
            Ok(contract) => read.contracts.push(contract),
            Err(why) => read.left.push((named.clone(), why)),
        }
    }
    if !units.levels.is_empty() {
        match levelled(reading, units, &made) {
            Ok(contract) => read.contracts.push(contract),
            Err(why) => read.left.push((named.clone(), why)),
        }
    }
    if units.layers.is_empty() && units.levels.is_empty() && units.exhaustive.is_some() {
        match exhausted(reading, units, &made) {
            Ok(contract) => read.contracts.push(contract),
            Err(why) => read.narrowed.push((named, why)),
        }
    }
    read
}
