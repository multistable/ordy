// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a `[[units]]` may state beside its template: only what tightens the template's value, stated or left at its default, each read from 14.2 of `docs/spec/rules.md`.

use crate::graph::Point;

use super::document::{Table, Value};
use super::faults::{Fault, Wrong};
use super::keys::MECHANISMS;
use super::units::Units;

/// Returns whether the `exhaustive` of `mine` loosens that of `theirs`:
/// none where the template's is one, or one that excepts a child that the
/// template's does not.
fn wider(mine: &Units, theirs: &Units) -> bool {
    let Some(held) = &theirs.exhaustive else {
        return false;
    };
    let trimmed = |path: &String| path.trim_matches('/').to_owned();
    let held: Vec<String> = held.iter().map(trimmed).collect();
    mine.exhaustive
        .as_ref()
        .is_none_or(|except| except.iter().map(trimmed).any(|path| !held.contains(&path)))
}

/// Returns how much a point counts: a later point counts more edges.
fn rank(point: Point) -> u8 {
    match point {
        Point::AtImport => 0,
        Point::Loaded => 1,
        Point::Mentioned => 2,
    }
}

/// Returns the faults of `units`, a `[[units]]` that applies `template`
/// (14.2 of the rules page): `layers` that both state; each key that the
/// unit states and that loosens the template's, stated or left at its
/// default: `mode` or `possible` from `hold` to `report`, a point of `when`
/// before the template's, `loaded` where it states none, `mechanisms` that
/// lack one of the template's, every one where it states none,
/// `open = true` beside a closed template, and an `exhaustive` that excepts
/// a child that the template's does not, or none where the template's is
/// one; and a `possible = "hold"` that one states under the other's
/// `mode = "report"`, at the line of `possible`.
pub(super) fn loosened(units: &Table, template: &Table) -> Vec<Fault> {
    let at = |line, wrong| Fault { line, wrong };
    let mut found = Vec::new();
    if let (Some(entry), Some(_)) = (units.entry("layers"), template.entry("layers")) {
        found.push(at(entry.line, Wrong::Replaces));
    }
    let (mine, theirs) = (super::units::units(units), super::units::units(template));
    let says = |table: &Table, key: &str, word: &str| table.text(key) == Some(word);
    if let Some(entry) = units.entry("mode")
        && says(units, "mode", "report")
        && !says(template, "mode", "report")
    {
        found.push(at(entry.line, Wrong::Loosens));
    }
    if let Some(entry) = units.entry("possible")
        && says(units, "possible", "report")
        && says(template, "possible", "hold")
    {
        found.push(at(entry.line, Wrong::Loosens));
    }
    let inner = |key: &str, kind: &str| match units.entry(key).map(|entry| &entry.value) {
        Some(Value::Table(held)) => held.entry(kind).map(|entry| entry.line),
        Some(_) | None => None,
    };
    let when = [
        ("layers", mine.when_layers, theirs.when_layers),
        ("levels", mine.when_levels, theirs.when_levels),
    ];
    for (kind, point, held) in when {
        if let (Some(point), Some(line)) = (point, inner("when", kind))
            && rank(point) < rank(held.unwrap_or(Point::Loaded))
        {
            found.push(at(line, Wrong::Loosens));
        }
    }
    let labels = [
        ("layers", &mine.mechanisms.layers, &theirs.mechanisms.layers),
        ("levels", &mine.mechanisms.levels, &theirs.mechanisms.levels),
        ("reads", &mine.mechanisms.reads, &theirs.mechanisms.reads),
        (
            "publishes",
            &mine.mechanisms.publishes,
            &theirs.mechanisms.publishes,
        ),
    ];
    for (kind, stated, held) in labels {
        let every: Vec<String> = if held.is_empty() {
            MECHANISMS.iter().map(|label| (*label).to_owned()).collect()
        } else {
            held.clone()
        };
        if let Some(line) = inner("mechanisms", kind)
            && !stated.is_empty()
            && !every.iter().all(|label| stated.contains(label))
        {
            found.push(at(line, Wrong::Loosens));
        }
    }
    if let Some(entry) = units.entry("open")
        && mine.open
        && !theirs.open
    {
        found.push(at(entry.line, Wrong::Loosens));
    }
    if let Some(entry) = units.entry("exhaustive")
        && wider(&mine, &theirs)
    {
        found.push(at(entry.line, Wrong::Loosens));
    }
    let said = |key: &str| units.entry(key).or_else(|| template.entry(key));
    let holds =
        |key: &str, word: &str| said(key).is_some_and(|entry| entry.value == Value::text(word));
    if let Some(possible) = said("possible")
        && holds("mode", "report")
        && holds("possible", "hold")
    {
        found.push(at(possible.line, Wrong::PossibleUnderReport));
    }
    found
}
