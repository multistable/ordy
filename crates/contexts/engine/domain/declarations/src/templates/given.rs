// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that a template gives each unit, `[[templates.<name>.forbid]]` and `[[templates.<name>.acyclic]]`, each read with its texts from the units that apply it, and made once for each unit as `<unit>/<id>` (14.4 and 14.5 of `docs/spec/rules.md`).

use graph::{Followed, Selector};
use rules::{Declaration, Forbids, Form, Mode, Named, Place, Rule, Universe};

use crate::document::Value;
use crate::fault::Reason;
use crate::keys::Keyed;
use crate::read::Declarations;
use crate::read::{followed, held, mode, same_ids, sorted};
use crate::resolve::Unit;
use crate::units::Units;
use crate::units::{read_one, shallowest};

use super::read::Template;
use crate::values::{At, Faults, Key};

/// A rule that a template gives each unit of a `[[units]]` that applies
/// it: its id, its sets as written, each text read from the unit's folder,
/// and what is declared beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    /// Its id, one part, which each unit's rule holds after the unit's
    /// name and a `/`.
    pub id: String,
    /// Its sets, as written.
    pub sets: Sets,
    /// The edges that it follows.
    pub followed: Followed,
    /// The files that it judges.
    pub judges: Judges,
    /// What it does with its new breaches.
    pub mode: Mode,
    /// Why it holds.
    pub why: Option<String>,
    /// What to do with a breach of it.
    pub fix: Option<String>,
    /// How many exceptions each unit's rule may have: 0 where it states
    /// none.
    pub limit: u64,
    /// Where it is declared.
    pub place: Place,
}

/// The sets of a rule that a template gives, each the texts of its key, as
/// written, read from a unit's folder; a list is their union.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sets {
    /// A forbid.
    Forbid {
        /// The texts of `from`.
        from: Vec<String>,
        /// The texts of `to`.
        to: Vec<String>,
        /// The texts of `avoiding`; none where it avoids nothing.
        avoiding: Vec<String>,
        /// What it forbids.
        forbids: Forbids,
    },
    /// An acyclic rule.
    Acyclic {
        /// The texts of `members`.
        members: Vec<String>,
        /// The texts of `avoiding`; none where it avoids nothing.
        avoiding: Vec<String>,
    },
}

/// The files that a rule that a template gives judges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Judges {
    /// The source files.
    Sources,
    /// Every file, `tests = true`.
    WithTests,
    /// The set that the texts of `universe` name, read from a unit's
    /// folder.
    Named(Vec<String>),
}

impl Sets {
    /// Returns the texts of each of its sets, in the order in which a
    /// rule's declaration reads them: its subject's, a forbid's second
    /// set's and the set to avoid's, none where it avoids nothing.
    pub(crate) fn sets(&self) -> [&[String]; 3] {
        match self {
            Self::Forbid {
                from, to, avoiding, ..
            } => [from, to, avoiding],
            Self::Acyclic { members, avoiding } => [members, &[], avoiding],
        }
    }
}

impl Given {
    /// Returns the texts of each of the rule's sets, and then of its
    /// universe; none where it has none.
    pub(crate) fn texts(&self) -> [&[String]; 4] {
        let named = match &self.judges {
            Judges::Named(texts) => texts.as_slice(),
            Judges::Sources | Judges::WithTests => &[],
        };
        let [subject, to, avoiding] = self.sets.sets();
        [subject, to, avoiding, named]
    }

    /// Returns the rule that the template gives the unit named `name`,
    /// whose folder or module is at `path`: its id the unit's name, `/` and
    /// its own, its texts read from the unit's folder (14.4 of
    /// `docs/spec/rules.md`).
    pub(crate) fn made(&self, name: &str, path: &str) -> Option<Declaration> {
        let read = |texts: &[String]| {
            let sets: Option<Vec<Selector>> = texts
                .iter()
                .map(|text| Selector::read(text, path).ok())
                .collect();
            sets?.into_iter().reduce(Selector::or)
        };
        let form = match &self.sets {
            Sets::Forbid {
                from,
                to,
                avoiding,
                forbids,
            } => Form::Forbid {
                subject: sorted(read(from)?),
                to: read(to)?,
                forbids: *forbids,
                avoiding: read(avoiding),
                granted: Vec::new(),
            },
            Sets::Acyclic { members, avoiding } => Form::Acyclic {
                subject: sorted(read(members)?),
                avoiding: read(avoiding),
            },
        };
        let universe = match &self.judges {
            Judges::Sources => Universe::Sources,
            Judges::WithTests => Universe::WithTests,
            Judges::Named(texts) => Universe::Named(Named::of(read(texts)?)?),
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
            place: Some(self.place.clone()),
        })
    }
}

