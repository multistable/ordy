// SPDX-License-Identifier: MIT OR Apache-2.0
//! The drafts written as documents: the configuration at the top with its units, its rules and theirs, and their exceptions and accepts, and a local file for each folder that a rule speaks for, each key in the order of the page; with what each contract became and what was left.

use std::collections::BTreeMap;

use declarations::{Entry, Table, Value};
use graph::Selector;
use rules::Place;

use super::drafts::{Aside, Drafted, Form, Pattern, Rule, Target, Unit};
use super::homes::within;
use super::read::Aside as Kind;
use super::sets::Ids;
use super::{Cause, Ignores, Left, Migrated, Migration, State, Written};

/// The file of the configuration at the top.
pub(super) const ROOT: &str = "ordy.toml";

/// The label of the mechanism that every rule follows.
const STATEMENT: &str = "import statement";

/// What every rule of a migration says alike.
pub(super) struct Settings {
    /// The universe's text.
    pub(super) universe: String,
    /// The point up to which each rule follows.
    pub(super) when: String,
    /// Each root package's name, with its folders.
    pub(super) roots: Vec<(String, Vec<String>)>,
    /// The units' names, by their paths.
    pub(super) names: BTreeMap<String, String>,
    /// The matches of units.
    pub(super) patterns: Vec<Pattern>,
}

/// The tables of a document as it is written, by the place of their key
/// among the page's, each with its line.
type Tables = BTreeMap<usize, (&'static str, Vec<(u32, Value)>)>;

/// A document as it is written: its tables by key, each entry given the
/// next line.
#[derive(Default)]
struct Writing {
    /// The next line.
    line: u32,
    /// The tables of each key, in the order of the page.
    tables: Tables,
}

/// The keys of a document's arrays of tables, in the order of the page.
const KEYS: [&str; 5] = ["forbid", "acyclic", "units", "exceptions", "accept"];

impl Writing {
    /// Returns the next line.
    fn next(&mut self) -> u32 {
        self.line += 1;
        self.line
    }

    /// Adds the table of `entries` under `key`, at the next line, and
    /// returns its line.
    fn add(&mut self, key: &'static str, entries: Vec<(&'static str, Value)>) -> u32 {
        let line = self.next();
        let entries = entries
            .into_iter()
            .map(|(key, value)| Entry {
                key: key.to_owned(),
                line: self.next(),
                value,
            })
            .collect();
        let at = KEYS
            .iter()
            .position(|held| *held == key)
            .unwrap_or(KEYS.len());
        self.tables
            .entry(at)
            .or_insert((key, Vec::new()))
            .1
            .push((line, Value::Table(Table { line, entries })));
        line
    }

    /// Returns the document.
    fn document(self) -> Table {
        let entries = self
            .tables
            .into_values()
            .map(|(key, tables)| Entry {
                key: key.to_owned(),
                line: tables.first().map_or(1, |(line, _)| *line),
                value: Value::List(tables),
            })
            .collect();
        Table { line: 1, entries }
    }
}

/// Returns `texts` as a set's value: a text where there is one, and else
/// an array of them.
fn set(texts: &[String]) -> Value {
    match texts {
        [one] => Value::Text(one.clone()),
        _ => Value::List(
            texts
                .iter()
                .map(|text| (0, Value::Text(text.clone())))
                .collect(),
        ),
    }
}

/// Returns `texts` as an array of texts.
fn texts(texts: &[String]) -> Value {
    Value::List(
        texts
            .iter()
            .map(|text| (0, Value::Text(text.clone())))
            .collect(),
    )
}

