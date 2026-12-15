// SPDX-License-Identifier: MIT OR Apache-2.0
//! The templates of a configuration, `[templates.<name>]`: each declared, the faults of their text, and what each gives the `[[units]]` that apply it, each read from section 14 of `docs/spec/rules.md` and sections 3 and 5 of `docs/spec/documents.md`.

use std::collections::BTreeSet;

use crate::selector;

use super::document::{Table, Value};
use super::faults::{Fault, Wrong};
use super::given::{Given, given};
use super::places::{Head, echoed, matched_code, names_any};
use super::read::{Declarations, Mode};
use super::resolve::{Found, Says, Unit};
use super::units::{Each, Inherited, Units, homes, keyed, shallowest};

/// A template: its name, the rules that it gives each unit, the limits of
/// the exceptions of the structural rules, and the line of its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    /// Its name.
    pub name: String,
    /// The rules that it gives each unit, in the order of their lines.
    pub given: Vec<Given>,
    /// The limits of `exceptions`: of `reads`, `publishes`, `layers` and
    /// `levels`, 0 where it states none.
    pub limits: [u64; 4],
    /// The line of its name.
    pub line: u32,
}

/// The keys that a `[[units]]` and its template may both hold, of which one
/// alone may state each.
const ONCE: [&str; 5] = ["layers", "open", "exhaustive", "mode", "possible"];

/// The tables that both may hold, each of whose keys one alone may state.
const KEYED: [&str; 4] = ["when", "mechanisms", "why", "fix"];

/// Returns the templates that `document` declares: each entry of its
/// `templates` that is a table, by its name, with its line.
pub(super) fn declared(document: &Table) -> Vec<(&str, &Table, u32)> {
    let Some(Value::Table(templates)) = document.entry("templates").map(|entry| &entry.value)
    else {
        return Vec::new();
    };
    templates
        .entries
        .iter()
        .filter_map(|entry| match &entry.value {
            Value::Table(table) => Some((entry.key.as_str(), table, entry.line)),
            Value::Text(_)
            | Value::Whole(_)
            | Value::Boolean(_)
            | Value::List(_)
            | Value::Other => None,
        })
        .collect()
}

/// Returns the tables of `[[units]]` of `document` that apply the template
/// `name`, by their `template`, whose match a unit can be read from: a
/// text or a list.
fn applying<'d>(document: &'d Table, name: &str) -> Vec<&'d Table> {
    let matched = |table: &&Table| {
        let entry = table.entry("match").map(|entry| &entry.value);
        matches!(entry, Some(Value::Text(_) | Value::List(_)))
    };
    let units = document.tables("units").into_iter();
    units
        .filter(|table| table.text("template") == Some(name))
        .filter(matched)
        .collect()
}

/// Returns the paths of the matches of the `[[units]]` of `document` that
/// apply the template `name`.
fn homes_of(document: &Table, name: &str) -> Vec<String> {
    let tables = applying(document, name).into_iter();
    let mut homes: Vec<String> = tables.flat_map(homes).collect();
    homes.sort();
    homes.dedup();
    homes
}

/// Returns the faults of `document`'s templates, `declared`, and of what
/// they give its `[[units]]` (section 5 of the documents page): a name that
/// is no template's, an entry of `templates` that is no table, a
/// `template` that names none, a template that none applies, the faults of
/// a template's keys and rules beyond their shapes, each text read from the
/// units of the matches that apply it, and each key that a `[[units]]` and
/// its template both state but `reads` and `publishes`.
pub(super) fn faults(document: &Table, declared: &[(&str, &Table, u32)]) -> Vec<Fault> {
    let at = |line, wrong| Fault { line, wrong };
    let mut found = Vec::new();
    if let Some(Value::Table(templates)) = document.entry("templates").map(|entry| &entry.value) {
        for entry in &templates.entries {
            let part = |letter: char| "abcdefghijklmnopqrstuvwxyz0123456789-".contains(letter);
            let name = &entry.key;
            if name.is_empty() || name.starts_with('-') || !name.chars().all(part) {
                found.push(at(entry.line, Wrong::TemplateName));
            }
            if !matches!(entry.value, Value::Table(_)) {
                found.push(at(entry.line, Wrong::Shape));
            }
        }
    }
    let named: Vec<&str> = declared.iter().map(|(name, ..)| *name).collect();
    for units in document.tables("units") {
        if let (Some(entry), Some(name)) = (units.entry("template"), units.text("template"))
            && !named.contains(&name)
        {
            found.push(at(entry.line, Wrong::NoTemplate));
        }
    }
    for (name, template, line) in declared {
        let applied = document
            .tables("units")
            .into_iter()
            .any(|units| units.text("template") == Some(name));
        if !applied {
            found.push(at(*line, Wrong::Unapplied));
        }
        let homes = homes_of(document, name);
        found.extend(keyed(template, &homes));
        for form in ["forbid", "acyclic"]
            .into_iter()
            .flat_map(|key| template.tables(key))
        {
            found.extend(relative(form, &homes));
        }
        for units in applying(document, name) {
            found.extend(replaced(units, template));
        }
    }
    found
}

