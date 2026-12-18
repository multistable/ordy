// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that a template gives each unit: each read from a `[[templates.<name>.forbid]]` or a `[[templates.<name>.acyclic]]` with no fault, made for one unit as `<unit>/<id>` with its texts read from the unit's folder, and what of it names nothing in every unit, each read from 14.4 to 14.6 of `docs/spec/rules.md`.

use std::collections::BTreeSet;

use crate::graph::{Followed, Point};
use crate::rules::{Forbids, Form, Grain, Plain, Rule, Subject, Universe};
use crate::selector::{self, Selector};

use super::document::{Table, Value};
use super::places::{names_any, standing, written_path, written_unit};
use super::read::{Declaration, Mode};

/// A rule that a template gives each unit: its id, its sets as written,
/// what it follows and judges, its mode, its words, its limit and its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    /// Its id.
    pub id: String,
    /// Its sets, as written: of a forbid, `from`, `to` and `avoiding`, and
    /// whether it judges names; of an acyclic rule, `members` and
    /// `avoiding`, with no `to`.
    pub sets: Sets,
    /// The point and the mechanisms that it follows.
    pub followed: Followed,
    /// The texts of its `universe`, or none, and whether it judges tests.
    pub judges: (Option<Vec<String>>, bool),
    /// What it does with its new breaches.
    pub mode: Mode,
    /// Why it holds.
    pub why: Option<String>,
    /// What to do with a breach.
    pub fix: Option<String>,
    /// How many exceptions each unit's rule may have.
    pub limit: u64,
    /// The line of its table.
    pub line: u32,
    /// The local file that declares it, where one does; none of a
    /// template's.
    pub file: Option<String>,
}

/// The sets of a rule that a template gives, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sets {
    /// Whether it is a forbid.
    pub forbid: bool,
    /// Its subject's texts: `from` or `members`.
    pub subject: Vec<String>,
    /// A forbid's second set's texts; none of an acyclic rule.
    pub to: Vec<String>,
    /// The texts of `avoiding`.
    pub avoiding: Vec<String>,
    /// Whether a forbid judges what its members name.
    pub direct: bool,
}

/// Returns the rule of `table`, a `forbid` or an `acyclic`, of `key`, of a
/// template, whose text has no fault.
pub(super) fn given(key: &str, table: &Table) -> Option<Given> {
    let texts =
        |key: &str| -> Vec<String> { table.texts(key).into_iter().map(str::to_owned).collect() };
    let forbid = key == "forbid";
    let direct = forbid && table.says("direct");
    let point = match table.text("when") {
        Some("at-import") => Point::AtImport,
        Some("mentioned") => Point::Mentioned,
        None if direct => Point::Mentioned,
        Some(_) | None => Point::Loaded,
    };
    let limit = match table.entry("exceptions").map(|entry| &entry.value) {
        Some(Value::Whole(limit)) => u64::try_from(*limit).unwrap_or(0),
        Some(_) | None => 0,
    };
    let words = |key: &str| table.text(key).map(str::to_owned);
    Some(Given {
        id: words("id")?,
        sets: Sets {
            forbid,
            subject: texts(if forbid { "from" } else { "members" }),
            to: if forbid { texts("to") } else { Vec::new() },
            avoiding: texts("avoiding"),
            direct,
        },
        followed: Followed::naming(point, &table.texts("mechanisms")),
        judges: (
            table.entry("universe").map(|_| texts("universe")),
            table.says("tests"),
        ),
        mode: match (table.text("mode"), table.text("possible")) {
            (Some("report"), _) => Mode::Report,
            (_, Some("hold")) => Mode::HoldPossible,
            (_, _) => Mode::Hold,
        },
        why: words("why"),
        fix: words("fix"),
        limit,
        line: table.line,
        file: None,
    })
}

impl Given {
    /// Returns each text of the rule: its sets' and then its universe's.
    fn texts(&self) -> impl Iterator<Item = &String> {
        let sets = &self.sets;
        let named = self.judges.0.iter().flatten();
        sets.subject
            .iter()
            .chain(&sets.to)
            .chain(&sets.avoiding)
            .chain(named)
    }

