// SPDX-License-Identifier: MIT OR Apache-2.0
//! One tree of the base's rule files compared with the head's, place by place: a rule by its id, a `[[units]]` by its match, a template by its name and its rules by their ids, a local file's grants by its path, and an exception or an accept as a base declares it (3.12 of `docs/spec/check.md`).

use std::collections::BTreeMap;

use graph::Selector;

use super::held::{Held, at, top};
use super::meant::Meant;
use super::normal::{Normal, canonical, granted, normal};
use super::{Added, Altered, Part, RuleChange, RuleFiles};
use crate::document::{Table, Value};
use crate::local::folder_of;
use crate::templates::Template;

/// The keys of a rule that no comparison reads: its identity, and its
/// words.
const RULE: [&str; 3] = ["id", "why", "fix"];

/// The keys of a `[[units]]` that its comparison reads apart: its
/// identity, its words, and its grants, of which an addition alone is
/// told.
const UNITS: [&str; 6] = ["match", "why", "fix", "reads", "publishes", "open"];

/// The keys of a template that its comparison reads apart: its words, its
/// grants, and its rules, each compared by its id.
const TEMPLATE: [&str; 7] = [
    "why",
    "fix",
    "reads",
    "publishes",
    "open",
    "forbid",
    "acyclic",
];

/// The keys of the configuration's top, of a local file's and of a
/// template that hold rules.
const RULES: [&str; 2] = ["forbid", "acyclic"];

/// Returns the rule changes of `head` against `base`, one tree of the
/// base, in the order in which it finds them.
pub(super) fn against(base: &RuleFiles, head: &RuleFiles) -> Vec<RuleChange> {
    let mut changes = Vec::new();
    let (was, is) = (top(base), top(head));
    declined(&mut changes, was, is);
    rules(&mut changes, (&declared(base), &declared(head)));
    units(&mut changes, was, is);
    templates(&mut changes, was, is);
    for (path, document) in &head.locals {
        let is = Held::local(path, document, &head.declarations);
        let was = base.locals.iter().find(|(file, _)| file == path);
        let was = was.map(|(path, document)| Held::local(path, document, &base.declarations));
        let code = Selector::written_path(folder_of(path));
        grants(&mut changes, (&Part::Local(path.clone()), &code), was, is);
    }
    let roots = head
        .declarations
        .asides
        .iter()
        .map(|aside| (Part::Top, aside));
    let locals = head.declarations.locals.iter().flat_map(|local| {
        let of = Part::Local(local.file.clone());
        local.asides.iter().map(move |aside| (of.clone(), aside))
    });
    for (of, aside) in roots.chain(locals) {
        if !base.declarations.declares(aside) {
            changes.push(RuleChange {
                altered: Altered::Added(Added::Aside(aside.clone())),
                of,
                code: aside.rule.clone(),
                place: aside.place.clone(),
            });
        }
    }
    changes
}

/// Returns each table of the list of tables that `table` holds at `key`.
fn tables<'d>(table: &'d Table, key: &str) -> impl Iterator<Item = &'d Table> {
    let items = match table.entry(key).map(|entry| &entry.value) {
        Some(Value::List(items)) => items.as_slice(),
        Some(
            Value::Text(_)
            | Value::Whole(_)
            | Value::Boolean(_)
            | Value::Table(_)
            | Value::Other(_),
        )
        | None => &[],
    };
    items.iter().filter_map(|(_, item)| match item {
        Value::Table(table) => Some(table),
        Value::Text(_) | Value::Whole(_) | Value::Boolean(_) | Value::List(_) | Value::Other(_) => {
            None
        }
    })
}

/// Returns the text that `table` holds at `key`, where it holds one.
fn text<'d>(table: &'d Table, key: &str) -> Option<&'d str> {
    match table.entry(key).map(|entry| &entry.value) {
        Some(Value::Text(text)) => Some(text),
        Some(
            Value::Whole(_)
            | Value::Boolean(_)
            | Value::List(_)
            | Value::Table(_)
            | Value::Other(_),
        )
        | None => None,
    }
}

/// Adds to `changes` each default rule that the head's top `is` declines
/// and the base's top `was` does not.
fn declined(changes: &mut Vec<RuleChange>, was: Option<Held<'_>>, is: Option<Held<'_>>) {
    let Some(is) = is else {
        return;
    };
    let ids = |held: Held<'_>| {
        held.table
            .entry("decline")
            .map_or_default(|entry| granted(&entry.value, entry.line, Some("")))
    };
    let had: Vec<Normal> = was
        .map_or_default(ids)
        .into_iter()
        .map(|(_, id, _)| id)
        .collect();
    for (line, id, (written, _)) in ids(is) {
        if !had.contains(&id) {
            changes.push(RuleChange {
                altered: Altered::Declined,
                of: Part::Top,
                code: written,
                place: at(is.file, line),
            });
        }
    }
}

/// The rules that one side's rule files declare: each by the path of its
/// local file, none of the configuration's, and its table's `id`.
type Declared<'d> = BTreeMap<(Option<&'d str>, &'d str), Held<'d>>;