/// What the writing of a migration reads and keeps.
struct Writer<'a> {
    /// What every rule says alike.
    settings: &'a Settings,
    /// The units' names, by their paths.
    names: &'a BTreeMap<String, String>,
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
    fn file(&mut self, home: Option<&str>) -> &mut (Writing, Ids) {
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
                avoiding,
                pattern,
                ..
            } => {
                let pattern = pattern.and_then(|at| self.settings.patterns.get(at));
                let (members, avoiding) = if let Some(pattern) = pattern {
                    self.pattern(pattern)
                } else {
                    let members = members.iter().map(|path| {
                        Selector::written_unit(self.names.get(path).map_or("", String::as_str))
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
        };
        let universe = match &rule.form {
            Form::Forbid { .. } => self.settings.universe.clone(),
            Form::Acyclic { universe, .. } => universe.clone(),
        };
        entries.push(("when", Value::Text(self.settings.when.clone())));
        entries.push(("mechanisms", texts(&[STATEMENT.to_owned()])));
        entries.push(("universe", Value::Text(universe)));
        entries.push(("possible", Value::Text("hold".to_owned())));
        entries.extend(Self::words(&drafted.words));
        self.file(home.as_deref()).0.add(key, entries);
        match home.as_deref().and_then(|home| self.names.get(home)) {
            Some(unit) => format!("{unit}/{id}"),
            None => id,
        }
    }
}

impl Writer<'_> {
    /// Writes the match of units `pattern` at the top, open, its units named
    /// by its prefix and the parts that its `*` stand for, and returns the
    /// set of its units and the set to avoid of the acyclic rule over them:
    /// the files of its folder in none of them.
    fn pattern(&mut self, pattern: &Pattern) -> (Value, String) {
        let stars = pattern.stars();
        let glob = format!("{}/{stars}", pattern.top);
        let written = Selector::written_path(&glob);
        let matched = if written.starts_with('"') {
            written
        } else {
            glob
        };
        let name = format!("{}/{stars}", pattern.prefix);
        let entries = vec![
            ("match", Value::Text(matched)),
            ("name", Value::Text(name.clone())),
            ("open", Value::Boolean(true)),
        ];
        self.file(None).0.add("units", entries);
        let unit = Selector::written_unit(&name);
        let top = Selector::written_path(&pattern.top);
        let top = if top.starts_with('"') {
            top
        } else {
            format!("\"{top}\"")
        };
        (Value::Text(unit.clone()), format!("{top} except {unit}"))
    }

    /// Writes the unit at `path` at the top: its match, its name where the
    /// path's last part is not, open, its layers and its exhaustive set,
    /// with their words.
    fn unit(&mut self, path: &str, unit: &Unit) {
        let name = self.names.get(path).cloned().unwrap_or_default();
        let written = Selector::written_path(path);
        let matched = if written.starts_with('"') {
            written
        } else {
            path.to_owned()
        };
        let mut entries = vec![("match", Value::Text(matched))];
        if path.rsplit('/').next() != Some(name.as_str()) {
            entries.push(("name", Value::Text(name)));
        }
        entries.push(("open", Value::Boolean(true)));
        let layered = !unit.layers.is_empty();
        if layered {
            let levels = unit.layers.iter().map(|(paths, independent)| {
                let level = match (paths.as_slice(), independent) {
                    ([one], _) => Value::Text(one.clone()),
                    (_, true) => texts(paths),
                    (_, false) => keyed(vec![("open", texts(paths))]),
                };
                (0, level)
            });
            entries.push(("layers", Value::List(levels.collect())));
            let when = Value::Text(self.settings.when.clone());
            entries.push(("when", keyed(vec![("layers", when)])));
            let mechanisms = texts(&[STATEMENT.to_owned()]);
            entries.push(("mechanisms", keyed(vec![("layers", mechanisms)])));
            entries.push(("possible", Value::Text("hold".to_owned())));
        }
        if let Some(except) = &unit.exhaustive {
            let exhaustive = if except.is_empty() {
                Value::Boolean(true)
            } else {
                keyed(vec![("except", texts(except))])
            };
            entries.push(("exhaustive", exhaustive));
        }
        let kinds = [
            layered.then_some("layers"),
            unit.exhaustive.as_ref().map(|_| "exhaustive"),
        ];
        let (why, fix) = &unit.words;
        for (key, words) in [("why", why), ("fix", fix)] {
            let Some(words) = words else {
                continue;
            };
            let each = kinds.iter().flatten();
            let each: Vec<_> = each
                .map(|kind| (*kind, Value::Text(words.clone())))
                .collect();
            if !each.is_empty() {
                entries.push((key, keyed(each)));
            }
        }
        self.file(None).0.add("units", entries);
    }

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
            .names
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

/// Returns a table of `entries`.
fn keyed(entries: Vec<(&'static str, Value)>) -> Value {
    Value::Table(Table {
        line: 0,
        entries: entries
            .into_iter()
            .map(|(key, value)| Entry {
                key: key.to_owned(),
                line: 0,
                value,
            })
            .collect(),
    })
}

/// What a migration writes: its documents, where each exception and
/// accept stands, and each contract's rules as a check names them.
pub(super) struct Writ {
    /// The documents, the top's first and then by their paths.
    pub(super) files: Vec<Written>,
    /// Where each exception and accept stands, by its contract and its
    /// place among the contract's.
    pub(super) placed: BTreeMap<(usize, usize), Place>,
    /// The ids of each contract's rules, in order, with its first rule's
    /// file and the paths of the units whose layers are its.
    pub(super) ruled: Vec<(Vec<String>, Option<String>, Vec<String>)>,
}

/// Returns the documents of `contracts` and `units`.
pub(super) fn writ(
    contracts: &[Drafted],
    units: &BTreeMap<String, Unit>,
    settings: &Settings,
) -> Writ {
    let mut writer = Writer {
        settings,
        names: &settings.names,
        files: BTreeMap::new(),
        placed: BTreeMap::new(),
    };
    for (path, unit) in units {
        writer.unit(path, unit);
    }
    let mut ruled = Vec::new();
    for (of, drafted) in contracts.iter().enumerate() {
        let mut ids: Vec<String> = Vec::new();
        let mut homes: Vec<Option<String>> = Vec::new();
        for rule in &drafted.rules {
            ids.push(writer.rule(drafted, rule));
            homes.push(rule.home.clone());
        }
        for (folder, layers) in &drafted.layered {
            let unit = writer.names.get(folder).cloned().unwrap_or_default();
            for layer in layers {
                ids.push(format!("{unit}/layers/{layer}"));
            }
        }
        for (at, aside) in drafted.asides.iter().enumerate() {
            let (rule, home) = match &aside.target {
                Target::Declared(rule) => {
                    let home = homes.get(*rule).cloned().flatten();
                    let id = ids.get(*rule).cloned().unwrap_or_default();
                    let prefix = home.as_deref().and_then(|home| writer.names.get(home));
                    let id = prefix
                        .and_then(|unit| id.strip_prefix(&format!("{unit}/")).map(str::to_owned))
                        .unwrap_or(id);
                    (id, home)
                }
                Target::Layer(folder, layer) => {
                    let unit = writer.names.get(folder).cloned().unwrap_or_default();
                    (format!("{unit}/layers/{layer}"), None)
                }
            };
            let place = writer.aside(aside, (rule, home.as_deref()));
            writer.placed.insert((of, at), place);
        }
        let file = drafted
            .rules
            .first()
            .map(|rule| Writer::path(rule.home.as_deref()))
            .or_else(|| (!drafted.layered.is_empty()).then(|| ROOT.to_owned()));
        let united = drafted.layered.iter().map(|(folder, _)| folder.clone());
        ruled.push((ids, file, united.collect()));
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
    settings: &Settings,
) -> Migration {
    let writ = writ(contracts, units, settings);
    let mut migrated = Vec::new();
    let mut left: Vec<Left> = Vec::new();
    let mut ignores = Ignores::default();
    for (drafted, (rules, file, units)) in contracts.iter().zip(writ.ruled) {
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
                    line: *line,
                });
            }
        }
        migrated.push(Migrated {
            id: drafted.id.clone(),
            kind: drafted.kind.clone(),
            state,
            rules,
            file: file.filter(|_| drafted.not.is_none()),
            units,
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
        universe: settings.universe.clone(),
        when: settings.when.clone(),
    }
}