/// Returns the faults of `form`, a rule of a template, of its texts read
/// from the shallowest unit of each of `homes`: a text that writes no
/// selector there, and a universe that is no plain set.
fn relative(form: &Table, homes: &[String]) -> Vec<Fault> {
    let mut found = Vec::new();
    for key in ["from", "to", "avoiding", "members", "universe"] {
        let Some(entry) = form.entry(key) else {
            continue;
        };
        let texts: Vec<(u32, &str)> = match &entry.value {
            Value::Text(text) => vec![(entry.line, text.as_str())],
            Value::List(items) => items
                .iter()
                .filter_map(|(line, item)| match item {
                    Value::Text(text) => Some((*line, text.as_str())),
                    Value::Whole(_)
                    | Value::Boolean(_)
                    | Value::List(_)
                    | Value::Table(_)
                    | Value::Other => None,
                })
                .collect(),
            Value::Whole(_) | Value::Boolean(_) | Value::Table(_) | Value::Other => continue,
        };
        let mut whole = !texts.is_empty() && texts.len() == list_len(&entry.value);
        for (line, text) in &texts {
            let refused = homes
                .iter()
                .any(|home| selector::read(text, &shallowest(home)).is_err());
            if refused {
                whole = false;
                found.push(Fault {
                    line: *line,
                    wrong: Wrong::Selector,
                });
            }
        }
        let empty = matches!(&entry.value, Value::Text(text) if text.is_empty());
        if key == "universe" && whole && !empty {
            let plain = homes.iter().all(|home| {
                let read: Option<Vec<selector::Selector>> = texts
                    .iter()
                    .map(|(_, text)| selector::read(text, &shallowest(home)).ok())
                    .collect();
                let set = read.and_then(|sets| sets.into_iter().reduce(selector::Selector::union));
                set.and_then(|set| crate::rules::Plain::of(&set)).is_some()
            });
            if !plain {
                found.push(Fault {
                    line: entry.line,
                    wrong: Wrong::Universe,
                });
            }
        }
    }
    found
}

/// Returns how many items `value` holds: one for a text.
fn list_len(value: &Value) -> usize {
    match value {
        Value::List(items) => items.len(),
        Value::Text(_) | Value::Whole(_) | Value::Boolean(_) | Value::Table(_) | Value::Other => 1,
    }
}

/// Returns the faults of `units`, a `[[units]]` that applies `template`:
/// each key that both state but `reads` and `publishes`, at the line of the
/// `[[units]]`'s, and a `possible = "hold"` that one states under the
/// other's `mode = "report"`, at the line of `possible`.
fn replaced(units: &Table, template: &Table) -> Vec<Fault> {
    let at = |line| Fault {
        line,
        wrong: Wrong::Replaces,
    };
    let mut found: Vec<Fault> = ONCE
        .iter()
        .filter(|key| template.entry(key).is_some())
        .filter_map(|key| units.entry(key).map(|entry| at(entry.line)))
        .collect();
    for key in KEYED {
        let table = |table: &Table| match table.entry(key).map(|entry| &entry.value) {
            Some(Value::Table(held)) => Some(held.clone()),
            Some(_) | None => None,
        };
        if let (Some(mine), Some(theirs)) = (table(units), table(template)) {
            let both = mine
                .entries
                .iter()
                .filter(|entry| theirs.entry(&entry.key).is_some());
            found.extend(both.map(|entry| at(entry.line)));
        }
    }
    let said = |key: &str| units.entry(key).or_else(|| template.entry(key));
    let says =
        |key: &str, word: &str| said(key).is_some_and(|entry| entry.value == Value::text(word));
    if let Some(possible) = said("possible")
        && says("mode", "report")
        && says("possible", "hold")
    {
        found.push(Fault {
            line: possible.line,
            wrong: Wrong::PossibleUnderReport,
        });
    }
    found
}

