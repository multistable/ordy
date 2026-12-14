// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `[[units]]` read as what it declares of the units that its match makes: their names, their layers and levels, the points, grants and words of their structural rules, and whether they are open and exhaustive (section 3 of `docs/spec/documents.md`, section 13 of `docs/spec/rules.md`).

use graph::{Point, Selector};
use rules::{Mode, Place};

use crate::document::Value;
use crate::fault::Reason;
use crate::keys::Keyed;
use crate::values::{At, Faults, Key};

/// One level of a unit's layers or of a match's levels: its members, by
/// their paths inside the unit or by their units' names, and whether they
/// may load each other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    /// The members, in the order written.
    pub members: Vec<String>,
    /// Whether the members of the level may load each other: a text alone,
    /// or a table's `open`; peers written as an array may not.
    pub open: bool,
}

/// What a declaration of units says of each of its structural rules, where
/// it says it: of `reads`, `publishes`, `layers` and `levels`, and of what
/// is not exhaustive.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    /// Of the rule `<unit>/reads`.
    pub reads: Option<String>,
    /// Of the rule `<unit>/publishes`.
    pub publishes: Option<String>,
    /// Of each rule `<unit>/layers/<layer>`.
    pub layers: Option<String>,
    /// Of the rule `<unit>/levels`.
    pub levels: Option<String>,
    /// Of a child that no layer declares.
    pub exhaustive: Option<String>,
}

/// The mechanisms that each structural rule of a declaration of units
/// follows, by their labels; none names every mechanism (1.9 of
/// `docs/spec/rules.md`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mechanisms {
    /// Of each rule `<unit>/layers/<layer>`.
    pub layers: Vec<&'static str>,
    /// Of the rule `<unit>/levels`.
    pub levels: Vec<&'static str>,
    /// Of the rule `<unit>/reads`.
    pub reads: Vec<&'static str>,
    /// Of the rule `<unit>/publishes`.
    pub publishes: Vec<&'static str>,
}

/// What one `[[units]]` declares, before it is read on a tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Units {
    /// The paths and globs that it matches, from the codebase's top.
    pub matched: Vec<String>,
    /// The pattern that names each unit, where it gives one.
    pub name: Option<String>,
    /// The layers of each unit, top first, by their paths inside it.
    pub layers: Vec<Level>,
    /// The levels of the units that it matches, top first, by their names.
    pub levels: Vec<Level>,
    /// The point of each unit's rules of its layers, where it states one.
    pub when_layers: Option<Point>,
    /// The point of each unit's rule of its level, where it states one.
    pub when_levels: Option<Point>,
    /// The mechanisms that each structural rule follows.
    pub mechanisms: Mechanisms,
    /// What each unit may name outside it, as written, read from the unit.
    pub reads: Vec<String>,
    /// What of each unit outsiders may name, as written, read from the
    /// unit.
    pub publishes: Vec<String>,
    /// What of each unit the units or folders of a `to` alone may name, as
    /// written, read from the unit.
    pub publishes_to: Vec<PublishedTo>,
    /// The line of each text of `reads`, in their order.
    pub reads_at: Vec<u32>,
    /// The line of each text of `publishes`, in their order.
    pub publishes_at: Vec<u32>,
    /// Whether each unit is open: it has no rule of what it reads and
    /// publishes.
    pub open: bool,
    /// Whether each unit is exhaustive, with the paths inside it that need
    /// no layer, where it is.
    pub exhaustive: Option<Vec<String>>,
    /// What its rules do with their new breaches.
    pub mode: Mode,
    /// Why each of its rules holds.
    pub why: Words,
    /// What to do with a breach of each.
    pub fix: Words,
    /// Where it is declared.
    pub place: Place,
}