/// Returns the rules that `files` declare, each with what the check's
/// reader made of it.
fn declared(files: &RuleFiles) -> Declared<'_> {
    let read = &files.declarations;
    let named: BTreeMap<&str, _> = read
        .rules
        .iter()
        .map(|rule| (rule.rule.id.as_str(), rule))
        .collect();
    let top = top(files)
        .map_or_default(|top| by_id(top, |id| named.get(id).copied().map(Meant::declared)));
    let mut rules: Declared<'_> = top
        .into_iter()
        .map(|(id, held)| ((None, id), held))
        .collect();
    for (path, document) in &files.locals {
        let local = read.locals.iter().find(|local| local.file == *path);
        let given = |id: &str| local?.given.iter().find(|given| given.id == id);
        let held = Held::local(path, document, read);
        for (id, held) in by_id(held, |id| given(id).map(Meant::given)) {
            rules.insert((Some(path.as_str()), id), held);
        }
    }
    rules
}

/// Returns each rule of the table `held` by its `id`, with what `meant`
/// says that the reader made of the rule of that id.
fn by_id<'d>(
    held: Held<'d>,
    meant: impl Fn(&str) -> Option<Meant<'d>>,
) -> BTreeMap<&'d str, Held<'d>> {
    let mut rules = BTreeMap::new();
    for table in RULES.into_iter().flat_map(|key| tables(held.table, key)) {
        if let Some(id) = text(table, "id") {
            rules.insert(id, held.of(table, meant(id)));
        }
    }
    rules
}

/// Adds to `changes` each rule of `was`, the base's, that `is`, the
/// head's, does not declare, and each key of one that both declare whose
/// value differs.
fn rules(changes: &mut Vec<RuleChange>, (was, is): (&Declared<'_>, &Declared<'_>)) {
    for ((local, id), rule) in was {
        let (of, code) = match local {
            None => (Part::Rule((*id).to_owned()), (*id).to_owned()),
            Some(path) => (
                Part::LocalRule((*path).to_owned(), (*id).to_owned()),
                Selector::written_path(folder_of(path)),
            ),
        };
        compare(
            changes,
            (&of, &code),
            (Some(*rule), is.get(&(*local, *id)).copied()),
            &RULE,
        );
    }
}

/// Adds to `changes`, of the place `of` of the code `code`, its removal
/// where `was`, the base's table, stands and `is`, the head's, does not,
/// and each key of both but those of `apart` that means another thing on
/// the head: as each side's reader made it, where its value alone does not
/// say what it means, and its value in its normal form otherwise.
fn compare(
    changes: &mut Vec<RuleChange>,
    (of, code): (&Part, &str),
    (was, is): (Option<Held<'_>>, Option<Held<'_>>),
    apart: &[&str],
) {
    let change = |altered, place| RuleChange {
        altered,
        of: of.clone(),
        code: code.to_owned(),
        place,
    };
    let Some(was) = was else {
        return;
    };
    let Some(is) = is else {
        changes.push(change(Altered::Removed, at(was.file, was.table.line)));
        return;
    };
    let mut keys: Vec<&str> = was
        .table
        .entries
        .iter()
        .chain(&is.table.entries)
        .map(|entry| entry.key.as_str())
        .collect();
    keys.sort_unstable();
    keys.dedup();
    for key in keys.into_iter().filter(|key| !apart.contains(key)) {
        let value = |held: Held<'_>| {
            let entry = held.table.entry(key)?;
            Some(normal(&entry.value, held.home))
        };
        let meant = was.meant.zip(is.meant);
        let same = meant.and_then(|(one, other)| one.same(other, key));
        if !same.unwrap_or_else(|| value(was) == value(is)) {
            changes.push(change(Altered::Changed(key.to_owned()), is.place(key)));
        }
    }
}

/// Adds to `changes`, of the place `of` of the code `code`, each grant of
/// the head's table `is` that the base's, `was`, lacks: a text or an entry
/// of `reads` and `publishes`, and `open`, where it is stated and `was`
/// does not state it.
fn grants(
    changes: &mut Vec<RuleChange>,
    (of, code): (&Part, &str),
    was: Option<Held<'_>>,
    is: Held<'_>,
) {
    let added = |added, line| RuleChange {
        altered: Altered::Added(added),
        of: of.clone(),
        code: code.to_owned(),
        place: at(is.file, line),
    };
    for key in ["reads", "publishes"] {
        let Some(entry) = is.table.entry(key) else {
            continue;
        };
        let items = |held: Held<'_>| {
            held.table
                .entry(key)
                .map_or_default(|entry| granted(&entry.value, entry.line, held.home))
        };
        let had: Vec<Normal> = was
            .map_or_default(items)
            .into_iter()
            .map(|(_, item, _)| item)
            .collect();
        for (line, item, (text, to)) in granted(&entry.value, entry.line, is.home) {
            if !had.contains(&item) {
                let grant = Added::Grant {
                    key: key.to_owned(),
                    text,
                    to,
                };
                changes.push(added(grant, line));
            }
        }
    }
    let open = |table: &Table| {
        let entry = table.entry("open")?;
        (entry.value == Value::Boolean(true)).then_some(entry.line)
    };
    if let Some(line) = open(is.table)
        && was.and_then(|was| open(was.table)).is_none()
    {
        changes.push(added(Added::Open, line));
    }
}

