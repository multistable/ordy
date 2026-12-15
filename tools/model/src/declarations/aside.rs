// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file sets aside of a rule beside it, each read from section 9 of `docs/spec/documents.md` and section 16 of `docs/spec/rules.md`: each `[[exceptions]]` and `[[accept]]` with its faults, and, on a head, the rule that each sets aside, where its file may set that rule aside, and each rule of a template whose unit's exceptions pass the template's limit.

use std::collections::{BTreeMap, BTreeSet};

use crate::selector::{self, Selector};

use super::document::{Table, Value};
use super::faults::{Fault, Wrong};
use super::read::{Declaration, Declarations};
use super::resolve::{Found, Resolved, Says, Unit};
use super::templates::Template;
use super::units::Units;

/// The two marks of an exception (16.2).
pub const MARKS: &[&str] = &["design", "debt"];

/// What a file sets aside of a rule: the imports that an exception masks,
/// with its mark, or the breaches that an accept takes on, with its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taken {
    /// An `[[exceptions]]`, with its mark's word.
    Exception(String),
    /// An `[[accept]]`, with its owner.
    Accept(String),
}

/// One `[[exceptions]]` or `[[accept]]`: what it sets aside, the rule that
/// it names as written, its two ends read from its file's folder, why, its
/// file and its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aside {
    /// What it sets aside.
    pub taken: Taken,
    /// The rule that it names, as written.
    pub rule: String,
    /// The first end.
    pub from: Selector,
    /// The second end.
    pub to: Selector,
    /// Why.
    pub why: String,
    /// Its local file, from the top; none of the root's.
    pub file: Option<String>,
    /// The line of its table.
    pub line: u32,
}

/// An exception or an accept set aside on a head: the id that it names, the rule
/// that it sets aside where its file may, and the unit whose own file
/// holds it (16.1 to 16.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetAside {
    /// The exception or the accept.
    pub aside: Aside,
    /// The id that it names.
    pub named: String,
    /// The rule that it sets aside.
    pub rule: Option<String>,
    /// The unit whose own file holds it; none in the root.
    pub unit: Option<String>,
}

/// Where the exceptions and the accepts of a rule stand (16.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Home {
    /// The root.
    Root,
    /// The local file at this path.
    File(String),
    /// The own file of the unit of this name, with the template's limit:
    /// how many, the template's name, what it limits and the line where
    /// the template declares that.
    Unit(String, (u64, String, String, u32)),
}

/// Where the exceptions and the accepts of each rule stand, by its id.
pub(super) type Homes = BTreeMap<String, Home>;

/// Returns the texts of `value`, a text or a list of texts, each with its
/// line, the key's own for a text.
fn texts(value: &Value, line: u32) -> Vec<(u32, &str)> {
    match value {
        Value::Text(text) => vec![(line, text.as_str())],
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
        Value::Whole(_) | Value::Boolean(_) | Value::Table(_) | Value::Other => Vec::new(),
    }
}

/// Which end of an import or a breach a set names.
#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    /// The first, which holds files alone.
    From,
    /// The second, which may hold external packages and missing names too.
    To,
}

/// Returns whether `set` names an end by what follows no edge: paths, units
/// and kinds, and, of the second end, external packages and missing names.
fn plain(set: &Selector, end: End) -> bool {
    match set {
        Selector::Paths(_) | Selector::Unit(_) | Selector::Kind(_) => true,
        Selector::External(_) | Selector::Missing(_) => end == End::To,
        Selector::Union(one, two)
        | Selector::Intersection(one, two)
        | Selector::Difference(one, two) => plain(one, end) && plain(two, end),
        Selector::Units(inner) | Selector::Files(inner) => plain(inner, end),
        Selector::Reach(..)
        | Selector::Dependents(..)
        | Selector::Imports(..)
        | Selector::Importers(..)
        | Selector::Member
        | Selector::Siblings => false,
    }
}

