// SPDX-License-Identifier: MIT OR Apache-2.0
//! The drafts written as documents: the configuration at the top with its units, its rules and theirs, and their exceptions and accepts, and a local file for each folder that a rule speaks for, each key in the order of the page; with what each contract became and what was left.

use std::collections::{BTreeMap, BTreeSet};

use declarations::Value;
use graph::Selector;
use rules::Place;

use super::document::Writing;
use super::drafts::{Aside, Drafted, Form, Match, Rule, Target, Unit};
use super::homes::{Names, within};
use super::places::Places;
use super::read::Aside as Kind;
use super::sets::{Ids, set, texts};
use super::{Cause, Ignores, Left, Migrated, Migration, State, Written};

/// The file of the configuration at the top.
pub(super) const ROOT: &str = "ordy.toml";

/// The label of the mechanism that every rule follows.
pub(super) const STATEMENT: &str = "import statement";

/// What every rule of a migration says alike.
pub(super) struct Settings<'a> {
    /// The paths that a rule's universe is written over.
    pub(super) places: &'a Places,
    /// The point up to which each rule follows.
    pub(super) when: String,
    /// Each root package's name, with its folders.
    pub(super) roots: Vec<(String, Vec<String>)>,
    /// The units' names.
    pub(super) names: Names,
    /// The matches of units.
    pub(super) matches: Vec<Match>,
}

/// What the writing of a migration reads and keeps.
pub(super) struct Writer<'a> {
    /// What every rule says alike.
    pub(super) settings: &'a Settings<'a>,
    /// Each file's document as it is written, by its folder, the top's
    /// empty.
    files: BTreeMap<String, (Writing, Ids)>,
    /// Where each exception and accept stands, by its contract and its
    /// place among the contract's, as a reading places it.
    pub(super) placed: BTreeMap<(usize, usize), Place>,
}

impl Writer<'_> {
    /// Returns the document of the folder `home`, the top's where it is
    /// none, with its ids.
    pub(super) fn file(&mut self, home: Option<&str>) -> &mut (Writing, Ids) {
        self.files
            .entry(home.unwrap_or_default().to_owned())
            .or_default()
    }

    /// Returns the path of the file of the folder `home`.
    fn path(home: Option<&str>) -> String {
        home.map_or_else(|| ROOT.to_owned(), |home| format!("{home}/{ROOT}"))
    }

    /// Returns the words of a rule, `why` and `fix`, each where it has one.
    fn words(words: &(Option<String>, Option<String>)) -> Vec<(&'static str, Value)> {
        let (why, fix) = words;
        let why = why.iter().map(|why| ("why", Value::Text(why.clone())));
        let fix = fix.iter().map(|fix| ("fix", Value::Text(fix.clone())));
        why.chain(fix).collect()
    }

    /// Writes `rule` of `drafted`, and returns its id as a check names it.
    fn rule(&mut self, drafted: &Drafted, rule: &Rule) -> String {
        let home = rule.home.clone();
        let id = self.file(home.as_deref()).1.give(&rule.id);
        let (key, mut entries) = match &rule.form {
            Form::Forbid {
                from,
                to,
                avoiding,
                direct,
            } => {
                let mut entries = vec![
                    ("id", Value::Text(id.clone())),
                    ("from", set(from)),
                    ("to", set(to)),
                ];
                if let Some(avoiding) = avoiding {
                    entries.push(("avoiding", set(avoiding)));
                }
                if *direct {
                    entries.push(("direct", Value::Boolean(true)));
                }
                ("forbid", entries)
            }
            Form::Acyclic {
                members,
                top,
                avoiding,
                matched,
            } => {
                let (members, avoiding) = if let Some(units) = matched.and_then(|at| self.units(at))
                {
                    let top = Selector::written_path(top);
                    let avoiding = format!("{top} except {units}");
                    (Value::Text(units), avoiding)
                } else {
                    let members = members.iter().map(|path| {
                        Selector::written_unit(&self.settings.names.of((None, path), &[]))
                    });
                    (texts(&members.collect::<Vec<_>>()), avoiding.clone())
                };
                let entries = vec![
                    ("id", Value::Text(id.clone())),
                    ("members", members),
                    ("avoiding", Value::Text(avoiding)),
                ];
                ("acyclic", entries)
            }
            Form::Siblings(matched) => {
                let units = self.units(*matched).unwrap_or_default();
                let entries = vec![
                    ("id", Value::Text(id.clone())),
                    ("from", Value::Text(units.clone())),
                    ("to", Value::Text("siblings(self)".to_owned())),
                    ("avoiding", Value::Text(units)),
                ];
                ("forbid", entries)
            }
        };
        let top = match &rule.form {
            Form::Forbid { .. } | Form::Siblings(_) => None,
            Form::Acyclic { top, .. } => Some(top.as_str()),
        };
        let universe = self
            .settings
            .places
            .universe_of(top, (&rule.left_out, &rule.joined));
        entries.push(("when", Value::Text(self.settings.when.clone())));
        entries.push(("mechanisms", texts(&[STATEMENT.to_owned()])));
        entries.push(("universe", Value::Text(universe)));
        entries.push(("possible", Value::Text("hold".to_owned())));
        entries.extend(Self::words(&drafted.words));
        self.file(home.as_deref()).0.add(key, entries);
        match home
            .as_deref()
            .and_then(|home| self.settings.names.units.get(home))
        {
            Some(unit) => format!("{unit}/{id}"),
            None => id,
        }
    }

    /// Returns the selector of the units of the match at `at`.
    fn units(&self, at: usize) -> Option<String> {
        let held = self.settings.matches.get(at)?;
        let prefix = self.settings.names.prefixes.get(at)?;
        Some(Selector::written_unit(&held.named(prefix)))
    }
}