/// Reads the rules that the template `template`, in the file at `file`,
/// gives each unit, each text read from the units of the matches whose
/// paths are `homes`, in the order of their lines; and finds two of one id.
/// Of the top of a local file, `template` is that top, its rules are its
/// `[[forbid]]` and `[[acyclic]]`, with a rule's keys, and its home is its
/// folder: a local file's rule is a template's for its one unit.
pub(crate) fn given(
    faults: &mut Faults,
    template: At<'_>,
    file: &str,
    homes: &[String],
) -> Vec<Given> {
    let mut tables: Vec<At<'_>> = Vec::new();
    let forms = if template.keyed == Keyed::Local {
        [(Keyed::Forbid, "forbid"), (Keyed::Acyclic, "acyclic")]
    } else {
        [
            (Keyed::TemplateForbid, "forbid"),
            (Keyed::TemplateAcyclic, "acyclic"),
        ]
    };
    for (keyed, name) in forms {
        let held = template
            .key(name)
            .map_or_else(Vec::new, |key| faults.tables(&key));
        tables.extend(held.into_iter().zip(1..).map(|(table, place)| At {
            keyed,
            template: template.template,
            place,
            table,
        }));
    }
    tables.sort_by_key(|at| at.table.line);
    same_ids(faults, &tables);
    tables
        .into_iter()
        .filter_map(|at| one(faults, at, file, homes))
        .collect()
}

/// Reads the rule that the table `at` of a template gives; none where a
/// key that it needs is lacking or at fault.
fn one(faults: &mut Faults, at: At<'_>, file: &str, homes: &[String]) -> Option<Given> {
    held(faults, at);
    let key = |key| at.key(key);
    let id = key("id").and_then(|key| faults.id(&key));
    let forbid = matches!(at.keyed, Keyed::TemplateForbid | Keyed::Forbid);
    let direct = key("direct").filter(|_| forbid);
    let forbids = match direct.and_then(|key| faults.boolean(&key)) {
        Some(true) => Forbids::Naming,
        Some(false) | None => Forbids::Reaching,
    };
    let mut texts = |name| key(name).map(|key| relative(faults, &key, homes));
    let sets = match at.keyed {
        Keyed::TemplateAcyclic | Keyed::Acyclic => {
            let members = texts("members");
            let avoiding = texts("avoiding");
            Some(Sets::Acyclic {
                members: members??,
                avoiding: avoiding.unwrap_or(Some(Vec::new()))?,
            })
        }
        Keyed::TemplateForbid | Keyed::Forbid => {
            let (from, to, avoiding) = (texts("from"), texts("to"), texts("avoiding"));
            Some(Sets::Forbid {
                from: from??,
                to: to??,
                avoiding: avoiding.unwrap_or(Some(Vec::new()))?,
                forbids,
            })
        }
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
        | Keyed::Local
        | Keyed::Exception
        | Keyed::Accept => None,
    };
    let followed = followed(faults, at, forbids);
    let judges = judges(faults, at, homes);
    let mode = mode(faults, at);
    let why = key("why").and_then(|key| faults.words(&key));
    let fix = key("fix").and_then(|key| faults.words(&key));
    let templated = matches!(at.keyed, Keyed::TemplateForbid | Keyed::TemplateAcyclic);
    let limit = key("exceptions")
        .filter(|_| templated)
        .and_then(|key| faults.limit(&key));
    Some(Given {
        id: id?.to_owned(),
        sets: sets?,
        followed,
        judges: judges?,
        mode,
        why,
        fix,
        limit: limit.unwrap_or(0),
        place: Place {
            file: file.to_owned(),
            line: at.table.line,
        },
    })
}

