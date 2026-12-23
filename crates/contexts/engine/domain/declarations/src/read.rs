// SPDX-License-Identifier: MIT OR Apache-2.0
//! A document read into what it declares: each `[[forbid]]` and each `[[acyclic]]` as a rule, and the default rules that it declines (sections 2 to 5 of `docs/spec/documents.md`, section 12 of `docs/spec/rules.md`).

use graph::{Followed, Point, Selector};
use rules::{
    Declaration, Forbids, Form, Grain, Mode, NO_CYCLE_AT_IMPORT, NO_MISSING_IMPORT, Named, Place,
    Rule, Subject, Universe, defaults,
};

use crate::aside::{Aside, asides};
use crate::document::{Table, Value};
use crate::fault::{Fault, Reason};
use crate::keys::{Keyed, ROOT_ALONE};
use crate::local::Local;
use crate::templates::{Template, applied};
use crate::units::{Units, units};
use crate::values::{At, Faults};

/// The version of the format: the one that a file which states none is of.
pub const VERSION: i64 = 1;

/// The version before it, which is read as [`VERSION`] is.
pub(crate) const BEFORE: i64 = 0;

/// The versions of the format that this version reads.
pub const READ: [i64; 2] = [BEFORE, VERSION];

/// The default rules that a configuration may decline.
pub(crate) const DECLINED: &[&str] = &[NO_CYCLE_AT_IMPORT, NO_MISSING_IMPORT];

/// What a configuration declares.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declarations {
    /// The ids of the default rules that it declines, in the order of the
    /// defaults.
    pub declined: Vec<String>,
    /// The rules that it declares, in the order of their lines.
    pub rules: Vec<Declaration>,
    /// What it declares of units, in the order of their lines, each with
    /// what its template gives it.
    pub units: Vec<Units>,
    /// Its templates, in the order of their names.
    pub templates: Vec<Template>,
    /// The local files beneath the top, in the order of their paths: what
    /// each declares beside the root (section 15 of `docs/spec/rules.md`).
    pub locals: Vec<Local>,
    /// Its exceptions and accepts, in the order of their lines (section 16
    /// of `docs/spec/rules.md`).
    pub asides: Vec<Aside>,
}

impl Declarations {
    /// Returns the rules that a check judges: the default rules that the
    /// configuration does not decline, in their order, and then the rules
    /// that it declares (12.8 of `docs/spec/rules.md`).
    #[must_use]
    pub fn judged(&self) -> Vec<Declaration> {
        defaults()
            .into_iter()
            .filter(|default| !self.declined.contains(&default.rule.id))
            .chain(self.rules.iter().cloned())
            .collect()
    }

    /// Returns whether it declares `aside`, or one that sets aside what it
    /// does, in the root or in a local file, as [`Aside::same`] says: a
    /// standing exception or accept, which a change does not add (16.2,
    /// 16.6 of `docs/spec/rules.md`).
    #[must_use]
    pub fn declares(&self, aside: &Aside) -> bool {
        let locals = self.locals.iter().flat_map(|local| &local.asides);
        self.asides
            .iter()
            .chain(locals)
            .any(|held| held.same(aside))
    }
}

/// Returns what `document`, the configuration's table of the file at `file`,
/// a path from the codebase's top, declares.
///
/// # Errors
///
/// The [`Fault`] on the first line that holds one.
pub fn read(document: &Table, file: &str) -> Result<Declarations, Fault> {
    let mut faults = Faults::default();
    let declarations = top(&mut faults, document, file);
    match faults.first() {
        Some(fault) => Err(fault),
        None => Ok(declarations),
    }
}

