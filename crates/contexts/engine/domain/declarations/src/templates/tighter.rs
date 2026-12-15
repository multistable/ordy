// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a `[[units]]` may state beside its template: only what tightens the template's value, stated or left at its default, and never `layers` that the template states too (14.2 of `docs/spec/rules.md`).

use graph::{MECHANISMS, Point};

use crate::document::Value;
use crate::fault::{Reason, Templated};
use crate::keys::Keyed;
use crate::units::{Mechanisms, Units};
use crate::values::{At, Faults};

/// Returns how much `point` counts: a later point counts more edges.
const fn rank(point: Point) -> u8 {
    match point {
        Point::AtImport => 0,
        Point::Loaded => 1,
        Point::Mentioned => 2,
    }
}

/// Returns the name of `point`, as a key writes it.
const fn named(point: Point) -> &'static str {
    match point {
        Point::AtImport => "at-import",
        Point::Loaded => "loaded",
        Point::Mentioned => "mentioned",
    }
}

/// Returns whether `key` of the table `at` says `word`.
fn says(at: At<'_>, key: &str, word: &str) -> bool {
    at.key(key)
        .is_some_and(|key| matches!(&key.entry.value, Value::Text(text) if text == word))
}

/// Returns the line of `inner`, a key of the table that `key` of `at` holds.
fn line_of(at: At<'_>, key: &str, inner: &str) -> Option<u32> {
    match at.table.entry(key).map(|entry| &entry.value) {
        Some(Value::Table(table)) => table.entry(inner).map(|entry| entry.line),
        Some(_) | None => None,
    }
}

/// Finds each key that the `[[units]]` of `at`, read as `units`, states
/// beside its template, the table `template` named `name`, read as `own`,
/// that loosens what the template says of it, stated or left at its
/// default: `mode` and `possible` from `hold` to `report`; a point of
/// `when` before the template's, `loaded` by default; `mechanisms` that
/// lack one of the template's, every mechanism by default; `open = true`
/// beside a closed template; and an `exhaustive` that excepts a child that
/// the template's does not, or is none where the template's is one. And
/// finds `layers` that both state (14.2 of `docs/spec/rules.md`).
pub(super) fn loosened(
    faults: &mut Faults,
    (at, units): (At<'_>, &Units),
    (template, own): (At<'_>, &Units),
    name: &str,
) {
    let entry = |key: &str| at.table.entry(key).map(|entry| entry.line);
    if let (Some(line), Some(_)) = (entry("layers"), template.table.entry("layers")) {
        let reason = Templated::Replaces {
            key: at.path("layers"),
            template: name.to_owned(),
        };
        faults.push(Reason::Template(reason).at(line));
    }
    let mut loosens = |key: String, line: u32, value: String| {
        let template = name.to_owned();
        let reason = Templated::Loosens {
            key,
            template,
            value,
        };
        faults.push(Reason::Template(reason).at(line));
    };
    if let Some(line) = entry("mode")
        && says(at, "mode", "report")
        && !says(template, "mode", "report")
    {
        loosens(at.path("mode"), line, "hold".to_owned());
    }
    if let Some(line) = entry("possible")
        && says(at, "possible", "report")
        && says(template, "possible", "hold")
    {
        loosens(at.path("possible"), line, "hold".to_owned());
    }
    let when = [
        ("layers", units.when_layers, own.when_layers),
        ("levels", units.when_levels, own.when_levels),
    ];
    for (key, mine, theirs) in when {
        let theirs = theirs.unwrap_or(Point::Loaded);
        if let (Some(mine), Some(line)) = (mine, line_of(at, "when", key))
            && rank(mine) < rank(theirs)
        {
            let path = Keyed::When.path(None, at.place, key);
            loosens(path, line, named(theirs).to_owned());
        }
    }
    for (key, mine, theirs) in labels(&units.mechanisms, &own.mechanisms) {
        let every = if theirs.is_empty() {
            MECHANISMS.as_slice()
        } else {
            theirs
        };
        if let Some(line) = line_of(at, "mechanisms", key)
            && !mine.is_empty()
            && !every.iter().all(|label| mine.contains(label))
        {
            let value = if theirs.is_empty() {
                "every mechanism".to_owned()
            } else {
                theirs.join("`, `")
            };
            let path = Keyed::Mechanisms.path(None, at.place, key);
            loosens(path, line, value);
        }
    }
    if let Some(line) = entry("open")
        && units.open
        && !own.open
    {
        loosens(at.path("open"), line, "false".to_owned());
    }
    if let (Some(line), Some(value)) = (entry("exhaustive"), wider(units, own)) {
        loosens(at.path("exhaustive"), line, value);
    }
}

/// Returns what the template's `exhaustive`, read as `own`, says, where
/// the unit's, read as `units`, loosens it: none, where the template's is
/// one, or one that excepts a child that the template's does not.
fn wider(units: &Units, own: &Units) -> Option<String> {
    let theirs = own.exhaustive.as_ref()?;
    let trimmed = |path: &String| path.trim_matches('/').to_owned();
    let held: Vec<String> = theirs.iter().map(trimmed).collect();
    let wider = units
        .exhaustive
        .as_ref()
        .is_none_or(|mine| mine.iter().map(trimmed).any(|path| !held.contains(&path)));
    wider.then(|| {
        if held.is_empty() {
            "true".to_owned()
        } else {
            format!("{{ except = [\"{}\"] }}", held.join("\", \""))
        }
    })
}

/// Returns the labels of each kind of structural rule, the unit's beside
/// the template's, each by its key.
fn labels<'m>(
    mine: &'m Mechanisms,
    theirs: &'m Mechanisms,
) -> [(&'static str, &'m [&'static str], &'m [&'static str]); 4] {
    [
        ("layers", &mine.layers, &theirs.layers),
        ("levels", &mine.levels, &theirs.levels),
        ("reads", &mine.reads, &theirs.reads),
        ("publishes", &mine.publishes, &theirs.publishes),
    ]
}