/// Reads the `[[units]]` of `at`, in the file at `file`; none where a key
/// that it needs is lacking or at fault.
pub(crate) fn units(faults: &mut Faults, at: At<'_>, file: &str) -> Option<Units> {
    crate::read::held(faults, at);
    let key = |key| at.key(key);
    let matched = key("match").and_then(|key| matched(faults, &key));
    let homes: Vec<String> = matched.clone().unwrap_or_default();
    let name = key("name").and_then(|key| named(faults, &key, &homes));
    let layers = key("layers").map_or_else(Vec::new, |key| {
        levels(faults, &key, Keyed::Layers, at.place)
    });
    let levels = key("levels").map_or_else(Vec::new, |key| {
        levels(faults, &key, Keyed::Levels, at.place)
    });
    let (when_layers, when_levels) = whens(faults, at);
    let mechanisms = mechanisms(faults, at);
    let reads = key("reads").map_or_else(Vec::new, |key| read_lined(faults, &key, &homes));
    let (publishes, publishes_to) = key("publishes").map_or_else(Default::default, |key| {
        published(faults, &key, at.place, &homes)
    });
    let (reads_at, reads) = reads.into_iter().unzip();
    let (publishes_at, publishes) = publishes.into_iter().unzip();
    let open = key("open")
        .and_then(|key| faults.boolean(&key))
        .unwrap_or(false);
    let exhaustive = key("exhaustive").and_then(|key| exhaustive(faults, &key, at.place, &homes));
    let mode = crate::read::mode(faults, at);
    let why = words(faults, at, "why", Keyed::Why);
    let fix = words(faults, at, "fix", Keyed::Fix);
    for level in &layers {
        for member in &level.members {
            if !inside(member) {
                let reason = Reason::Layer {
                    text: member.clone(),
                };
                faults.add(key("layers"), reason);
            }
        }
    }
    Some(Units {
        matched: matched?,
        name,
        layers,
        levels,
        when_layers,
        when_levels,
        mechanisms,
        reads,
        publishes,
        publishes_to,
        reads_at,
        publishes_at,
        open,
        exhaustive,
        mode,
        why,
        fix,
        place: Place {
            file: file.to_owned(),
            line: at.table.line,
        },
    })
}

/// Returns whether `path` is a path inside a unit: one part at least, none
/// empty, `.`, `..` or a glob, and not from the top.
fn inside(path: &str) -> bool {
    !path.is_empty()
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != ".." && !part.contains('*'))
}

/// Returns the paths and globs from the top that `key`, a match, writes:
/// a text or an array of texts, each a path.
fn matched(faults: &mut Faults, key: &Key<'_>) -> Option<Vec<String>> {
    let texts = faults.paths(key)?;
    let mut paths = Vec::new();
    for (line, text) in texts {
        match Selector::read(text, "")
            .ok()
            .as_ref()
            .and_then(Selector::glob)
        {
            Some(path) if !path.is_empty() => paths.push(path.to_owned()),
            Some(_) | None => faults.push(
                Reason::Match {
                    text: text.to_owned(),
                }
                .at(line),
            ),
        }
    }
    Some(paths)
}

/// Returns the pattern that `key`, a `name`, writes: a text whose `*` take
/// the parts that the `*` of the match stand for, in their order, and no
/// more of them than the match has; `homes` are the match's paths.
fn named(faults: &mut Faults, key: &Key<'_>, homes: &[String]) -> Option<String> {
    let name = faults.words(key)?;
    let stars = |text: &str| text.matches('*').count();
    let fewest = homes.iter().map(|home| stars(home)).min().unwrap_or(0);
    if stars(&name) > fewest || !name.split('/').all(|part| !part.is_empty()) {
        faults.add(Some(*key), Reason::Name { name: name.clone() });
        return None;
    }
    Some(name)
}

/// Returns the levels that `key`, a `layers` or a `levels`, writes, top
/// first: each a text, an array of texts, or a table of the kind `keyed`
/// whose `open` holds an array of texts.
fn levels(faults: &mut Faults, key: &Key<'_>, keyed: Keyed, place: usize) -> Vec<Level> {
    const WANTS: &str =
        "an array whose items are strings, arrays of strings, or tables with `open`";
    let Value::List(items) = &key.entry.value else {
        faults.shape_of(key, (key.entry.line, &key.entry.value), WANTS);
        return Vec::new();
    };
    if items.is_empty() {
        faults.push(Reason::Empty { key: key.path() }.at(key.entry.line));
    }
    let mut levels = Vec::new();
    for (line, item) in items {
        let members = match item {
            Value::Text(text) => Some((vec![text.clone()], true)),
            Value::List(peers) => {
                let texts: Vec<String> = peers
                    .iter()
                    .filter_map(|(at, peer)| match peer {
                        Value::Text(text) => Some(text.clone()),
                        Value::Whole(_)
                        | Value::Boolean(_)
                        | Value::List(_)
                        | Value::Table(_)
                        | Value::Other(_) => {
                            faults.shape_of(key, (*at, peer), WANTS);
                            None
                        }
                    })
                    .collect();
                Some((texts, false))
            }
            Value::Table(table) => {
                let at = At {
                    keyed,
                    place,
                    table,
                };
                crate::read::held(faults, at);
                let open = at.key("open").and_then(|open| faults.paths(&open));
                open.map(|open| {
                    (
                        open.into_iter().map(|(_, text)| text.to_owned()).collect(),
                        true,
                    )
                })
            }
            Value::Whole(_) | Value::Boolean(_) | Value::Other(_) => {
                faults.shape_of(key, (*line, item), WANTS);
                None
            }
        };
        if let Some((members, open)) = members {
            if members.iter().any(String::is_empty) || members.is_empty() {
                faults.push(Reason::Empty { key: key.path() }.at(*line));
            }
            levels.push(Level { members, open });
        }
    }
    levels
}

