// SPDX-License-Identifier: MIT OR Apache-2.0
//! The published schemas of the two rule files: that the committed files are what the code states, that each key's meaning is the page's own; in `agreed.rs`, that a schema and the engine's reading take and refuse the same files, but for what section 10 of `docs/spec/documents.md` lists.

use std::collections::BTreeSet;

use formats::{CONFIGURATION_SCHEMA, LOCAL_FILE_SCHEMA, RuleKey, RuleValue};

use crate::rule_files;

mod agreed;
mod reading;

/// The page of the configuration.
const DOCUMENTS: &str = include_str!("../../../../../../../../docs/spec/documents.md");

/// The page of the policy.
const IMPACT: &str = include_str!("../../../../../../../../docs/spec/impact.md");

/// Returns the keys of the tables that `value` holds, each table's apart.
pub(super) fn within(value: &RuleValue) -> Vec<&[RuleKey]> {
    match value {
        RuleValue::Table(keys) | RuleValue::Named(_, keys) => vec![keys],
        RuleValue::List(item) | RuleValue::SomeOf(item) => within(item),
        RuleValue::AnyOf(values) => values.iter().flat_map(within).collect(),
        RuleValue::Flag
        | RuleValue::Whole(_)
        | RuleValue::From(_)
        | RuleValue::Share(_)
        | RuleValue::Text
        | RuleValue::Formed(..)
        | RuleValue::OneOf(_) => Vec::new(),
    }
}

/// Returns `cell`, a cell of a table of a page, with each link as its text alone.
fn unlinked(cell: &str) -> String {
    let mut read = String::new();
    let mut rest = cell.trim();
    while let Some((before, after)) = rest.split_once('[') {
        let linked = after
            .split_once("](")
            .filter(|(text, _)| !text.contains('['))
            .and_then(|(text, to)| Some((text, to.split_once(')')?.1)));
        read.push_str(before);
        if let Some((text, after)) = linked {
            read.push_str(text);
            rest = after;
        } else {
            read.push('[');
            rest = after;
        }
    }
    read.push_str(rest);
    read
}

/// Returns each key that the tables of keys of `page` list, with the other cells of its row.
fn listed(page: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in page.lines().map(str::trim) {
        if !line.starts_with('|') {
            inside = false;
        } else if line.starts_with("| Key |") {
            inside = true;
        } else if inside && !line.starts_with("|---") {
            let mut cells = line.trim_matches('|').split(" | ").map(unlinked);
            let names = cells.next().unwrap_or_default();
            let cells: Vec<String> = cells.collect();
            let names = names.split('`').skip(1).step_by(2);
            rows.extend(names.map(|name| (name.to_owned(), cells.clone())));
        }
    }
    rows
}

/// A row of a table of keys: the key, and the row's other cells.
type Row = (String, Vec<String>);

/// Returns whether `row` is that of `key`: of its name, with a cell that its meaning opens.
fn states(row: &Row, (name, says): (&str, &str)) -> bool {
    row.0 == name && row.1.iter().any(|cell| cell.starts_with(says))
}

/// Puts in `told` each key of `keys` and of the tables within them, with its meaning, and returns each, by its path under `above`, whose meaning opens no cell of a row of `rows` of its name, and which `beside`, the rows of the table that holds its own, does not name.
fn told(
    keys: &[RuleKey],
    (above, beside): (&str, &[&Row]),
    rows: &[Row],
    told: &mut BTreeSet<(String, String)>,
) -> Vec<String> {
    let own: Vec<&Row> = rows
        .iter()
        .filter(|row| keys.iter().any(|key| states(row, (key.name, key.says))))
        .collect();
    let mut untold = Vec::new();
    for key in keys {
        let path = format!("{above}{}", key.name);
        let quoted = format!("`{}`", key.name);
        let stated = rows.iter().any(|row| states(row, (key.name, key.says)));
        let mut cells = beside.iter().flat_map(|row| &row.1);
        if !stated && !cells.any(|cell| cell.contains(&quoted)) {
            untold.push(path.clone());
        }
        told.insert((key.name.to_owned(), key.says.to_owned()));
        for inner in within(&key.holds) {
            let at = format!("{path}.");
            untold.extend(self::told(inner, (&at, &own), rows, told));
        }
    }
    untold
}

