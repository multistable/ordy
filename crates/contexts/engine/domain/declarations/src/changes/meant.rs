// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a key of a rule, a `[[units]]` or a template means on one side, as the check's reader made it there, a key left out filled in as that reader fills it in: a forbid's point by its own `direct`, a key of a `[[units]]` by its template, a point of a `[[units]]` `loaded`, its name the parts that the `*` of its match stand for (3.12 of `docs/spec/check.md`).

use graph::{Followed, MECHANISMS, Point};
use rules::{Declaration, Forbids, Form, Mode, Universe};

use crate::templates::{Given, Judges, Limits, Sets, Template};
use crate::units::{Level, Mechanisms, Units};

/// What one side's reader made of a rule, a `[[units]]` or a template.
#[derive(Clone, Copy, Debug)]
pub(super) enum Meant<'d> {
    /// A rule: the configuration's, a template's or a local file's.
    Rule(Ruled<'d>),
    /// A `[[units]]`, with what its template gives it, or a template's own
    /// keys, read as a `[[units]]`'s; with the limits of its `exceptions`.
    Units(&'d Units, Limits),
}

/// What a rule's keys mean, where no value as written says it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ruled<'d> {
    /// What a forbid forbids; none of an acyclic rule.
    forbids: Option<Forbids>,
    /// The edges that it follows.
    followed: &'d Followed,
    /// Whether it judges the tests too.
    tests: bool,
    /// What it does with its new breaches.
    mode: Mode,
    /// How many exceptions each unit's rule may have.
    limit: u64,
}

impl<'d> Meant<'d> {
    /// Returns what the reader made of the configuration's rule
    /// `declaration`.
    pub(super) fn declared(declaration: &'d Declaration) -> Self {
        let rule = &declaration.rule;
        let forbids = match &rule.form {
            Form::Forbid { forbids, .. } => Some(*forbids),
            Form::Acyclic { .. } => None,
        };
        Self::Rule(Ruled {
            forbids,
            followed: &rule.followed,
            tests: rule.universe == Universe::WithTests,
            mode: declaration.mode,
            limit: 0,
        })
    }

    /// Returns what the reader made of the rule `given`, which a template
    /// or a local file gives.
    pub(super) fn given(given: &'d Given) -> Self {
        let forbids = match &given.sets {
            Sets::Forbid { forbids, .. } => Some(*forbids),
            Sets::Acyclic { .. } => None,
        };
        Self::Rule(Ruled {
            forbids,
            followed: &given.followed,
            tests: given.judges == Judges::WithTests,
            mode: given.mode,
            limit: given.limit,
        })
    }

    /// Returns what the reader made of the `[[units]]` `units`.
    pub(super) fn units(units: &'d Units) -> Self {
        Self::Units(units, Limits::default())
    }

    /// Returns what the reader made of the template `template`.
    pub(super) const fn template(template: &'d Template) -> Self {
        Self::Units(&template.keys, template.limits)
    }

    /// Returns whether its key `key` means on its side what `other`'s does
    /// on the other's; none of a key whose value alone says what it means,
    /// a set's texts, a template's name, which their normal form compares.
    pub(super) fn same(self, other: Self, key: &str) -> Option<bool> {
        match (self, other) {
            (Self::Rule(one), Self::Rule(other)) => rule(key, one, other),
            (Self::Units(one, ours), Self::Units(other, theirs)) => {
                units(key, (one, ours), (other, theirs))
            }
            (Self::Rule(_), Self::Units(..)) | (Self::Units(..), Self::Rule(_)) => None,
        }
    }
}

/// Returns whether the key `key` of the rule `one` means what it does of
/// `other`, where its value alone does not say it.
fn rule(key: &str, one: Ruled<'_>, other: Ruled<'_>) -> Option<bool> {
    Some(match key {
        "direct" => one.forbids == other.forbids,
        "when" => one.followed.point() == other.followed.point(),
        "mechanisms" => labels(one.followed.labels()) == labels(other.followed.labels()),
        "tests" => one.tests == other.tests,
        "mode" | "possible" => moded(key, one.mode, other.mode),
        "exceptions" => one.limit == other.limit,
        _ => return None,
    })
}

