// SPDX-License-Identifier: MIT OR Apache-2.0
//! A local file given to the unit whose folder it stands in: its grants after the unit's own, its rules `<unit>/<id>`, and what of it names nothing, or nothing in its unit; and a local file in a folder that is no unit (15.1 to 15.4 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use graph::Selector;
use rules::{Declaration, Place};

use crate::findings::{Emptied, Of};
use crate::places::{echoed, names_any};
use crate::resolve::{Attached, Found, Refused, Resolved, SAME_NAME, Says, Unit};
use crate::units::Units;

use super::{Local, Within};

/// Where a local file's grants stand among those of its unit: the file,
/// its folder, and how many texts of `reads`, of `publishes` and entries
/// with a `to` the unit's template and table state before them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beside {
    /// The file, at its first line.
    pub place: Place,
    /// Its folder, from the top.
    pub folder: String,
    /// How many texts of `reads` come before its own.
    pub reads: usize,
    /// How many texts of `publishes` come before its own.
    pub publishes: usize,
    /// How many entries with a `to` come before its own.
    pub publishes_to: usize,
}

/// Returns `texts`, each with its line, as borrowed texts.
fn lined(texts: &[(u32, String)]) -> Vec<(u32, &str)> {
    texts
        .iter()
        .map(|(line, text)| (*line, text.as_str()))
        .collect()
}

/// Returns the finding of `local`, which stands in a folder that is no
/// unit: of its folder, at its first line (15.1 of `docs/spec/rules.md`).
fn not_a_unit(local: &Local) -> Found {
    let folder = Selector::written_path(&local.folder);
    Found {
        place: local.place(),
        code: folder.clone(),
        says: Says::NotAUnit(folder),
        why: None,
        fix: None,
        alone: Emptied::Nothing,
    }
}

/// The head as a local file's texts are weighed on it: its paths in their
/// order, its paths as they are given, and the names of every unit made.
pub(crate) type Weighed<'w> = (&'w [&'w str], &'w [&'w str], &'w BTreeSet<&'w str>);

/// Returns the paths of the files of `unit` among `paths`, as they are
/// given, in their order.
fn owned<'p>(unit: &Unit, paths: &[&'p str]) -> Vec<&'p str> {
    let mut own: Vec<&str> = unit
        .files
        .iter()
        .filter_map(|at| paths.get(*at).copied())
        .collect();
    own.sort_unstable();
    own
}

/// Returns the findings of each text of `local` that names nothing, as
/// `names` says, each at its line, with what taking out every such text of
/// its key would leave empty.
fn naming_nothing(local: &Local, names: &impl Fn(&str) -> bool) -> Vec<Found> {
    let homes = vec![local.folder.clone()];
    let code = Selector::written_path(&local.folder);
    let mut found = Vec::new();
    let mut nothing = |of: Of, texts: &[(u32, &str)]| {
        let none = texts.iter().all(|(_, text)| !names(text));
        let alone = if none { Emptied::Key } else { Emptied::Nothing };
        for (line, text) in texts.iter().filter(|(_, text)| !names(text)) {
            found.push(Found {
                place: Place {
                    file: local.file.clone(),
                    line: *line,
                },
                code: code.clone(),
                says: Says::MatchesNothing(of, echoed(text, &homes)),
                why: None,
                fix: None,
                alone,
            });
        }
    };
    nothing(Of::Reads, &lined(&local.reads));
    nothing(Of::Publishes, &lined(&local.publishes));
    for entry in &local.publishes_to {
        nothing(Of::Path, &[(entry.line, entry.path.as_str())]);
        let to: Vec<(u32, &str)> = entry
            .to
            .iter()
            .map(|to| (entry.line, to.as_str()))
            .collect();
        nothing(Of::To, &to);
    }
    found
}