/// Returns the texts that `key` holds, a text or an array of them, one at
/// least, each a selector read from the shallowest unit of each of
/// `homes`; none where one is at fault.
fn relative(faults: &mut Faults, key: &Key<'_>, homes: &[String]) -> Option<Vec<String>> {
    let empty = matches!(&key.entry.value, Value::Text(text) if text.is_empty())
        || matches!(&key.entry.value, Value::List(items) if items.is_empty());
    if empty {
        faults.push(Reason::Empty { key: key.path() }.at(key.entry.line));
    }
    let mut whole = !empty;
    let mut texts: Vec<(u32, &str)> = Vec::new();
    match &key.entry.value {
        Value::Text(text) => texts.push((key.entry.line, text)),
        Value::List(items) => {
            for (line, item) in items {
                if let Value::Text(text) = item {
                    texts.push((*line, text));
                } else {
                    faults.shape_of(key, (*line, item), WANTS);
                    whole = false;
                }
            }
        }
        Value::Whole(_) | Value::Boolean(_) | Value::Table(_) | Value::Other(_) => {
            faults.shape_of(key, (key.entry.line, &key.entry.value), WANTS);
            return None;
        }
    }
    for (line, text) in &texts {
        whole &= read_one(faults, (key.path(), *line, text), homes);
    }
    whole.then(|| texts.into_iter().map(|(_, text)| text.to_owned()).collect())
}

/// What a key of a set holds.
const WANTS: &str = "a string, or an array of strings";

/// Reads the files that the rule of `at` judges: the sources, every file
/// where `tests` holds, or the set that `universe` names, read from the
/// shallowest unit of each of `homes`, and never by both keys.
fn judges(faults: &mut Faults, at: At<'_>, homes: &[String]) -> Option<Judges> {
    let (tests, named) = (at.key("tests"), at.key("universe"));
    if let (Some(tests), Some(named)) = (&tests, &named) {
        faults.push(Reason::TwoUniverses.at(tests.entry.line.max(named.entry.line)));
    }
    let tests = tests.and_then(|key| faults.boolean(&key));
    let Some(named) = named else {
        return Some(match tests {
            Some(true) => Judges::WithTests,
            Some(false) | None => Judges::Sources,
        });
    };
    let written = relative(faults, &named, homes)?;
    let plain = homes.iter().all(|home| {
        let sets: Option<Vec<Selector>> = written
            .iter()
            .map(|text| Selector::read(text, &shallowest(home)).ok())
            .collect();
        let set = sets.and_then(|sets| sets.into_iter().reduce(Selector::or));
        set.and_then(Named::of).is_some()
    });
    if !plain {
        faults.add(Some(named), Reason::Universe);
    }
    Some(Judges::Named(written))
}

/// A rule that a template gives, and the rules that it gives units: the
/// template's name and code, the rule's id and place, and the ids of its
/// instances, judged or not (14.6 of `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instances {
    /// The template's name.
    pub template: String,
    /// The code of a finding about the template: the matches of the
    /// `[[units]]` that apply it.
    pub code: String,
    /// The rule's id in the template.
    pub id: String,
    /// Where the rule is declared.
    pub place: Place,
    /// The ids of its instances, judged or not, in the order of their
    /// units.
    pub rules: Vec<String>,
}

/// Returns the rules that the template of `units`, of `declarations`, gives
/// `unit`, each with the rule that gives it, with no instance yet (14.4 of
/// `docs/spec/rules.md`).
pub(crate) fn instances(
    declarations: &Declarations,
    units: &Units,
    unit: &Unit,
) -> Vec<(Instances, Declaration)> {
    let Some(inherited) = &units.inherited else {
        return Vec::new();
    };
    let named = |template: &&Template| template.name == inherited.name;
    let template = declarations.templates.iter().find(named);
    let given = template.into_iter().flat_map(|template| &template.given);
    let made = given.filter_map(|given| {
        let instances = Instances {
            template: inherited.name.clone(),
            code: inherited.code.clone(),
            id: given.id.clone(),
            place: given.place.clone(),
            rules: Vec::new(),
        };
        Some((instances, given.made(&unit.name, &unit.path)?))
    });
    made.collect()
}

/// Adds `made`, an instance of the rule `instances`, to `given`, a rule
/// being known by its template and its id.
pub(crate) fn record(given: &mut Vec<Instances>, instances: &Instances, made: &Declaration) {
    let held = given
        .iter_mut()
        .find(|held| held.template == instances.template && held.id == instances.id);
    match held {
        Some(held) => held.rules.push(made.rule.id.clone()),
        None => given.push(Instances {
            rules: vec![made.rule.id.clone()],
            ..instances.clone()
        }),
    }
}
