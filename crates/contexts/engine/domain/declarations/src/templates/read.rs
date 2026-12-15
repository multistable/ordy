// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each `[templates.<name>]` read, and applied to the `[[units]]` that name it: the keys that the template states beside theirs, no key of a `[[units]]` replacing its template's but `reads` and `publishes`, whose entries add (section 3 of `docs/spec/documents.md`, 14.1 to 14.3 of `docs/spec/rules.md`).

use rules::{Mode, Place};

use crate::document::{Table, Value};
use crate::fault::{Reason, Templated};
use crate::keys::Keyed;
use crate::places::matched_code;
use crate::units::{Mechanisms, Units, Words, keys};
use crate::values::{At, Faults};

use super::given::{Given, given};

/// A template: its name, the rules that it gives each unit of a
/// `[[units]]` that applies it, the limits of the exceptions of the
/// structural rules of those units, and where it is declared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    /// Its name.
    pub name: String,
    /// The rules that it gives each unit, in the order of their lines.
    pub given: Vec<Given>,
    /// The limits of its `exceptions`.
    pub limits: Limits,
    /// Where it is declared: the line of its name.
    pub place: Place,
}

/// How many exceptions an instance of each structural rule of a unit may
/// have: 0 where its template states none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    /// Of `<unit>/reads`.
    pub reads: u64,
    /// Of `<unit>/publishes`.
    pub publishes: u64,
    /// Of each `<unit>/layers/<layer>`.
    pub layers: u64,
    /// Of `<unit>/levels`.
    pub levels: u64,
}

/// The template that a `[[units]]` applies, and what of the units' keys it
/// states: its layers, its `exhaustive`, and the first texts of `reads`,
/// of `publishes` and of the entries of `publishes` with a `to`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inherited {
    /// The template's name.
    pub name: String,
    /// Where the template is declared.
    pub place: Place,
    /// The code of a finding about the template: the match of each
    /// `[[units]]` that applies it, each path from the top with `//`, the
    /// tables' in their order, each once, joined by `, `.
    pub code: String,
    /// The paths and globs of those matches, from the top, in their
    /// order, each once.
    pub homes: Vec<String>,
    /// Whether the layers are the template's.
    pub layers: bool,
    /// Whether `exhaustive` is the template's.
    pub exhaustive: bool,
    /// How many of the first texts of `reads` are the template's.
    pub reads: usize,
    /// How many of the first texts of `publishes` are the template's.
    pub publishes: usize,
    /// How many of the first entries with a `to` are the template's.
    pub publishes_to: usize,
}

/// The keys that a `[[units]]` and its template may both hold, of which one
/// alone may state each; the keys of these tables are counted one by one.
const ONCE: [&str; 5] = ["layers", "open", "exhaustive", "mode", "possible"];

/// The tables of keys that a `[[units]]` and its template may both hold,
/// each key of which one alone may state.
const KEYED: [(&str, Keyed); 4] = [
    ("when", Keyed::When),
    ("mechanisms", Keyed::Mechanisms),
    ("why", Keyed::Why),
    ("fix", Keyed::Fix),
];

/// A template as the top declares it: its name, its table and its line.
type Declared<'d> = (&'d str, &'d Table, u32);