/// Returns whether the key `key` of the `[[units]]` or the template `one`,
/// with the limits `ours`, means what it does of `other`, with `theirs`,
/// where its value alone does not say it.
fn units(
    key: &str,
    (one, ours): (&Units, Limits),
    (other, theirs): (&Units, Limits),
) -> Option<bool> {
    Some(match key {
        "exceptions" => ours == theirs,
        "name" => named(one) == named(other),
        "layers" => levels(&one.layers) == levels(&other.layers),
        "levels" => levels(&one.levels) == levels(&other.levels),
        "when" => whens(one) == whens(other),
        "mechanisms" => mechanisms(&one.mechanisms) == mechanisms(&other.mechanisms),
        "open" => one.open == other.open,
        "exhaustive" => exhaustive(one) == exhaustive(other),
        "mode" | "possible" => moded(key, one.mode, other.mode),
        _ => return None,
    })
}

/// Returns whether `key`, `mode` or `possible`, says the same of the modes
/// `one` and `other`: whether new certain breaches hold, or possible ones.
fn moded(key: &str, one: Mode, other: Mode) -> bool {
    let holds = |mode: Mode| {
        if key == "mode" {
            mode != Mode::Report
        } else {
            mode == Mode::HoldPossible
        }
    };
    holds(one) == holds(other)
}

/// Returns `labels` as the set of mechanisms that they name: none where
/// they name every one, as naming none does (12.4 of `docs/spec/rules.md`).
fn labels<'l>(labels: impl Iterator<Item = &'l str>) -> Vec<&'l str> {
    let mut labels: Vec<&str> = labels.collect();
    if MECHANISMS.iter().all(|label| labels.contains(label)) {
        labels.clear();
    }
    labels.sort_unstable();
    labels.dedup();
    labels
}

/// Returns the labels that each structural rule of `mechanisms` follows,
/// as [`labels`] gives them.
fn mechanisms(held: &Mechanisms) -> [Vec<&str>; 4] {
    let each = [&held.layers, &held.levels, &held.reads, &held.publishes];
    each.map(|labels_of| labels(labels_of.iter().copied()))
}

/// Returns `levels`, top first, each as its members' set and whether they
/// may load each other.
fn levels(levels: &[Level]) -> Vec<(Vec<&str>, bool)> {
    let mut each = Vec::new();
    for level in levels {
        let mut members: Vec<&str> = level.members.iter().map(String::as_str).collect();
        members.sort_unstable();
        each.push((members, level.open));
    }
    each
}

/// Returns the points of the rules of the layers and of the level of
/// `units`, each `loaded` where it states none (13.8 of
/// `docs/spec/rules.md`).
fn whens(units: &Units) -> [Point; 2] {
    [units.when_layers, units.when_levels].map(|point| point.unwrap_or(Point::Loaded))
}

/// Returns the paths inside each unit of `units` that need no layer, as a
/// set, where they are exhaustive.
fn exhaustive(units: &Units) -> Option<Vec<&str>> {
    let paths = units.exhaustive.as_ref()?.iter().map(String::as_str);
    let mut paths: Vec<&str> = paths.collect();
    paths.sort_unstable();
    Some(paths)
}

/// Returns the pattern that names the units of `units`: its `name`, or,
/// where it states none, a `*` for each that every path of its match
/// holds, joined by `/`, which names each unit as no `name` does (13.2 of
/// `docs/spec/rules.md`); none where its paths hold `**` or unlike counts.
fn named(units: &Units) -> Option<String> {
    if units.name.is_some() {
        return units.name.clone();
    }
    let stars = |path: &String| (!path.contains("**")).then(|| path.matches('*').count());
    let counts = units
        .matched
        .iter()
        .map(stars)
        .collect::<Option<Vec<_>>>()?;
    let first = *counts.first()?;
    let alike = first > 0 && counts.iter().all(|count| *count == first);
    alike.then(|| vec!["*"; first].join("/"))
}