/// Reads the `when` of the `[[units]]` of `at`: the point of its rules of
/// layers and of levels, each where it states one.
fn whens(faults: &mut Faults, at: At<'_>) -> (Option<Point>, Option<Point>) {
    let Some(table) = at.key("when").and_then(|key| faults.table(&key)) else {
        return (None, None);
    };
    let when = At {
        keyed: Keyed::When,
        place: at.place,
        table,
    };
    crate::read::held(faults, when);
    let point = |faults: &mut Faults, key| when.key(key).and_then(|key| faults.point(&key));
    (point(faults, "layers"), point(faults, "levels"))
}

/// Reads the `mechanisms` of the `[[units]]` of `at`: the labels of the
/// mechanisms that each of its structural rules follows.
fn mechanisms(faults: &mut Faults, at: At<'_>) -> Mechanisms {
    let Some(table) = at.key("mechanisms").and_then(|key| faults.table(&key)) else {
        return Mechanisms::default();
    };
    let held = At {
        keyed: Keyed::Mechanisms,
        place: at.place,
        table,
    };
    crate::read::held(faults, held);
    let mut labels = |key| {
        held.key(key)
            .and_then(|key| faults.mechanisms(&key))
            .unwrap_or_default()
    };
    Mechanisms {
        layers: labels("layers"),
        levels: labels("levels"),
        reads: labels("reads"),
        publishes: labels("publishes"),
    }
}

/// Reads the words of `name`, `why` or `fix`, of the `[[units]]` of `at`,
/// a table of the kind `keyed`.
fn words(faults: &mut Faults, at: At<'_>, name: &str, keyed: Keyed) -> Words {
    let Some(table) = at.key(name).and_then(|key| faults.table(&key)) else {
        return Words::default();
    };
    let held = At {
        keyed,
        place: at.place,
        table,
    };
    crate::read::held(faults, held);
    let mut said = |key| held.key(key).and_then(|key| faults.words(&key));
    Words {
        reads: said("reads"),
        publishes: said("publishes"),
        layers: said("layers"),
        levels: said("levels"),
        exhaustive: said("exhaustive"),
    }
}

/// A path of a unit published to the units or folders of a `to` alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedTo {
    /// The path, as written, read from the unit.
    pub path: String,
    /// The units and folders that may name it, as written, read from the
    /// unit.
    pub to: Vec<String>,
    /// The line of the entry.
    pub line: u32,
}

/// Returns the folder of the shallowest unit that `home`, a path or a glob
/// of a match, may name: each part that holds `*` one part, and `**` none.
fn shallowest(home: &str) -> String {
    let parts = home.split('/').filter(|part| *part != "**");
    let parts = parts.map(|part| if part.contains('*') { "unit" } else { part });
    parts.collect::<Vec<_>>().join("/")
}

/// Returns the texts that `key` holds, each a set read from a unit of the
/// match whose paths are `homes`: a text or an array of texts, each of
/// which writes a selector from the shallowest unit of each home.
fn read_from(faults: &mut Faults, key: &Key<'_>, homes: &[String]) -> Vec<String> {
    let read = read_lined(faults, key, homes).into_iter();
    read.map(|(_, text)| text).collect()
}

/// Returns what [`read_from`] returns, each text with its line.
fn read_lined(faults: &mut Faults, key: &Key<'_>, homes: &[String]) -> Vec<(u32, String)> {
    let Some(texts) = faults.paths(key) else {
        return Vec::new();
    };
    let read = texts
        .into_iter()
        .filter(|(line, text)| read_one(faults, (key.path(), *line, text), homes));
    read.map(|(line, text)| (line, text.to_owned())).collect()
}