impl Writer<'_> {
    /// Returns the owner of `aside`: the one that its note names, else the
    /// deepest unit that holds its importing end, else the root package
    /// that holds it.
    fn owner(&self, aside: &Aside) -> String {
        if let Some(owner) = &aside.owner {
            return owner.clone();
        }
        let from = &aside.paths.0;
        let holding =
            |folder: &str| !from.is_empty() && from.iter().all(|path| within(path, folder));
        let unit = self
            .settings
            .names
            .units
            .iter()
            .filter(|(path, _)| holding(path))
            .max_by_key(|(path, _)| path.len());
        if let Some((_, name)) = unit {
            return name.clone();
        }
        self.settings
            .roots
            .iter()
            .find(|(_, folders)| folders.iter().any(|folder| holding(folder)))
            .map_or_else(|| "unowned".to_owned(), |(name, _)| name.clone())
    }

    /// Writes `aside` beside its rule, `rule` as its file names it, in the
    /// file of `home`, and returns where it stands.
    fn aside(&mut self, aside: &Aside, (rule, home): (String, Option<&str>)) -> Place {
        let mut entries = vec![
            ("rule", Value::Text(rule)),
            ("from", set(&aside.from)),
            ("to", set(&aside.to)),
            ("why", Value::Text(aside.why.clone())),
        ];
        let key = match aside.kind {
            Kind::Exception => "exceptions",
            Kind::Accept => {
                entries.push(("owner", Value::Text(self.owner(aside))));
                "accept"
            }
        };
        let line = self.file(home).0.add(key, entries);
        Place {
            file: Self::path(home),
            line,
        }
    }
}

/// What a migration writes: its documents, where each exception and
/// accept stands, and each contract's rules as a check names them.
pub(super) struct Writ {
    /// The documents, the top's first and then by their paths.
    pub(super) files: Vec<Written>,
    /// Where each exception and accept stands, by its contract and its
    /// place among the contract's.
    pub(super) placed: BTreeMap<(usize, usize), Place>,
    /// What each contract became.
    pub(super) ruled: Vec<Ruled>,
}

/// What a contract became in the documents.
pub(super) struct Ruled {
    /// The ids of its rules as a check names them: its declared rules first,
    /// then the rules of its units' layers.
    pub(super) ids: Vec<String>,
    /// The files that declare them, the top's first.
    files: Vec<String>,
    /// The paths of the units whose layers or exhaustive set are its, each
    /// as its table's match names it.
    units: Vec<String>,
}

