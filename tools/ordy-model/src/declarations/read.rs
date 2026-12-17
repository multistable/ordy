// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that a configuration declares, and the rules that a check judges with them (section 12 of `docs/spec/rules.md`, section 3 of `docs/spec/documents.md`).

use std::collections::BTreeSet;

use crate::graph::{Followed, IMPORT_STATEMENT, Kind, Point};
use crate::rules::{Forbids, Form, Grain, Rule, Subject, Universe};
use crate::selector::Selector;

use super::document::Table;
use super::faults::{Fault, faults, set, universe};
use super::keys::DEFAULTS;
use super::local::Local;
use super::templates::Template;
use super::units::Units;

/// What a rule does with its new breaches (12.6 of the rules page).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mode {
    /// It refuses nothing.
    Report,
    /// It refuses a change that makes a certain one.
    Hold,
    /// It refuses a change that makes either.
    HoldPossible,
}

/// A rule that a check judges, with what is declared beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    /// The rule.
    pub rule: Rule,
    /// What it does with its new breaches.
    pub mode: Mode,
    /// Why it holds, in its author's words.
    pub why: Option<String>,
    /// What to do with a breach, in its author's words.
    pub fix: Option<String>,
    /// The line at which the configuration declares it; none for a default.
    pub line: Option<u32>,
    /// The local file that declares it, where one does: none of the root's.
    pub file: Option<String>,
}

/// What a configuration declares.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declarations {
    /// The ids of the default rules that it declines.
    pub declined: BTreeSet<String>,
    /// Its rules, in the order of their lines.
    pub rules: Vec<Declaration>,
    /// What it declares of units, in the order of their lines, each with
    /// what its template gives it.
    pub units: Vec<Units>,
    /// Its templates, in the order of their names.
    pub templates: Vec<Template>,
    /// The local files, in the order of their paths.
    pub locals: Vec<Local>,
    /// Its exceptions and accepts, in the order of their lines (16.1).
    pub asides: Vec<super::aside::Aside>,
}

/// Returns what `document`, a configuration's top, declares.
///
/// # Errors
///
/// Returns every fault of the text, where it has one.
pub fn read(document: &Table) -> Result<Declarations, BTreeSet<Fault>> {
    let found = faults(document);
    if !found.is_empty() {
        return Err(found);
    }
    let mut rules: Vec<Declaration> = ["forbid", "acyclic"]
        .into_iter()
        .flat_map(|name| document.tables(name).into_iter().filter_map(declared))
        .collect();
    rules.sort_by_key(|declaration| declaration.line);
    let units = document
        .tables("units")
        .into_iter()
        .map(|table| (table, super::units::units(table)))
        .collect();
    let (units, templates) = super::templates::read(document, units);
    Ok(Declarations {
        declined: document
            .texts("decline")
            .into_iter()
            .map(str::to_owned)
            .collect(),
        rules,
        units,
        templates,
        locals: Vec::new(),
        asides: super::aside::asides(document, None, ""),
    })
}

/// Returns the rules that a check judges: the defaults that `declarations`
/// declines none of, and then its rules (12.8 of the rules page).
#[must_use]
pub fn judged(declarations: &Declarations) -> Vec<Declaration> {
    defaults()
        .into_iter()
        .filter(|default| !declarations.declined.contains(&default.rule.id))
        .chain(declarations.rules.iter().cloned())
        .collect()
}

/// Returns the two default rules, as section 11 of the rules page states
/// them: no two source files load each other at import by import
/// statements, and no source file writes a missing name. Each is held.
#[must_use]
pub fn defaults() -> Vec<Declaration> {
    let sources = || Subject {
        set: Selector::kind(Kind::Source),
        grain: Grain::Files,
    };
    let forms = [
        (
            Form::Acyclic {
                subject: sources(),
                avoiding: None,
            },
            Followed::naming(Point::AtImport, &[IMPORT_STATEMENT]),
        ),
        (
            Form::Forbid {
                subject: sources(),
                to: Selector::missing(None),
                forbids: Forbids::Naming,
                avoiding: None,
                granted: Vec::new(),
            },
            Followed::up_to(Point::Mentioned),
        ),
    ];
    DEFAULTS
        .iter()
        .zip(forms)
        .map(|(id, (form, followed))| Declaration {
            rule: Rule {
                id: (*id).to_owned(),
                form,
                followed,
                universe: Universe::Sources,
            },
            mode: Mode::Hold,
            why: None,
            fix: None,
            line: None,
            file: None,
        })
        .collect()
}

/// Returns the rule of `table`, a `[[forbid]]` or an `[[acyclic]]` whose
/// text has no fault: a forbid where it names what its members may not
/// reach, and an acyclic rule where it names its members.
fn declared(table: &Table) -> Option<Declaration> {
    let named = |key: &str| table.entry(key).and_then(|entry| set(&entry.value));
    let files = |set: Selector| Subject {
        grain: if set.names_units() {
            Grain::Units
        } else {
            Grain::Files
        },
        set,
    };
    let direct = table.says("direct");
    let form = match (named("from"), named("to"), named("members")) {
        (Some(from), Some(to), _) => Form::Forbid {
            subject: files(from),
            to,
            forbids: if direct {
                Forbids::Naming
            } else {
                Forbids::Reaching
            },
            avoiding: named("avoiding"),
            granted: Vec::new(),
        },
        (_, _, members) => Form::Acyclic {
            subject: files(members?),
            avoiding: named("avoiding"),
        },
    };
    let point = match table.text("when") {
        Some("at-import") => Point::AtImport,
        Some("mentioned") => Point::Mentioned,
        None if direct => Point::Mentioned,
        Some(_) | None => Point::Loaded,
    };
    let named_universe = table
        .entry("universe")
        .and_then(|entry| universe(&entry.value));
    let words = |key: &str| table.text(key).map(str::to_owned);
    Some(Declaration {
        rule: Rule {
            id: words("id")?,
            form,
            followed: Followed::naming(point, &table.texts("mechanisms")),
            universe: match named_universe {
                Some(set) => Universe::Named(set),
                None if table.says("tests") => Universe::WithTests,
                None => Universe::Sources,
            },
        },
        mode: match (table.text("mode"), table.text("possible")) {
            (Some("report"), _) => Mode::Report,
            (_, Some("hold")) => Mode::HoldPossible,
            (_, _) => Mode::Hold,
        },
        why: words("why"),
        fix: words("fix"),
        line: Some(table.line),
        file: None,
    })
}