/// Returns the set of the key `key` of `table`, each text read from
/// `folder`: their union; none where one reads as no selector.
fn ends(table: &Table, key: &str, folder: &str) -> Option<Selector> {
    let entry = table.entry(key)?;
    let read: Option<Vec<Selector>> = texts(&entry.value, entry.line)
        .into_iter()
        .map(|(_, text)| selector::read(text, folder).ok())
        .collect();
    read?.into_iter().reduce(Selector::union)
}

/// Returns the faults of the ends of each `[[exceptions]]` and `[[accept]]`
/// of `document`, whose folder is `folder`, beyond their keys' shapes: a
/// text that reads as no selector from the folder, and a set that names an
/// end otherwise than by what follows no edge.
pub(super) fn faults(document: &Table, folder: &str) -> Vec<Fault> {
    let mut found = Vec::new();
    for name in ["exceptions", "accept"] {
        for table in document.tables(name) {
            for (key, end) in [("from", End::From), ("to", End::To)] {
                let Some(entry) = table.entry(key) else {
                    continue;
                };
                let texts = texts(&entry.value, entry.line);
                let mut whole = !texts.is_empty();
                for (line, text) in texts {
                    if selector::read(text, folder).is_err() {
                        whole = false;
                        found.push(Fault {
                            line,
                            wrong: Wrong::Selector,
                        });
                    }
                }
                let read = ends(table, key, folder);
                if whole && read.as_ref().is_some_and(|set| !plain(set, end)) {
                    found.push(Fault {
                        line: entry.line,
                        wrong: Wrong::Ends,
                    });
                }
            }
        }
    }
    found
}

/// Returns each `[[exceptions]]` and `[[accept]]` of `document`, the top of
/// the file at `file` in `folder`, which has no fault, in the order of their
/// lines.
pub(super) fn asides(document: &Table, file: Option<&str>, folder: &str) -> Vec<Aside> {
    let mut asides = Vec::new();
    for name in ["exceptions", "accept"] {
        for table in document.tables(name) {
            let text = |key: &str| table.text(key).map(str::to_owned);
            let taken = if name == "accept" {
                text("owner").map(Taken::Accept)
            } else {
                text("mark").map(Taken::Exception)
            };
            let read = (|| {
                Some(Aside {
                    taken: taken?,
                    rule: text("rule")?,
                    from: ends(table, "from", folder)?,
                    to: ends(table, "to", folder)?,
                    why: text("why")?,
                    file: file.map(str::to_owned),
                    line: table.line,
                })
            })();
            asides.extend(read);
        }
    }
    asides.sort_by_key(|aside| aside.line);
    asides
}

/// Records in `homes` where the exceptions and the accepts of each rule of
/// `unit`, of `units`, stand: `made`, its structural rules, and `given`,
/// those that its template gives it (16.1, 16.3).
pub(super) fn homed(
    homes: &mut Homes,
    declarations: &Declarations,
    (units, unit): (&Units, &Unit),
    (made, given): (&[Declaration], &[Declaration]),
) {
    let prefix = format!("{}/", unit.name);
    let template: Option<&Template> = units.inherited.as_ref().and_then(|inherited| {
        declarations
            .templates
            .iter()
            .find(|template| template.name == inherited.name)
    });
    for rule in made {
        let kind = rule.rule.id.strip_prefix(&prefix).unwrap_or_default();
        let kind = kind.split('/').next().unwrap_or_default();
        let at = ["reads", "publishes", "layers"]
            .iter()
            .position(|each| *each == kind);
        let home = match (template, at) {
            (Some(template), Some(at)) => Home::Unit(
                unit.name.clone(),
                (
                    template.limits.get(at).copied().unwrap_or_default(),
                    template.name.clone(),
                    kind.to_owned(),
                    template.line,
                ),
            ),
            (Some(_) | None, None) | (None, Some(_)) => Home::Root,
        };
        homes.insert(rule.rule.id.clone(), home);
    }
    for rule in given {
        let id = rule.rule.id.strip_prefix(&prefix).unwrap_or_default();
        let form = template.and_then(|template| {
            Some((
                template,
                template.given.iter().find(|given| given.id == id)?,
            ))
        });
        if let Some((template, given)) = form {
            let limited = (
                given.limit,
                template.name.clone(),
                given.id.clone(),
                given.line,
            );
            homes.insert(rule.rule.id.clone(), Home::Unit(unit.name.clone(), limited));
        }
    }
}

