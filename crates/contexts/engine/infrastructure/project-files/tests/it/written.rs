// SPDX-License-Identifier: MIT OR Apache-2.0
//! The writer of a configuration's document held to the reader: each document that it writes reads back, through `Projects::document`, as the same tables, whatever their keys' order.

use declarations::{Entry, Table, Value};
use model::declarations as drawn;
use model::laws::{Mix, Model, Random, document, graph};
use ordy_project_files::{ProjectFiles, written};
use ports::Projects;

/// Returns `table` with no line, each table's keys in the order of their
/// names, so that two documents that hold the same tables compare equal.
fn plain(table: &Table) -> Table {
    let mut entries: Vec<Entry> = table
        .entries
        .iter()
        .map(|entry| Entry {
            key: entry.key.clone(),
            line: 0,
            value: plain_value(&entry.value),
        })
        .collect();
    entries.sort_by(|one, other| one.key.cmp(&other.key));
    Table { line: 0, entries }
}

/// Returns `value` with no line, as [`plain`] returns a table.
fn plain_value(value: &Value) -> Value {
    match value {
        Value::List(items) => Value::List(
            items
                .iter()
                .map(|(_, item)| (0, plain_value(item)))
                .collect(),
        ),
        Value::Table(table) => Value::Table(plain(table)),
        Value::Text(_) | Value::Whole(_) | Value::Boolean(_) | Value::Other(_) => value.clone(),
    }
}

/// Returns the document of the model's `given`.
fn of_model(given: &drawn::Table) -> Table {
    let entries = given.entries.iter().map(|entry| Entry {
        key: entry.key.clone(),
        line: entry.line,
        value: of_model_value(&entry.value),
    });
    Table {
        line: given.line,
        entries: entries.collect(),
    }
}

/// Returns the value of the model's `given`.
fn of_model_value(given: &drawn::Value) -> Value {
    match given {
        drawn::Value::Text(text) => Value::Text(text.clone()),
        drawn::Value::Whole(number) => Value::Whole(*number),
        drawn::Value::Boolean(flag) => Value::Boolean(*flag),
        drawn::Value::List(items) => Value::List(
            items
                .iter()
                .map(|(line, item)| (*line, of_model_value(item)))
                .collect(),
        ),
        drawn::Value::Table(held) => Value::Table(of_model(held)),
        drawn::Value::Other => Value::Other("a date or a time"),
    }
}

/// Returns `document` written and read back by the reader.
#[expect(
    clippy::unwrap_used,
    reason = "a document that does not write, or whose text does not read, fails the test, as an assertion does"
)]
fn again(document: &Table) -> Table {
    let text = written(document).unwrap();
    ProjectFiles
        .document(text.as_bytes(), &[])
        .unwrap()
        .unwrap()
}