/// Each committed schema of a rule file is what the code states, and carries the version of its format in its name and in its `$id`.
///
/// Scenario: the two rule files are asked for what the repository commits of each, and the text is set beside the committed file.
///
/// Expected behavior:
/// - the files are `schemas/configuration.v1.json` and `schemas/local-file.v1.json`, and the schemas name themselves `configuration.v1` and `local-file.v1`;
/// - each committed text is the code's, byte for byte, so that one edited by hand fails here.
#[test]
fn each_committed_schema_of_a_rule_file_is_what_the_code_states() {
    let files = rule_files().map(|file| file.generated());

    let named = files.each_ref().map(|file| {
        let schema = file.schema.as_ref();
        let id = schema.and_then(|schema| schema.get("$id")?.as_str());
        (file.path.as_str(), id)
    });
    assert_eq!(
        named,
        [
            ("schemas/configuration.v1.json", Some("configuration.v1")),
            ("schemas/local-file.v1.json", Some("local-file.v1")),
        ]
    );
    for (file, committed) in files.iter().zip([CONFIGURATION_SCHEMA, LOCAL_FILE_SCHEMA]) {
        assert_eq!(file.text, committed, "{}", file.path);
    }
}

/// Each key of the two schemas says what its page says of it, and each key that a page's tables list is in one.
///
/// Scenario: the tables of keys of `docs/spec/documents.md` and that of 7.3 of `docs/spec/impact.md` are read, each link as its text, and set beside the keys of the two rule files and of every table within them.
///
/// Expected behavior:
/// - the meaning of each key opens a cell of a row of its name; or, for a key of a table that the page states in a row of the table that holds it, as `units.when.layers` in that of `when`, such a row names it;
/// - each row of the pages' tables has a key of its name in one of the schemas, whose meaning opens a cell of the row.
#[test]
fn each_key_of_the_schemas_says_what_its_page_says_of_it() {
    let rows = [listed(DOCUMENTS), listed(IMPACT)].concat();
    let mut said = BTreeSet::new();

    let untold: Vec<String> = rule_files()
        .iter()
        .flat_map(|file| told(&file.keys, ("", &[]), &rows, &mut said))
        .collect();

    assert_eq!(untold, Vec::<String>::new());
    let unread: Vec<&str> = rows
        .iter()
        .filter(|row| !said.iter().any(|(key, says)| states(row, (key, says))))
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(unread, Vec::<&str>::new());
    assert!(rows.len() > 50, "{} rows are read", rows.len());
}

/// Puts in `found` each key of `keys`, and of the tables within them, whose meaning says that it holds a table of some keys, by its path under `above`: the names that the meaning gives, and those that the table holds.
fn tables(keys: &[RuleKey], above: &str, found: &mut Vec<(String, [BTreeSet<String>; 2])>) {
    for key in keys {
        let path = format!("{above}{}", key.name);
        let inner = within(&key.holds);
        let listed = key.says.strip_prefix("a table of `").and_then(|rest| {
            let end = rest.find(", each").or_else(|| rest.find(", a "))?;
            rest.get(..end)
        });
        if let (Some(listed), Some(held)) = (listed, inner.first()) {
            let named = listed.split('`').step_by(2).map(str::to_owned).collect();
            let held = held.iter().map(|key| key.name.to_owned()).collect();
            found.push((path.clone(), [named, held]));
        }
        for inner in inner {
            tables(inner, &format!("{path}."), found);
        }
    }
}

/// Where a key's meaning says that it holds a table of some keys, those are the keys that the table holds where it stands.
///
/// Scenario: each key of the two rule files, and of every table within them, whose meaning opens with a table of keys is read: the names that the meaning lists, and the keys of its table.
///
/// Expected behavior:
/// - the two are the same for each, so that the `when`, the `mechanisms`, the `why` and the `fix` of a template, which hold no `levels`, name none;
/// - the nine are read: those four of a `[[units]]` and of a template, and the template's `exceptions`.
#[test]
fn a_meaning_that_lists_the_keys_of_a_table_lists_those_that_it_holds_where_it_stands() {
    let mut found = Vec::new();

    for file in rule_files() {
        tables(&file.keys, "", &mut found);
    }

    let apart = found.iter().filter(|(_, [named, held])| named != held);
    let apart: Vec<&str> = apart.map(|(path, _)| path.as_str()).collect();
    assert_eq!(apart, Vec::<&str>::new());
    assert_eq!(found.len(), 9, "{found:?}");
}