/// Returns `document`'s templates, and `units`, its `[[units]]` read, each
/// with what its template gives it (14.2 of the rules page).
pub(super) fn read(document: &Table, units: Vec<(&Table, Units)>) -> (Vec<Units>, Vec<Template>) {
    let declared = declared(document);
    let mut templates: Vec<Template> = declared
        .iter()
        .map(|(name, table, line)| Template {
            name: (*name).to_owned(),
            given: ["forbid", "acyclic"]
                .into_iter()
                .flat_map(|key| {
                    table
                        .tables(key)
                        .into_iter()
                        .filter_map(move |form| given(key, form))
                })
                .collect(),
            limits: limits(table),
            line: *line,
        })
        .collect();
    for template in &mut templates {
        template.given.sort_by_key(|given| given.line);
    }
    templates.sort_by(|one, other| one.name.cmp(&other.name));
    let units = units
        .into_iter()
        .map(|(table, units)| {
            let found = declared
                .iter()
                .find(|(name, ..)| table.text("template") == Some(*name));
            match found {
                Some((name, template, line)) => {
                    merged(document, (table, units), (name, template, *line))
                }
                None => units,
            }
        })
        .collect();
    (units, templates)
}

/// Returns the limits of `template`'s `exceptions`.
fn limits(template: &Table) -> [u64; 4] {
    let Some(Value::Table(limits)) = template.entry("exceptions").map(|entry| &entry.value) else {
        return [0; 4];
    };
    ["reads", "publishes", "layers", "levels"].map(|key| match limits.entry(key) {
        Some(entry) => match entry.value {
            Value::Whole(limit) => u64::try_from(limit).unwrap_or(0),
            Value::Text(_)
            | Value::Boolean(_)
            | Value::List(_)
            | Value::Table(_)
            | Value::Other => 0,
        },
        None => 0,
    })
}

/// Returns `units`, read from `table`, with what the template `name`,
/// declared at `line` as `template`, states beside it.
fn merged(
    document: &Table,
    (table, units): (&Table, Units),
    (name, template, line): (&str, &Table, u32),
) -> Units {
    let own = super::units::units(template);
    let tables = applying(document, name);
    let mut codes: Vec<String> = tables
        .iter()
        .map(|table| matched_code(&super::units::units(table)))
        .collect();
    codes.sort();
    codes.dedup();
    let states = |key| table.entry(key).is_some();
    let or = |mine: Vec<String>, theirs: &[String]| {
        if mine.is_empty() {
            theirs.to_vec()
        } else {
            mine
        }
    };
    let worded = |mine: Each<Option<String>>, theirs: &Each<Option<String>>| Each {
        reads: mine.reads.or_else(|| theirs.reads.clone()),
        publishes: mine.publishes.or_else(|| theirs.publishes.clone()),
        layers: mine.layers.or_else(|| theirs.layers.clone()),
        levels: mine.levels.or_else(|| theirs.levels.clone()),
        exhaustive: mine.exhaustive.or_else(|| theirs.exhaustive.clone()),
    };
    let said = |key: &str| table.entry(key).or_else(|| template.entry(key));
    let says =
        |key: &str, word: &str| said(key).is_some_and(|entry| entry.value == Value::text(word));
    let inherited = Inherited {
        name: name.to_owned(),
        line,
        code: codes.join(", "),
        homes: homes_of(document, name),
        layers: units.layers.is_empty() && !own.layers.is_empty(),
        exhaustive: !states("exhaustive") && own.exhaustive.is_some(),
        reads: own.reads.len(),
        publishes: own.publishes.len(),
        publishes_to: own.publishes_to.len(),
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
        mechanisms: Each {
            reads: or(mechanisms.reads, &own.mechanisms.reads),
            publishes: or(mechanisms.publishes, &own.mechanisms.publishes),
            layers: or(mechanisms.layers, &own.mechanisms.layers),
            levels: or(mechanisms.levels, &own.mechanisms.levels),
            exhaustive: Vec::new(),
        },
        reads: [own.reads.clone(), units.reads].concat(),
        publishes: [own.publishes.clone(), units.publishes].concat(),
        publishes_to: [own.publishes_to.clone(), units.publishes_to].concat(),
        open: if states("open") { units.open } else { own.open },
        exhaustive: if states("exhaustive") {
            units.exhaustive
        } else {
            own.exhaustive.clone()
        },
        mode: match (says("mode", "report"), says("possible", "hold")) {
            (true, _) => Mode::Report,
            (false, true) => Mode::HoldPossible,
            (false, false) => Mode::Hold,
        },
        why: worded(units.why, &own.why),
        fix: worded(units.fix, &own.fix),
        inherited: Some(inherited),
        ..units
    }
}