/// Returns a table of `entries`.
fn keyed(entries: Vec<(&str, Value)>) -> Value {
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

/// Returns a text.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns an array of `values`.
fn list(values: Vec<Value>) -> Value {
    Value::List(values.into_iter().map(|value| (0, value)).collect())
}

/// A document of every shape that a configuration holds reads back as written.
///
/// Scenario: a document of a `[[forbid]]` whose sets are a text and an array and whose `why` holds quotes, a backslash, a line break, a tab and a character outside ASCII; an `[[acyclic]]`; a `[[units]]` whose layers are a text, an array of peers and a table of open peers, with tables of `when`, `mechanisms`, `why` and `fix` and an `exhaustive` table; an `[[exceptions]]` and an `[[accept]]`; written and read back.
///
/// Expected behavior:
/// - it reads back as the same tables, each key with the same value.
#[test]
fn a_document_of_every_shape_reads_back_as_written() {
    let forbid = keyed(vec![
        ("id", text("orders-reach-no-sdk")),
        (
            "from",
            text("\"//contexts/a b\" except //contexts/orders/x.py"),
        ),
        ("to", list(vec![text("//sdk/pay"), text("ext:httpx")])),
        ("direct", Value::Boolean(true)),
        ("mechanisms", list(vec![text("import statement")])),
        ("possible", text("hold")),
        ("why", text("It says \"no\" \\ here,\nthen\there: café.")),
    ]);
    let acyclic = keyed(vec![
        ("id", text("apart-shop-1")),
        ("members", list(vec![text("unit:web"), text("unit:app")])),
        (
            "avoiding",
            text("\"//src/shop\" except (\"//src/shop/web.py\")"),
        ),
    ]);
    let layers = list(vec![
        text("web"),
        list(vec![text("app"), text("api")]),
        keyed(vec![("open", list(vec![text("domain"), text("models")]))]),
    ]);
    let units = keyed(vec![
        ("match", text("src/shop")),
        ("name", text("contexts-shop")),
        ("open", Value::Boolean(true)),
        ("layers", layers),
        (
            "exhaustive",
            keyed(vec![("except", list(vec![text("cli")]))]),
        ),
        ("when", keyed(vec![("layers", text("mentioned"))])),
        (
            "fix",
            keyed(vec![
                ("layers", text("Move it.")),
                ("exhaustive", text("Name it.")),
            ]),
        ),
    ]);
    let aside = |owner: Option<&str>| {
        let mut entries = vec![
            ("rule", text("orders-reach-no-sdk")),
            ("from", text("//contexts/orders/checkout.py")),
            ("to", text("//sdk/pay/client.py")),
            ("why", text("The gateway is the one.")),
        ];
        entries.extend(owner.map(|owner| ("owner", text(owner))));
        keyed(entries)
    };
    let document = Table {
        line: 0,
        entries: [
            ("forbid", list(vec![forbid])),
            ("acyclic", list(vec![acyclic])),
            ("units", list(vec![units])),
            ("exceptions", list(vec![aside(None)])),
            ("accept", list(vec![aside(Some("billing"))])),
        ]
        .into_iter()
        .map(|(key, value)| Entry {
            key: key.to_owned(),
            line: 0,
            value,
        })
        .collect(),
    };

    let read = again(&document);

    assert_eq!(plain(&read), plain(&document));
}

/// Each configuration that the reference model draws reads back as written.
///
/// Scenario: over the seeds 0 to 499, a document of `strategy::document`, of rules of both forms and of every key, drawn on a graph of `strategy::graph`, written and read back.
///
/// Expected behavior:
/// - each reads back as the same tables, each key with the same value.
#[test]
fn each_drawn_configuration_reads_back_as_written() {
    for seed in 0..500 {
        let mut random = Random::new(seed);
        let graph = graph(&mut random, Mix::Mixed);
        let drawn = of_model(&document(&mut random, &Model, &graph));

        let read = again(&drawn);

        assert_eq!(plain(&read), plain(&drawn), "seed {seed}");
    }
}

/// A value of a shape that no key of a configuration holds is not written.
///
/// Scenario: a document whose one key holds a date.
///
/// Expected behavior:
/// - the writer says why, and writes nothing.
#[test]
fn a_value_that_no_key_holds_is_not_written() {
    let document = Table {
        line: 0,
        entries: vec![Entry {
            key: "when".to_owned(),
            line: 0,
            value: Value::Other("a date or a time"),
        }],
    };

    assert_eq!(
        written(&document),
        Err("a date or a time is no value that a configuration holds".to_owned())
    );
}

/// A document written under the keys of a table reads back at those keys, as a project's file holds the configuration under `[tool.ordy]`.
///
/// Scenario: a document of one `[[forbid]]` and one `[[units]]`, written by `Projects::written` under `tool` and `ordy`, and the same written at the top.
///
/// Expected behavior:
/// - read back at `tool.ordy`, it is the same tables, and nothing stands at the top of the file but `tool`;
/// - written at the top, it is the text that `written` gives.
#[test]
fn a_document_written_under_keys_reads_back_at_them() {
    let forbid = keyed(vec![("from", text("//app")), ("to", text("//lib"))]);
    let units = keyed(vec![("match", text("//app"))]);
    let document = Table {
        line: 0,
        entries: vec![
            Entry {
                key: "forbid".to_owned(),
                line: 0,
                value: list(vec![forbid]),
            },
            Entry {
                key: "units".to_owned(),
                line: 0,
                value: list(vec![units]),
            },
        ],
    };
    let projects = ProjectFiles;

    let nested = projects.written(&document, &["tool", "ordy"]);
    let top = projects.written(&document, &[]);

    let nested = nested.ok().flatten().unwrap_or_default();
    let read = projects.document(nested.as_bytes(), &["tool", "ordy"]);
    let keys = projects.document(nested.as_bytes(), &[]).ok().flatten();
    assert_eq!(
        read.ok().flatten().map(|read| plain(&read)),
        Some(plain(&document))
    );
    let keys: Vec<String> =
        keys.map_or_default(|keys| keys.entries.into_iter().map(|entry| entry.key).collect());
    assert_eq!(keys, ["tool"]);
    assert_eq!(top, Ok(written(&document).ok()));
}

/// A document of arrays of tables written under `tool.ordy` follows a `[tool.ordy]` that the file already holds, and reads back with its keys beside the ones that stood there.
///
/// Scenario: a document of one `[[forbid]]` and one `[[units]]`, written by `Projects::written` under `tool` and `ordy`, after a file that holds `[tool.ordy]` with `format_version` and `[tool.ordy.impact]`.
///
/// Expected behavior:
/// - the whole reads back at `tool.ordy` as `format_version`, `impact`, `forbid` and `units`.
#[test]
fn a_document_under_keys_follows_the_table_that_stands_there() {
    let held = "[tool.ordy]\nformat_version = 0\n\n[tool.ordy.impact]\n\n";
    let document = Table {
        line: 0,
        entries: vec![
            Entry {
                key: "forbid".to_owned(),
                line: 0,
                value: list(vec![keyed(vec![("from", text("//app"))])]),
            },
            Entry {
                key: "units".to_owned(),
                line: 0,
                value: list(vec![keyed(vec![("match", text("//app"))])]),
            },
        ],
    };

    let written = ProjectFiles.written(&document, &["tool", "ordy"]);

    let whole = format!("{held}{}", written.ok().flatten().unwrap_or_default());
    let read = ProjectFiles.document(whole.as_bytes(), &["tool", "ordy"]);
    let keys: Vec<String> = read
        .ok()
        .flatten()
        .map_or_default(|read| read.entries.into_iter().map(|entry| entry.key).collect());
    assert_eq!(keys, ["format_version", "impact", "forbid", "units"]);
}