    /// Returns the rule that the template gives the unit named `name` at
    /// `path`: its id the unit's name, `/` and its own, its texts read from
    /// the unit's folder (14.4 of the rules page).
    #[must_use]
    pub fn made(&self, name: &str, path: &str) -> Option<Declaration> {
        let read = |texts: &[String]| -> Option<Selector> {
            let sets: Option<Vec<Selector>> = texts
                .iter()
                .map(|text| selector::read(text, path).ok())
                .collect();
            sets?.into_iter().reduce(Selector::union)
        };
        let subject = read(&self.sets.subject)?;
        let subject = Subject {
            grain: if subject.names_units() {
                Grain::Units
            } else {
                Grain::Files
            },
            set: subject,
        };
        let form = if self.sets.forbid {
            Form::Forbid {
                subject,
                to: read(&self.sets.to)?,
                forbids: if self.sets.direct {
                    Forbids::Naming
                } else {
                    Forbids::Reaching
                },
                avoiding: read(&self.sets.avoiding),
                granted: Vec::new(),
            }
        } else {
            Form::Acyclic {
                subject,
                avoiding: read(&self.sets.avoiding),
            }
        };
        let universe = match &self.judges {
            (Some(texts), _) => Universe::Named(Plain::of(&read(texts)?)?),
            (None, true) => Universe::WithTests,
            (None, false) => Universe::Sources,
        };
        Some(Declaration {
            rule: Rule {
                id: format!("{name}/{}", self.id),
                form,
                followed: self.followed.clone(),
                universe,
            },
            mode: self.mode,
            why: self.why.clone(),
            fix: self.fix.clone(),
            line: Some(self.line),
            file: self.file.clone(),
        })
    }

    /// Returns each path and each unit of the rule's texts that names
    /// nothing in any of `units`, the paths of the units of the matches
    /// that apply its template, read from each unit's folder, on a head
    /// whose files are at `paths` and whose units are named `every`: each
    /// in its canonical form, read from each of `homes`, each part with a
    /// `*` standing for one part of its own, the forms joined by `, `
    /// (14.6 of the rules page).
    pub(super) fn unmatched(
        &self,
        units: &[&String],
        (paths, every): (&[String], &BTreeSet<&str>),
        homes: &[String],
    ) -> Vec<String> {
        let mut found = Vec::new();
        for text in self.texts() {
            let mut named: Vec<bool> = Vec::new();
            for unit in units {
                let Ok(set) = selector::read(text, unit) else {
                    continue;
                };
                for (place, atom) in atoms(&set).into_iter().enumerate() {
                    let some = names_any(atom, paths, every);
                    match named.get_mut(place) {
                        Some(held) => *held |= some,
                        None => named.push(some),
                    }
                }
            }
            let mut echoes: Vec<Vec<String>> = vec![Vec::new(); named.len()];
            for home in homes {
                let (held, stood) = standing(home);
                let Ok(set) = selector::read(text, &held) else {
                    continue;
                };
                for (place, atom) in atoms(&set).into_iter().enumerate() {
                    let written = match atom {
                        Selector::Paths(globs) => {
                            stood(&written_path(globs.first().map_or("", String::as_str)))
                        }
                        Selector::Unit(name) => written_unit(name),
                        Selector::Kind(_)
                        | Selector::External(_)
                        | Selector::Missing(_)
                        | Selector::Union(..)
                        | Selector::Intersection(..)
                        | Selector::Difference(..)
                        | Selector::Reach(..)
                        | Selector::Dependents(..)
                        | Selector::Imports(..)
                        | Selector::Importers(..)
                        | Selector::Units(_)
                        | Selector::Files(_)
                        | Selector::Member
                        | Selector::Siblings => continue,
                    };
                    if let Some(forms) = echoes.get_mut(place)
                        && !forms.contains(&written)
                    {
                        forms.push(written);
                    }
                }
            }
            let lacking = named.into_iter().zip(echoes);
            found.extend(
                lacking
                    .filter(|(names, forms)| !names && !forms.is_empty())
                    .map(|(_, forms)| forms.join(", ")),
            );
        }
        found
    }
}

/// Returns the paths and the units of `set`, at any depth and at either
/// sign, in the order written.
fn atoms(set: &Selector) -> Vec<&Selector> {
    match set {
        Selector::Paths(_) | Selector::Unit(_) => vec![set],
        Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => Vec::new(),
        Selector::Union(one, other)
        | Selector::Intersection(one, other)
        | Selector::Difference(one, other) => {
            let mut atoms = atoms(one);
            atoms.extend(self::atoms(other));
            atoms
        }
        Selector::Reach(inner, own) | Selector::Dependents(inner, own) => {
            let mut atoms = atoms(inner);
            atoms.extend(own.avoiding.iter().flat_map(|avoided| self::atoms(avoided)));
            atoms
        }
        Selector::Imports(inner, _)
        | Selector::Importers(inner, _)
        | Selector::Units(inner)
        | Selector::Files(inner) => atoms(inner),
    }
}