/// Returns what of `template` names nothing in every unit of the
/// `[[units]]` of `declarations` that apply it, of the units `made` on
/// `head`, whose units are named `every`: each of its layers, its texts of
/// `reads`, `publishes` and its entries with a `to`, of its
/// `exhaustive.except`, and each path or unit of a rule that it gives;
/// none where those `[[units]]` make no unit (14.6).
pub(super) fn of_template(
    template: &Template,
    declarations: &Declarations,
    (made, head): (&[(Unit, Option<usize>)], &Head<'_>),
    every: &BTreeSet<&str>,
) -> Vec<Found> {
    let applying: Vec<usize> = declarations
        .units
        .iter()
        .enumerate()
        .filter(|(_, units)| {
            units
                .inherited
                .as_ref()
                .is_some_and(|inherited| inherited.name == template.name)
        })
        .map(|(at, _)| at)
        .collect();
    let units: Vec<&String> = made
        .iter()
        .filter(|(_, of)| of.is_some_and(|of| applying.contains(&of)))
        .map(|(unit, _)| &unit.path)
        .collect();
    let first = applying.first().and_then(|at| declarations.units.get(*at));
    let (Some(first), Some(inherited)) = (first, first.and_then(|units| units.inherited.as_ref()))
    else {
        return Vec::new();
    };
    if units.is_empty() {
        return Vec::new();
    }
    let nothing = |line: u32, pattern: String| Found {
        line,
        code: inherited.code.clone(),
        says: Says::MatchesNothing(pattern),
    };
    let echo = |text: &String| echoed(text, &inherited.homes);
    let mut found = Vec::new();
    if inherited.layers {
        let layers = first.layers.iter().flat_map(|level| &level.members);
        for layer in layers {
            let anywhere = units
                .iter()
                .any(|unit| head.places.contains_key(&format!("{unit}/{layer}")));
            if !anywhere {
                found.push(nothing(inherited.line, echo(layer)));
            }
        }
    }
    let reads = first.reads.iter().take(inherited.reads);
    let publishes = first.publishes.iter().take(inherited.publishes);
    let to = first.publishes_to.iter().take(inherited.publishes_to);
    let to = to.flat_map(|(path, to)| std::iter::once(path).chain(to));
    for text in reads.chain(publishes).chain(to) {
        let any = units.iter().any(|unit| {
            selector::read(text, unit).is_ok_and(|set| names_any(&set, head.paths, every))
        });
        if !any {
            found.push(nothing(inherited.line, echo(text)));
        }
    }
    if inherited.exhaustive {
        let mut children: BTreeSet<String> = BTreeSet::new();
        for unit in &units {
            let prefix = format!("{unit}/");
            let below = head
                .places
                .keys()
                .filter_map(|path| path.strip_prefix(&prefix));
            children.extend(below.filter(|rest| !rest.contains('/')).map(str::to_owned));
        }
        for text in first.exhaustive.iter().flatten() {
            if !children.contains(text.trim_matches('/')) {
                found.push(nothing(inherited.line, echo(text)));
            }
        }
    }
    for given in &template.given {
        let lacking = given.unmatched(&units, (head.paths, every), &inherited.homes);
        found.extend(
            lacking
                .into_iter()
                .map(|pattern| nothing(given.line, pattern)),
        );
    }
    found
}