/// Returns the documents of `contracts` and `units`.
pub(super) fn writ(
    contracts: &[Drafted],
    units: &BTreeMap<String, Unit>,
    settings: &Settings<'_>,
) -> Writ {
    let mut writer = Writer {
        settings,
        files: BTreeMap::new(),
        placed: BTreeMap::new(),
    };
    for (path, unit) in units {
        writer.unit(path, unit);
    }
    for (held, prefix) in settings.matches.iter().zip(&settings.names.prefixes) {
        writer.matched(held, prefix);
    }
    let layer = |(at, path): &(Option<usize>, String), layer: &str| {
        let unit = settings.names.of((*at, path), &settings.matches);
        format!("{unit}/layers/{layer}")
    };
    let mut ruled = Vec::new();
    for (of, drafted) in contracts.iter().enumerate() {
        let mut ids: Vec<String> = Vec::new();
        for rule in &drafted.rules {
            ids.push(writer.rule(drafted, rule));
        }
        for (at, layers) in &drafted.layered {
            ids.extend(layers.iter().map(|held| layer(at, held)));
        }
        for (at, aside) in drafted.asides.iter().enumerate() {
            let (rule, home) = match &aside.target {
                Target::Declared(rule) => {
                    let home = drafted.rules.get(*rule).and_then(|rule| rule.home.clone());
                    let id = ids.get(*rule).cloned().unwrap_or_default();
                    let unit = home
                        .as_deref()
                        .and_then(|home| settings.names.units.get(home));
                    let id = unit
                        .and_then(|unit| id.strip_prefix(&format!("{unit}/")).map(str::to_owned))
                        .unwrap_or(id);
                    (id, home)
                }
                Target::Layer(at, held) => (layer(at, held), None),
            };
            let place = writer.aside(aside, (rule, home.as_deref()));
            writer.placed.insert((of, at), place);
        }
        let homes = drafted.rules.iter().map(|rule| rule.home.as_deref());
        let tabled = (!drafted.layered.is_empty()).then_some(None);
        let files: BTreeSet<Option<&str>> = homes.chain(tabled).collect();
        let united = drafted.layered.iter().map(|((at, path), _)| {
            let held = at.and_then(|at| settings.matches.get(at));
            held.map_or_else(|| path.clone(), Match::path)
        });
        ruled.push(Ruled {
            ids,
            files: files.into_iter().map(Writer::path).collect(),
            units: united.collect::<BTreeSet<_>>().into_iter().collect(),
        });
    }
    let files = writer
        .files
        .into_iter()
        .map(|(folder, (writing, _))| Written {
            file: Writer::path((!folder.is_empty()).then_some(folder.as_str())),
            document: writing.document(),
        })
        .collect();
    Writ {
        files,
        placed: writer.placed,
        ruled,
    }
}

/// Returns the migration of `contracts`, each with the exceptions and the
/// accepts that it keeps, and `units`.
pub(super) fn migration(
    contracts: &[Drafted],
    units: &BTreeMap<String, Unit>,
    settings: &Settings<'_>,
) -> Migration {
    let writ = writ(contracts, units, settings);
    let mut migrated = Vec::new();
    let mut left: Vec<Left> = Vec::new();
    let mut ignores = Ignores::default();
    for (drafted, ruled) in contracts.iter().zip(writ.ruled) {
        left.extend(drafted.left.iter().cloned());
        let state = match &drafted.not {
            Some(why) => State::NotMigrated(why.clone()),
            None => State::Migrated,
        };
        if drafted.not.is_none() {
            ignores.total += drafted.ignores.len();
            for (at, (written, line, matched)) in drafted.ignores.iter().enumerate() {
                if drafted.held.contains(&at) {
                    continue;
                }
                ignores.dropped += 1;
                let cause = if *matched {
                    Cause::MasksNoBreach
                } else {
                    Cause::MatchesNoImport
                };
                left.push(Left {
                    cause,
                    contract: drafted.id.clone(),
                    what: written.clone(),
                    module: None,
                    line: *line,
                });
            }
        }
        migrated.push(Migrated {
            id: drafted.id.clone(),
            kind: drafted.kind.clone(),
            state,
            rules: ruled.ids,
            files: ruled.files,
            units: ruled.units,
        });
    }
    for place in writ.placed.values() {
        if place.file == ROOT {
            ignores.in_root += 1;
        }
    }
    for drafted in contracts {
        for aside in &drafted.asides {
            match aside.kind {
                Kind::Exception => ignores.exceptions += 1,
                Kind::Accept => ignores.accepts += 1,
            }
        }
    }
    Migration {
        files: writ.files,
        contracts: migrated,
        left,
        ignores,
        universe: settings.places.universe(),
        when: settings.when.clone(),
    }
}
