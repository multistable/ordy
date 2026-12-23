// SPDX-License-Identifier: MIT OR Apache-2.0
//! A key's table read alone among the rules and the asides, held to its file read whole: of every key of every table of a configuration and of a local file, both say alike whether it is at its default.

use super::{File, declared, defaulted, local, without};
use crate::document::{Entry, Table, Value};
use crate::local::read_local;
use crate::read::read;

/// The labels of every mechanism, as `mechanisms` writes them.
const EVERY: [&str; 8] = [
    "import statement",
    "parent package",
    "conftest",
    "string",
    "declared",
    "basedir",
    "discovery",
    "child program",
];

/// Returns the text `text`.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the list of `texts`, each at line `line`.
fn texts(line: u32, texts: &[&str]) -> Value {
    Value::List(texts.iter().map(|each| (line, text(each))).collect())
}

/// Returns the entry `key`, at line `line`, holding `value`.
fn entry(key: &str, line: u32, value: Value) -> Entry {
    Entry {
        key: key.to_owned(),
        line,
        value,
    }
}

/// Returns the table at line `line` holding `keys`, each on the line after
/// the one before.
fn table(line: u32, keys: &[(&str, Value)]) -> Table {
    let entries = keys.iter().zip(line + 1..);
    Table {
        line,
        entries: entries
            .map(|((key, value), at)| entry(key, at, value.clone()))
            .collect(),
    }
}

/// Returns the entry `key` holding the array of `tables`.
fn tables(key: &str, tables: Vec<Table>) -> Entry {
    let line = tables.first().map_or(1, |first| first.line);
    let items = tables
        .into_iter()
        .map(|each| (each.line, Value::Table(each)));
    entry(key, line, Value::List(items.collect()))
}

/// Returns whether `key` of `table` is at its default as `file` read whole
/// says: the reference that [`defaulted`] is held to.
fn whole(file: File<'_>, table: &Table, key: &str) -> bool {
    let lacking = without(file.document, table, Some(key));
    if file.local {
        let meant = |document: &Table| read_local(document, file.path).ok().map(local);
        meant(file.document).is_some_and(|all| meant(&lacking) == Some(all))
    } else {
        let meant = |document: &Table| read(document, file.path).ok().map(declared);
        meant(file.document).is_some_and(|all| meant(&lacking) == Some(all))
    }
}

/// Returns each key of `table` and of every table that it holds, with the
/// table that holds it.
fn keys(table: &Table) -> Vec<(&Table, &str)> {
    let mut found = Vec::new();
    for each in &table.entries {
        found.push((table, each.key.as_str()));
        found.extend(within(&each.value));
    }
    found
}

/// Returns the keys of every table that `value` holds, as [`keys`] does.
fn within(value: &Value) -> Vec<(&Table, &str)> {
    match value {
        Value::Table(inner) => keys(inner),
        Value::List(items) => items.iter().flat_map(|(_, item)| within(item)).collect(),
        Value::Text(_) | Value::Whole(_) | Value::Boolean(_) | Value::Other(_) => Vec::new(),
    }
}

/// Returns, of every key of `file`, those that [`defaulted`] finds at their
/// default, each with the line of its table, having held it to [`whole`] on
/// each.
fn held(file: File<'_>) -> Vec<(u32, &str)> {
    let mut defaults = Vec::new();
    for (table, key) in keys(file.document) {
        let alone = defaulted(file, table, key);
        assert_eq!(
            alone,
            whole(file, table, key),
            "{key} at line {}",
            table.line
        );
        if alone {
            defaults.push((table.line, key));
        }
    }
    defaults
}