/// Returns `units`, which declares `unit`, with the grants of `local`, the
/// file in its folder, after its own, a text of `publishes` or a `path`
/// that names no file of the unit left out; its rules, made for the unit;
/// and the findings of its texts: one that names nothing on the head, and
/// one of `publishes` that names nothing in the unit, which speaks of no
/// pair with an end there (15.2 to 15.4 of `docs/spec/rules.md`).
fn beside(
    units: Option<&Units>,
    unit: &Unit,
    local: &Local,
    (sorted, paths, every): Weighed<'_>,
) -> (Option<Units>, Vec<Declaration>, Vec<Found>) {
    let homes = vec![local.folder.clone()];
    let own = owned(unit, paths);
    let read = |text: &str| Selector::read(text, &unit.path).ok();
    let names = |text: &str| read(text).is_some_and(|set| names_any(&set, sorted, every));
    let outside = |text: &str| {
        let inside = read(text).is_some_and(|set| names_any(&set, &own, every));
        (names(text) && !inside).then(|| echoed(text, &homes))
    };
    let mut found = naming_nothing(local, &names);
    let mut tell = |line: u32, echo: String| {
        found.push(Found {
            place: Place {
                file: local.file.clone(),
                line,
            },
            code: Selector::written_path(&local.folder),
            says: Says::Outside(Some(echo), unit.name.clone()),
            why: None,
            fix: None,
            alone: Emptied::Nothing,
        });
    };
    let mut publishes = Vec::new();
    for (line, text) in &local.publishes {
        match outside(text) {
            Some(echo) => tell(*line, echo),
            None => publishes.push((*line, text.clone())),
        }
    }
    let mut publishes_to = Vec::new();
    for entry in &local.publishes_to {
        match outside(&entry.path) {
            Some(echo) => tell(entry.line, echo),
            None => publishes_to.push(entry.clone()),
        }
    }
    let rules = local
        .given
        .iter()
        .filter_map(|given| given.made(&unit.name, &unit.path))
        .collect();
    let merged = units.map(|units| {
        let mut merged = units.clone();
        merged.beside = Some(Beside {
            place: local.place(),
            folder: local.folder.clone(),
            reads: units.reads.len(),
            publishes: units.publishes.len(),
            publishes_to: units.publishes_to.len(),
        });
        for (line, text) in &local.reads {
            merged.reads.push(text.clone());
            merged.reads_at.push(*line);
        }
        for (line, text) in publishes {
            merged.publishes.push(text);
            merged.publishes_at.push(line);
        }
        merged.publishes_to.extend(publishes_to);
        merged
    });
    (merged, rules, found)
}

/// Adds to `resolved` and `found` what `local`, the local file of `unit`,
/// whose match's declaration is `units` where it is a match's, adds to it on
/// the head `weighed`: its rules, judged on no graph where the unit's rules
/// are, as `tangled` says, each speaking for the unit; the findings of its
/// texts; and the file with its unit, rules and grants. Returns the unit's
/// declaration with the file's grants, where the unit has one.
pub(crate) fn added(
    unit: &Unit,
    (units, local): (Option<&Units>, Option<&Local>),
    (weighed, tangled): (Weighed<'_>, bool),
    (resolved, found): (&mut Resolved, &mut Vec<Found>),
) -> Option<Units> {
    let local = local?;
    let (merged, rules, told) = beside(units, unit, local, weighed);
    found.extend(told);
    resolved.locals.push(Attached {
        file: local.file.clone(),
        units: vec![unit.name.clone()],
        rules: rules.iter().map(|rule| rule.rule.id.clone()).collect(),
        grants: local.grants(),
    });
    for rule in rules {
        if tangled {
            resolved.refused.push(Refused {
                declaration: rule,
                unit: unit.name.clone(),
                why: SAME_NAME.to_owned(),
            });
        } else {
            resolved.within.push(Within {
                rule: rule.rule.id.clone(),
                unit: unit.name.clone(),
                given: None,
            });
            resolved.declared.push(rule);
        }
    }
    merged
}

/// Adds to `resolved` and `found` each local file of `declarations` whose
/// folder is none of `homes`, the paths of the units made: told
/// `not_a_unit`, and named with no unit (15.1 of `docs/spec/rules.md`).
pub(crate) fn unplaced(
    declarations: &crate::read::Declarations,
    homes: &BTreeSet<&str>,
    (resolved, found): (&mut Resolved, &mut Vec<Found>),
) {
    for local in &declarations.locals {
        if !homes.contains(local.folder.as_str()) {
            found.push(not_a_unit(local));
            resolved.locals.push(Attached {
                file: local.file.clone(),
                units: Vec::new(),
                rules: Vec::new(),
                grants: local.grants(),
            });
        }
    }
}