/// Returns the match of the `[[units]]` `table` as the set that it is,
/// each path in its canonical form.
fn matched(table: &Table) -> Vec<String> {
    let mut paths = written(table);
    paths.sort();
    paths.dedup();
    paths
}

/// Returns each path of the match of the `[[units]]` `table`, in its
/// canonical form, from the top with `//`, in its order.
fn written(table: &Table) -> Vec<String> {
    let Some(entry) = table.entry("match") else {
        return Vec::new();
    };
    let items = granted(&entry.value, entry.line, Some(""));
    items
        .into_iter()
        .map(|(_, _, (text, _))| canonical(&text, Some("")))
        .collect()
}

/// Adds to `changes` each `[[units]]` of the base's top `was` that the
/// head's top `is` does not declare, by its match, and, of each that both
/// declare, each key whose value differs and each grant that the base's
/// lacks.
fn units<'d>(changes: &mut Vec<RuleChange>, was: Option<Held<'d>>, is: Option<Held<'d>>) {
    let Some(was) = was else {
        return;
    };
    let declared = |held: Held<'d>, table: &'d Table| {
        let read = held
            .read
            .units
            .iter()
            .find(|units| units.place.line == table.line);
        held.of(table, read.map(Meant::units)).unit()
    };
    let mut theirs: Vec<(Vec<String>, Held<'_>)> = is.map_or_default(|is| {
        tables(is.table, "units")
            .map(|table| (matched(table), declared(is, table)))
            .collect()
    });
    for table in tables(was.table, "units") {
        let key = matched(table);
        let paired = theirs.iter().position(|(other, _)| *other == key);
        let is = paired.map(|at| theirs.remove(at).1);
        let code = written(is.map_or(table, |is| is.table)).join(", ");
        let was = declared(was, table);
        compare(changes, (&Part::Units, &code), (Some(was), is), &UNITS);
        if let Some(is) = is {
            grants(changes, (&Part::Units, &code), Some(was), is);
        }
    }
}

/// Returns the template named `name` of the top `top`, where it declares
/// one, with what the reader made of it.
fn template<'d>(top: Held<'d>, name: &str) -> Option<Held<'d>> {
    let Some(Value::Table(templates)) = top.table.entry("templates").map(|entry| &entry.value)
    else {
        return None;
    };
    match templates.entry(name).map(|entry| &entry.value) {
        Some(Value::Table(table)) => {
            let meant = read(top, name).map(Meant::template);
            Some(top.of(table, meant).unit())
        }
        Some(
            Value::Text(_) | Value::Whole(_) | Value::Boolean(_) | Value::List(_) | Value::Other(_),
        )
        | None => None,
    }
}

/// Returns what the reader of the side of `held` made of its template
/// named `name`.
fn read<'d>(held: Held<'d>, name: &str) -> Option<&'d Template> {
    held.read
        .templates
        .iter()
        .find(|template| template.name == name)
}

/// Returns the code of the template named `name` of the top `top`: the
/// match of each `[[units]]` that applies it, joined by `, `, as 14.6 of
/// `docs/spec/rules.md` gives it.
fn applying(top: Held<'_>, name: &str) -> String {
    let units = tables(top.table, "units").filter(|table| text(table, "template") == Some(name));
    units.flat_map(written).collect::<Vec<_>>().join(", ")
}

/// Adds to `changes` each template of the base's top `was` that the
/// head's top `is` does not declare, by its name, and, of each that both
/// declare, each key whose value differs, each grant that the base's
/// lacks, and each of its rules as [`rules`] adds those of a file.
fn templates<'d>(changes: &mut Vec<RuleChange>, was: Option<Held<'d>>, is: Option<Held<'d>>) {
    let Some(was) = was else {
        return;
    };
    let Some(Value::Table(named)) = was.table.entry("templates").map(|entry| &entry.value) else {
        return;
    };
    for name in named.entries.iter().map(|entry| entry.key.as_str()) {
        let of = Part::Template(name.to_owned());
        let theirs = is.and_then(|is| template(is, name));
        let code = theirs
            .and(is)
            .map_or_else(|| applying(was, name), |is| applying(is, name));
        let ours = template(was, name);
        compare(changes, (&of, &code), (ours, theirs), &TEMPLATE);
        let (Some(ours), Some(theirs)) = (ours, theirs) else {
            continue;
        };
        grants(changes, (&of, &code), Some(ours), theirs);
        let meant = |held: Held<'d>, id: &str| {
            let given = read(held, name)?.given.iter().find(|given| given.id == id);
            given.map(Meant::given)
        };
        let given = by_id(theirs, |id| meant(theirs, id));
        for (id, rule) in by_id(ours, |id| meant(ours, id)) {
            let of = Part::TemplateRule(name.to_owned(), id.to_owned());
            compare(
                changes,
                (&of, &code),
                (Some(rule), given.get(id).copied()),
                &RULE,
            );
        }
    }
}