/// Of every key of a configuration, reading its table alone among the rules and the asides says what reading the whole file says.
///
/// Scenario: a configuration that declines a default rule; holds two forbids, one stating `mode`, `possible`, `direct` and `mechanisms` at their defaults and one `possible` and `direct` away from them; an acyclic at its default `mode`; an exception and an accept; the units of `shop/*`, which apply the template `service`, and of `lib/*`, not exhaustive; and the template, whose forbid holds at its default `mode`.
///
/// Expected behavior:
/// - the file reads;
/// - of each key of each table, both readings say alike whether it is at its default;
/// - eight keys are at their default: the first forbid's four, the acyclic's `mode`, the `exhaustive` of `lib/*`, and the template's forbid's `mode` and `direct`.
#[test]
fn a_configuration_s_table_read_alone_says_what_its_file_says() {
    let sets = |from, to| [("from", text(from)), ("to", text(to))];
    let defaults = [
        ("mode", text("hold")),
        ("possible", text("report")),
        ("direct", Value::Boolean(false)),
        ("mechanisms", texts(8, &EVERY)),
    ];
    let away = [
        ("possible", text("hold")),
        ("direct", Value::Boolean(true)),
        ("why", text("Known.")),
    ];
    let forbid = |line, id, more: &[(&str, Value)]| {
        let keys = [
            &[("id", text(id))],
            &sets("shop/domain", "shop/infra")[..],
            more,
        ]
        .concat();
        table(line, &keys)
    };
    let aside = |line, more: &[(&str, Value)]| {
        let keys = [&sets("shop/domain/a.py", "shop/infra/b.py")[..], more].concat();
        table(line, &keys)
    };
    let given = table(
        41,
        &[
            ("id", text("no-client")),
            ("from", text("domain")),
            ("to", text("client")),
            ("mode", text("hold")),
            ("direct", Value::Boolean(false)),
        ],
    );
    let mut service = table(40, &[("reads", texts(40, &[".."]))]);
    service.entries.push(tables("forbid", vec![given]));
    let templates = Table {
        line: 39,
        entries: vec![entry("service", 40, Value::Table(service))],
    };
    let document = Table {
        line: 1,
        entries: vec![
            entry("decline", 1, texts(1, &["ordy/no-cycle-at-import"])),
            tables(
                "forbid",
                vec![forbid(2, "kept", &defaults), forbid(12, "lowered", &away)],
            ),
            tables(
                "acyclic",
                vec![table(
                    20,
                    &[
                        ("id", text("flat")),
                        ("members", text("shop/*")),
                        ("mode", text("hold")),
                    ],
                )],
            ),
            tables(
                "exceptions",
                vec![aside(
                    24,
                    &[("rule", text("kept")), ("why", text("Known."))],
                )],
            ),
            tables(
                "accept",
                vec![aside(
                    28,
                    &[
                        ("rule", text("lowered")),
                        ("why", text("Known.")),
                        ("owner", text("the shop")),
                    ],
                )],
            ),
            tables(
                "units",
                vec![
                    table(
                        33,
                        &[("match", text("shop/*")), ("template", text("service"))],
                    ),
                    table(
                        36,
                        &[
                            ("match", text("lib/*")),
                            ("exhaustive", Value::Boolean(false)),
                        ],
                    ),
                ],
            ),
            entry("templates", 39, Value::Table(templates)),
        ],
    };
    let file = File {
        path: "ordy.toml",
        document: &document,
        local: false,
    };

    assert_eq!(read(&document, "ordy.toml").err(), None);
    assert_eq!(
        held(file),
        [
            (2, "mode"),
            (2, "possible"),
            (2, "direct"),
            (2, "mechanisms"),
            (20, "mode"),
            (36, "exhaustive"),
            (41, "mode"),
            (41, "direct"),
        ]
    );
}

/// Of every key of a local file, reading its table alone among the rules and the asides says what reading the whole file says.
///
/// Scenario: a local file of `shop/domain` that reads `../infra`, holds a forbid at its default `mode` and one lowered, and an exception of the first.
///
/// Expected behavior:
/// - the file reads;
/// - of each key of each table, both readings say alike whether it is at its default;
/// - one key is at its default: the first forbid's `mode`.
#[test]
fn a_local_file_s_table_read_alone_says_what_its_file_says() {
    let forbid = |line, id, mode| {
        table(
            line,
            &[
                ("id", text(id)),
                ("from", text(".")),
                ("to", text("//lib")),
                ("mode", text(mode)),
            ],
        )
    };
    let exception = table(
        12,
        &[
            ("rule", text("no-lib")),
            ("from", text("a.py")),
            ("to", text("//lib/x.py")),
            ("why", text("Known.")),
        ],
    );
    let document = Table {
        line: 1,
        entries: vec![
            entry("reads", 1, texts(1, &["../infra"])),
            tables(
                "forbid",
                vec![forbid(2, "no-lib", "hold"), forbid(7, "no-kit", "report")],
            ),
            tables("exceptions", vec![exception]),
        ],
    };
    let file = File {
        path: "shop/domain/ordy.toml",
        document: &document,
        local: true,
    };

    assert_eq!(read_local(&document, file.path).err(), None);
    assert_eq!(held(file), [(2, "mode")]);
}