/// Reads the configuration's top, `table`. Its key `impact` is the policy
/// of selection, which `docs/spec/impact.md` reads, and its key `roots`
/// the codebase's roots, which [`roots`](crate::roots()) reads alone: each
/// is passed over.
fn top(faults: &mut Faults, table: &Table, file: &str) -> Declarations {
    let at = At {
        keyed: Keyed::Top,
        template: None,
        place: 1,
        table,
    };
    held(faults, at);
    let key = |key| at.key(key);
    versioned(faults, at);
    let declined = key("decline")
        .and_then(|key| faults.among(&key, DECLINED))
        .unwrap_or_default();
    let mut tables: Vec<At<'_>> = Vec::new();
    for (keyed, name) in [(Keyed::Forbid, "forbid"), (Keyed::Acyclic, "acyclic")] {
        let held = key(name).map_or_else(Vec::new, |key| faults.tables(&key));
        let held = held.into_iter().zip(1..);
        tables.extend(held.map(|(table, place)| At {
            keyed,
            template: None,
            place,
            table,
        }));
    }
    tables.sort_by_key(|at| at.table.line);
    same_ids(faults, &tables);
    let matches = key("units").map_or_else(Vec::new, |key| faults.tables(&key));
    let matches: Vec<(At<'_>, Option<Units>)> = matches
        .into_iter()
        .zip(1..)
        .map(|(table, place)| {
            let at = At {
                keyed: Keyed::Units,
                template: None,
                place,
                table,
            };
            (at, units(faults, at, file))
        })
        .collect();
    let (matches, mut templates) = applied(faults, at, file, matches);
    let asides = asides(faults, at, (file, ""));
    templates.sort_by(|one, other| one.name.cmp(&other.name));
    Declarations {
        declined: DECLINED
            .iter()
            .filter(|id| declined.contains(id))
            .map(|&id| id.to_owned())
            .collect(),
        rules: tables
            .into_iter()
            .filter_map(|at| rule(faults, at, file))
            .collect(),
        units: matches,
        templates,
        locals: Vec::new(),
        asides,
    }
}

/// Finds a `format_version` of `at`, a file's top, that this version does
/// not read.
pub(crate) fn versioned(faults: &mut Faults, at: At<'_>) {
    let key = at.key("format_version");
    if let Some(stated) = key.as_ref().and_then(|key| faults.whole(key))
        && !READ.contains(&stated)
    {
        faults.add(key, Reason::Version { stated });
    }
}

/// Finds each key of the table `at` that a table of its kind does not
/// hold, with the key spelled nearest to it, and each that it must hold and
/// does not.
pub(crate) fn held(faults: &mut Faults, at: At<'_>) {
    let (keyed, table) = (at.keyed, at.table);
    for entry in &table.entries {
        let alone = keyed == Keyed::Local && ROOT_ALONE.contains(&entry.key.as_str());
        if alone {
            let key = entry.key.clone();
            faults.push(Reason::RootAlone { key }.at(entry.line));
        } else if !keyed.held(at.template).any(|row| row.name == entry.key) {
            let unknown = Reason::UnknownKey {
                table: keyed,
                path: at.path(&entry.key),
                nearest: at.path(keyed.nearest(at.template, &entry.key)),
            };
            faults.push(unknown.at(entry.line));
        }
    }
    for row in keyed.held(at.template).filter(|row| row.required) {
        if table.entry(row.name).is_none() {
            let key = row.name;
            faults.push(Reason::Lacks { table: keyed, key }.at(table.line));
        }
    }
}

/// Finds each id of `tables`, in the order of their lines, that an earlier
/// one has.
pub(crate) fn same_ids(faults: &mut Faults, tables: &[At<'_>]) {
    let mut seen: Vec<(&str, u32)> = Vec::new();
    for entry in tables.iter().filter_map(|at| at.table.entry("id")) {
        let Value::Text(id) = &entry.value else {
            continue;
        };
        match seen.iter().find(|(held, _)| *held == id.as_str()) {
            Some((_, first)) => {
                let (id, first) = (id.clone(), *first);
                faults.push(Reason::SameId { id, first }.at(entry.line));
            }
            None => seen.push((id, entry.line)),
        }
    }
}

/// Returns the subject of `set`, whose grain is its sort: its units where
/// it names units, and its files otherwise (1.3 and 12.1 of
/// `docs/spec/rules.md`).
pub(crate) fn sorted(set: Selector) -> Subject {
    let grain = if set.names_units() {
        Grain::Units
    } else {
        Grain::Files
    };
    Subject { set, grain }
}

/// Reads the rule that the table `at` of the file at `file` declares; none
/// where a key that it needs is lacking or at fault.
fn rule(faults: &mut Faults, at: At<'_>, file: &str) -> Option<Declaration> {
    held(faults, at);
    let (keyed, table) = (at.keyed, at.table);
    let key = |key| at.key(key);
    let id = key("id").and_then(|key| faults.id(&key));
    let direct = key("direct").filter(|_| keyed == Keyed::Forbid);
    let forbids = match direct.and_then(|key| faults.boolean(&key)) {
        Some(true) => Forbids::Naming,
        Some(false) | None => Forbids::Reaching,
    };
    let form = match keyed {
        Keyed::Top
        | Keyed::Units
        | Keyed::When
        | Keyed::Mechanisms
        | Keyed::Why
        | Keyed::Fix
        | Keyed::Exhaustive
        | Keyed::Layers
        | Keyed::Levels
        | Keyed::Publishes
        | Keyed::Template
        | Keyed::Exceptions
        | Keyed::TemplateForbid
        | Keyed::TemplateAcyclic
        | Keyed::Local
        | Keyed::Exception
        | Keyed::Accept => None,
        Keyed::Forbid => forbid(faults, at, forbids),
        Keyed::Acyclic => {
            let avoiding = key("avoiding").and_then(|key| faults.selector(&key));
            key("members")
                .and_then(|key| faults.selector(&key))
                .map(|set| Form::Acyclic {
                    subject: sorted(set),
                    avoiding,
                })
        }
    };
    let followed = followed(faults, at, forbids);
    let universe = universe(faults, at);
    let mode = mode(faults, at);
    let why = key("why").and_then(|key| faults.words(&key));
    let fix = key("fix").and_then(|key| faults.words(&key));
    Some(Declaration {
        rule: Rule {
            id: id?.to_owned(),
            form: form?,
            followed,
            universe,
        },
        mode,
        why,
        fix,
        place: Some(Place {
            file: file.to_owned(),
            line: table.line,
        }),
    })
}

/// Reads the form of `at`, a `[[forbid]]` that forbids `forbids`.
fn forbid(faults: &mut Faults, at: At<'_>, forbids: Forbids) -> Option<Form> {
    let mut set = |key| at.key(key).and_then(|key| faults.selector(&key));
    let (subject, to, avoiding) = (set("from"), set("to"), set("avoiding"));
    Some(Form::Forbid {
        subject: sorted(subject?),
        to: to?,
        forbids,
        avoiding,
        granted: Vec::new(),
    })
}

/// Reads the edges that the rule of `at` follows: up to the point of its
/// key `when`, or, where it has none, `mentioned` where it judges what its
/// members name, as `forbids` says, and `loaded` where it judges what they
/// load; and of its key `mechanisms`, or of every mechanism (12.3, 12.4).
pub(crate) fn followed(faults: &mut Faults, at: At<'_>, forbids: Forbids) -> Followed {
    let point = at.key("when").and_then(|key| faults.point(&key));
    let mechanisms = at.key("mechanisms").and_then(|key| faults.mechanisms(&key));
    let asked = match forbids {
        Forbids::Naming => Point::Mentioned,
        Forbids::Reaching => Point::Loaded,
    };
    Followed::naming(point.unwrap_or(asked), &mechanisms.unwrap_or_default())
}

/// Reads the files that the rule of `at` judges: the sources, every file
/// where `tests` holds, or the set that `universe` names, and never by both
/// keys (12.5).
fn universe(faults: &mut Faults, at: At<'_>) -> Universe {
    let (tests, named) = (at.key("tests"), at.key("universe"));
    if let (Some(tests), Some(named)) = (&tests, &named) {
        faults.push(Reason::TwoUniverses.at(tests.entry.line.max(named.entry.line)));
    }
    let tests = tests.and_then(|key| faults.boolean(&key));
    let set = named.as_ref().and_then(|key| faults.selector(key));
    match (set.map(Named::of), tests) {
        (Some(Some(named)), _) => Universe::Named(named),
        (Some(None), _) => {
            faults.add(named, Reason::Universe);
            Universe::Sources
        }
        (None, Some(true)) => Universe::WithTests,
        (None, Some(false) | None) => Universe::Sources,
    }
}

/// Reads what the rule of `at` does with its new breaches: it holds the
/// certain ones unless `mode` says `report`, and the possible ones too
/// where `possible` says `hold` (12.6).
pub(crate) fn mode(faults: &mut Faults, at: At<'_>) -> Mode {
    let possible = at.key("possible");
    let holds = at.key("mode").and_then(|key| faults.holds(&key));
    let holds_possible = possible.as_ref().and_then(|key| faults.holds(key));
    match (holds.unwrap_or(true), holds_possible.unwrap_or(false)) {
        (true, true) => Mode::HoldPossible,
        (true, false) => Mode::Hold,
        (false, false) => Mode::Report,
        (false, true) => {
            faults.add(possible, Reason::PossibleUnderReport);
            Mode::Report
        }
    }
}