/// Reads the templates that the top `top` of the file at `file` declares,
/// each text read from the units of the `[[units]]` that apply it, and
/// returns `units`, the `[[units]]` read with their tables, each with what
/// its template gives it, and the templates.
pub(crate) fn applied<'d>(
    faults: &mut Faults,
    top: At<'d>,
    file: &str,
    units: Vec<(At<'d>, Option<Units>)>,
) -> (Vec<Units>, Vec<Template>) {
    let declared = declared(faults, top);
    let named: Vec<Option<&str>> = units
        .iter()
        .map(|(at, _)| named(faults, *at, &declared))
        .collect();
    let mut templates = Vec::new();
    let mut read: Vec<(At<'d>, Units, Inherited)> = Vec::new();
    for (name, table, line) in &declared {
        let applying: Vec<&Units> = units
            .iter()
            .zip(&named)
            .filter(|(_, named)| **named == Some(*name))
            .filter_map(|((_, units), _)| units.as_ref())
            .collect();
        if !named.contains(&Some(*name)) {
            let name = (*name).to_owned();
            faults.push(Reason::Template(Templated::Unapplied { name }).at(*line));
        }
        let mut homes: Vec<String> = applying
            .iter()
            .flat_map(|units| units.matched.clone())
            .collect();
        homes.sort();
        homes.dedup();
        let mut codes: Vec<String> = applying.iter().map(|units| matched_code(units)).collect();
        codes.sort();
        codes.dedup();
        let at = At {
            keyed: Keyed::Template,
            template: Some(name),
            place: 1,
            table,
        };
        crate::read::held(faults, at);
        let own = keys(faults, at, file, &homes);
        let place = Place {
            file: file.to_owned(),
            line: *line,
        };
        templates.push(Template {
            name: (*name).to_owned(),
            given: given(faults, at, file, &homes),
            limits: limits(faults, at),
            place: place.clone(),
        });
        let inherited = Inherited {
            name: (*name).to_owned(),
            place,
            code: codes.join(", "),
            homes,
            layers: false,
            exhaustive: false,
            reads: 0,
            publishes: 0,
            publishes_to: 0,
        };
        read.push((at, own, inherited));
    }
    let units = units
        .into_iter()
        .zip(named)
        .filter_map(|((at, units), name)| {
            let units = units?;
            let applied = name.and_then(|name| read.iter().find(|(.., held)| held.name == name));
            Some(match applied {
                Some((template, own, inherited)) => {
                    merged(faults, (at, units), (*template, own), inherited.clone())
                }
                None => units,
            })
        })
        .collect();
    (units, templates)
}

/// Returns the templates that the top `top` declares, each by its name, its
/// table and the line of its name; and finds each name that is no
/// template's, and each value that is no table.
fn declared<'d>(faults: &mut Faults, top: At<'d>) -> Vec<Declared<'d>> {
    let Some(table) = top.key("templates").and_then(|key| faults.table(&key)) else {
        return Vec::new();
    };
    let mut declared = Vec::new();
    for entry in &table.entries {
        let name = entry.key.as_str();
        let part = |each: char| each.is_ascii_lowercase() || each.is_ascii_digit() || each == '-';
        if name.is_empty() || name.starts_with('-') || !name.chars().all(part) {
            let name = name.to_owned();
            faults.push(Reason::Template(Templated::Name { name }).at(entry.line));
        }
        match &entry.value {
            Value::Table(held) => declared.push((name, held, entry.line)),
            Value::Text(_)
            | Value::Whole(_)
            | Value::Boolean(_)
            | Value::List(_)
            | Value::Other(_) => {
                let shape = Reason::Shape {
                    key: format!("templates.{name}"),
                    wants: "a table",
                    holds: entry.value.shape(),
                };
                faults.push(shape.at(entry.line));
            }
        }
    }
    declared
}