/// Sets in `resolved` each exception and accept of `declarations`, the
/// root's and the local files', placed among the rules of `homes`, the
/// rules that `resolved` declares in local files, and the units `made`, in
/// the order of their files and lines; and adds to `found` the finding of
/// each rule whose unit's exceptions pass its template's limit, at the first
/// past it (16.1 to 16.4).
pub(super) fn placed(
    declarations: &Declarations,
    (mut homes, made): (Homes, &[(Unit, Option<usize>)]),
    (resolved, found): (&mut Resolved, &mut BTreeSet<Found>),
) {
    let declared: &[Declaration] = &resolved.declared;
    let made: Vec<&Unit> = made.iter().map(|(unit, _)| unit).collect();
    for rule in &declarations.rules {
        homes.insert(rule.rule.id.clone(), Home::Root);
    }
    for rule in declared {
        homes.insert(
            rule.rule.id.clone(),
            Home::File(rule.file.clone().unwrap_or_default()),
        );
    }
    let mut placed: Vec<SetAside> = declarations
        .asides
        .iter()
        .map(|aside| SetAside {
            aside: aside.clone(),
            named: aside.rule.clone(),
            rule: (homes.get(&aside.rule) == Some(&Home::Root)).then(|| aside.rule.clone()),
            unit: None,
        })
        .collect();
    for local in &declarations.locals {
        let mut units: Vec<&Unit> = made
            .iter()
            .filter(|unit| unit.path == local.folder)
            .copied()
            .collect();
        units.sort_by(|one, other| one.name.cmp(&other.name));
        for aside in &local.asides {
            let id = |unit: &Unit| format!("{}/{}", unit.name, aside.rule);
            let mine = units.iter().find(|unit| match homes.get(&id(unit)) {
                Some(Home::File(home)) => *home == local.file,
                Some(Home::Unit(home, _)) => *home == unit.name,
                Some(Home::Root) | None => false,
            });
            let first = mine.or_else(|| units.first());
            placed.push(SetAside {
                aside: aside.clone(),
                named: first.map_or_else(|| aside.rule.clone(), |unit| id(unit)),
                rule: mine.map(|unit| id(unit)),
                unit: first.map(|unit| unit.name.clone()),
            });
        }
    }
    found.extend(over_limit(&placed, &homes));
    placed.sort_by(|one, other| {
        (&one.aside.file, one.aside.line).cmp(&(&other.aside.file, other.aside.line))
    });
    resolved.asides = placed;
}

/// Returns the finding of each rule of `homes` that a template limits,
/// whose exceptions among `placed` are more than its limit: at the first
/// past it, in the order of their files and lines (16.3).
fn over_limit(placed: &[SetAside], homes: &Homes) -> Vec<Found> {
    let mut by_rule: BTreeMap<&str, Vec<(Option<&str>, u32)>> = BTreeMap::new();
    for each in placed {
        if let (Some(rule), Taken::Exception(_)) = (&each.rule, &each.aside.taken) {
            let file = each.aside.file.as_deref();
            by_rule
                .entry(rule)
                .or_default()
                .push((file, each.aside.line));
        }
    }
    let mut found = Vec::new();
    for (rule, mut places) in by_rule {
        let Some(Home::Unit(_, (limit, template, limits, line))) = homes.get(rule) else {
            continue;
        };
        places.sort_unstable();
        if let Some((_, at)) = usize::try_from(*limit)
            .ok()
            .and_then(|limit| places.get(limit))
        {
            found.push(Found {
                line: *at,
                code: rule.to_owned(),
                says: Says::OverLimit(*limit, template.clone(), limits.clone(), *line),
            });
        }
    }
    found
}