/// Returns what `key`, a `publishes`, writes: its paths published to every
/// outsider, and those published to the units or folders of a `to` alone,
/// each a table of `path` and `to`; each text a set read from a unit of
/// the match whose paths are `homes`, and each of a `to` a folder's path
/// or a set of units.
fn published(
    faults: &mut Faults,
    key: &Key<'_>,
    place: usize,
    homes: &[String],
) -> (Vec<(u32, String)>, Vec<PublishedTo>) {
    const WANTS: &str =
        "a string, or an array whose items are strings or tables with `path` and `to`";
    let Value::List(items) = &key.entry.value else {
        return (read_lined(faults, key, homes), Vec::new());
    };
    if items.is_empty() {
        faults.push(Reason::Empty { key: key.path() }.at(key.entry.line));
    }
    let (mut publishes, mut publishes_to) = (Vec::new(), Vec::new());
    for (line, item) in items {
        match item {
            Value::Text(text) => {
                if text.is_empty() {
                    faults.push(Reason::Empty { key: key.path() }.at(*line));
                } else if read_one(faults, (key.path(), *line, text), homes) {
                    publishes.push((*line, text.clone()));
                }
            }
            Value::Table(table) => {
                let at = At {
                    keyed: Keyed::Publishes,
                    place,
                    table,
                };
                crate::read::held(faults, at);
                let path = at.key("path").and_then(|path| {
                    let text = faults.words(&path)?;
                    read_one(faults, (path.path(), path.entry.line, &text), homes).then_some(text)
                });
                let to = at.key("to").map(|to| {
                    let texts = read_from(faults, &to, homes);
                    for text in &texts {
                        if !consumers(text, homes) {
                            let reason = Reason::Consumer { text: text.clone() };
                            faults.add(Some(to), reason);
                        }
                    }
                    texts
                });
                if let (Some(path), Some(to)) = (path, to) {
                    publishes_to.push(PublishedTo {
                        path,
                        to,
                        line: *line,
                    });
                }
            }
            Value::Whole(_) | Value::Boolean(_) | Value::List(_) | Value::Other(_) => {
                faults.shape_of(key, (*line, item), WANTS);
            }
        }
    }
    (publishes, publishes_to)
}

/// Returns whether `text`, read from each of `homes`, writes the units or
/// folders that a `to` may name: a path or a glob none of whose last parts
/// is a module's file, or a set of units.
fn consumers(text: &str, homes: &[String]) -> bool {
    homes.iter().all(|home| {
        Selector::read(text, &shallowest(home)).is_ok_and(|set| {
            let file = |path: &str| {
                let ending = std::path::Path::new(path).extension();
                ending.is_some_and(|ending| {
                    ending.eq_ignore_ascii_case("py") || ending.eq_ignore_ascii_case("pyi")
                })
            };
            set.names_units() || set.glob().is_some_and(|path| !file(path))
        })
    })
}

/// Returns whether `text`, at `line` of the key at `path`, writes a set
/// read from the shallowest unit of each of `homes`; adds why where it
/// does not.
fn read_one(
    faults: &mut Faults,
    (path, line, text): (String, u32, &str),
    homes: &[String],
) -> bool {
    let refused = homes
        .iter()
        .find_map(|home| Selector::read(text, &shallowest(home)).err());
    let Some(refusal) = refused else {
        return true;
    };
    let reason = Reason::Selector {
        key: path,
        text: text.to_owned(),
        refusal,
    };
    faults.push(reason.at(line));
    false
}

/// Returns what `key`, an `exhaustive`, says: none for `false`, no path for
/// `true`, and the paths of its table's `except`.
fn exhaustive(
    faults: &mut Faults,
    key: &Key<'_>,
    place: usize,
    homes: &[String],
) -> Option<Vec<String>> {
    match &key.entry.value {
        Value::Boolean(true) => Some(Vec::new()),
        Value::Boolean(false) => None,
        Value::Table(table) => {
            let at = At {
                keyed: Keyed::Exhaustive,
                place,
                table,
            };
            crate::read::held(faults, at);
            let except = at.key("except")?;
            let paths = read_from(faults, &except, homes);
            for path in &paths {
                if !inside(path) {
                    faults.add(Some(except), Reason::Layer { text: path.clone() });
                }
            }
            Some(paths)
        }
        Value::Text(_) | Value::Whole(_) | Value::List(_) | Value::Other(_) => {
            const WANTS: &str = "a boolean, or a table with `except`";
            faults.shape_of(key, (key.entry.line, &key.entry.value), WANTS);
            None
        }
    }
}