/// Returns the name of the template that the `[[units]]` of `at` applies,
/// where it names one of `declared`; and finds a name that names none.
fn named<'d>(faults: &mut Faults, at: At<'_>, declared: &[Declared<'d>]) -> Option<&'d str> {
    let key = at.key("template")?;
    let name = faults.words(&key)?;
    let found = declared.iter().find(|(held, ..)| *held == name);
    if found.is_none() {
        faults.add(Some(key), Reason::Template(Templated::Undeclared { name }));
    }
    found.map(|(held, ..)| *held)
}

/// Reads the limits of the `exceptions` of the template `at`.
fn limits(faults: &mut Faults, at: At<'_>) -> Limits {
    let Some(table) = at.key("exceptions").and_then(|key| faults.table(&key)) else {
        return Limits::default();
    };
    let held = at.inner(Keyed::Exceptions, table);
    crate::read::held(faults, held);
    let mut limit = |key| {
        held.key(key)
            .and_then(|key| faults.limit(&key))
            .unwrap_or(0)
    };
    Limits {
        reads: limit("reads"),
        publishes: limit("publishes"),
        layers: limit("layers"),
        levels: limit("levels"),
    }
}

/// Returns `units`, read from `at`, with what its template, read from
/// `template` as `own`, states beside it; and finds each key that both
/// state but `reads` and `publishes`, at the `[[units]]`'s line of it, and
/// a `possible = "hold"` that one states under the other's
/// `mode = "report"` (14.2 of `docs/spec/rules.md`).
fn merged(
    faults: &mut Faults,
    (at, units): (At<'_>, Units),
    (template, own): (At<'_>, &Units),
    mut inherited: Inherited,
) -> Units {
    let replaces = |key: String| {
        Reason::Template(Templated::Replaces {
            key,
            template: inherited.name.clone(),
        })
    };
    for key in ONCE {
        if let (Some(entry), Some(_)) = (at.table.entry(key), template.table.entry(key)) {
            faults.push(replaces(at.path(key)).at(entry.line));
        }
    }
    for (name, keyed) in KEYED {
        let table = |at: At<'_>| match at.table.entry(name).map(|entry| &entry.value) {
            Some(Value::Table(held)) => Some(held.clone()),
            Some(_) | None => None,
        };
        let (Some(mine), Some(theirs)) = (table(at), table(template)) else {
            continue;
        };
        let inner = at.inner(keyed, &mine);
        for entry in &mine.entries {
            if theirs.entry(&entry.key).is_some() {
                faults.push(replaces(inner.path(&entry.key)).at(entry.line));
            }
        }
    }
    let states = |key| at.table.entry(key).is_some();
    inherited.layers = units.layers.is_empty() && !own.layers.is_empty();
    inherited.exhaustive = !states("exhaustive") && own.exhaustive.is_some();
    inherited.reads = own.reads.len();
    inherited.publishes = own.publishes.len();
    inherited.publishes_to = own.publishes_to.len();
    let first = |mine: Vec<&'static str>, theirs: &[&'static str]| {
        if mine.is_empty() {
            theirs.to_vec()
        } else {
            mine
        }
    };
    let worded = |mine: Words, theirs: &Words| Words {
        reads: mine.reads.or_else(|| theirs.reads.clone()),
        publishes: mine.publishes.or_else(|| theirs.publishes.clone()),
        layers: mine.layers.or_else(|| theirs.layers.clone()),
        levels: mine.levels.or_else(|| theirs.levels.clone()),
        exhaustive: mine.exhaustive.or_else(|| theirs.exhaustive.clone()),
    };
    let mechanisms = units.mechanisms;
    Units {
        layers: if units.layers.is_empty() {
            own.layers.clone()
        } else {
            units.layers
        },
        when_layers: units.when_layers.or(own.when_layers),
        when_levels: units.when_levels.or(own.when_levels),
        mechanisms: Mechanisms {
            layers: first(mechanisms.layers, &own.mechanisms.layers),
            levels: first(mechanisms.levels, &own.mechanisms.levels),
            reads: first(mechanisms.reads, &own.mechanisms.reads),
            publishes: first(mechanisms.publishes, &own.mechanisms.publishes),
        },
        reads: [own.reads.clone(), units.reads].concat(),
        reads_at: [own.reads_at.clone(), units.reads_at].concat(),
        publishes: [own.publishes.clone(), units.publishes].concat(),
        publishes_at: [own.publishes_at.clone(), units.publishes_at].concat(),
        publishes_to: [own.publishes_to.clone(), units.publishes_to].concat(),
        open: if states("open") { units.open } else { own.open },
        exhaustive: if states("exhaustive") {
            units.exhaustive
        } else {
            own.exhaustive.clone()
        },
        mode: mode(faults, at, template),
        why: worded(units.why, &own.why),
        fix: worded(units.fix, &own.fix),
        inherited: Some(inherited),
        ..units
    }
}

/// Returns what the rules of the `[[units]]` of `at` do with their new
/// breaches, by the `mode` and the `possible` that it or its template
/// `template` states; and finds `possible = "hold"` under
/// `mode = "report"`, at the line of `possible`.
fn mode(faults: &mut Faults, at: At<'_>, template: At<'_>) -> Mode {
    let said = |key| at.key(key).or_else(|| template.key(key));
    let says = |key, word: &str| {
        said(key).is_some_and(|key| matches!(&key.entry.value, Value::Text(text) if text == word))
    };
    match (!says("mode", "report"), says("possible", "hold")) {
        (true, true) => Mode::HoldPossible,
        (true, false) => Mode::Hold,
        (false, false) => Mode::Report,
        (false, true) => {
            faults.add(said("possible"), Reason::PossibleUnderReport);
            Mode::Report
        }
    }
}
