// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change did to what the base's rule files declare, place by place: a rule removed or changed, a default declined, a grant, `open`, an exception and an accept added, each where it stands, a rule that the head adds none, and a place compared once however many rules a template gives of it (3.12 of `docs/spec/check.md`).

use ordy_declarations::{
    Added, Altered, Entry, Fault, Part, RuleChange, RuleFiles, Table, Value, read, read_local,
    rule_changes,
};

/// Returns the text `text` as a value.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the texts `texts` as an array, each on line `line`.
fn texts(line: u32, texts: &[&str]) -> Value {
    Value::List(texts.iter().map(|each| (line, text(each))).collect())
}

/// Returns the table at `line` that holds `keys`, each on the line after the last.
fn table(line: u32, keys: &[(&str, Value)]) -> Table {
    let entries = keys
        .iter()
        .zip(line + 1..)
        .map(|((key, value), line)| Entry {
            key: (*key).to_owned(),
            line,
            value: value.clone(),
        })
        .collect();
    Table { line, entries }
}

/// Returns the entry of `key`, at the first table's line, that holds `tables`.
fn tables(key: &str, tables: Vec<Table>) -> Entry {
    let line = tables.first().map_or(1, |table| table.line);
    let items = tables
        .into_iter()
        .map(|table| (table.line, Value::Table(table)));
    Entry {
        key: key.to_owned(),
        line,
        value: Value::List(items.collect()),
    }
}

/// Returns the entry of `key` at `line` that holds `value`.
fn entry(key: &str, line: u32, value: Value) -> Entry {
    Entry {
        key: key.to_owned(),
        line,
        value,
    }
}

/// Returns the forbid `id` at `line`, from `from` to `to`, with `more` after them.
fn forbid(line: u32, id: &str, (from, to): (Value, Value), more: &[(&str, Value)]) -> Table {
    let mut keys = vec![("id", text(id)), ("from", from), ("to", to)];
    keys.extend(more.iter().cloned());
    table(line, &keys)
}

/// Returns the rule files of a tree whose configuration is `file`, holding `entries`, beside `locals`, each read.
fn files(file: &str, entries: Vec<Entry>, locals: Vec<(&str, Table)>) -> Result<RuleFiles, Fault> {
    let root = Table { line: 1, entries };
    let mut declarations = read(&root, file)?;
    declarations.locals = locals
        .iter()
        .map(|(path, document)| read_local(document, path))
        .collect::<Result<_, _>>()?;
    Ok(RuleFiles {
        root: Some((file.to_owned(), root)),
        locals: locals
            .into_iter()
            .map(|(path, document)| (path.to_owned(), document))
            .collect(),
        declarations,
    })
}

/// Returns each of `changes` as what it says, its code, its key, its file and its line.
fn said(changes: &[RuleChange]) -> Vec<(&'static str, String, Option<String>, String, u32)> {
    changes
        .iter()
        .map(|change| {
            let says = match change.altered {
                Altered::Removed => "removed",
                Altered::Changed(_) => "changed",
                Altered::Declined => "declined",
                Altered::Added(_) => "added",
            };
            (
                says,
                change.code.clone(),
                change.key().map(str::to_owned),
                change.place.file.clone(),
                change.place.line,
            )
        })
        .collect()
}

/// Returns the change of `says`, `code`, `key`, at `line` of `file`, as [`said`] gives it.
fn one(
    says: &'static str,
    code: &str,
    key: Option<&str>,
    (file, line): (&str, u32),
) -> (&'static str, String, Option<String>, String, u32) {
    (
        says,
        code.to_owned(),
        key.map(str::to_owned),
        file.to_owned(),
        line,
    )
}

/// The `[[units]]` of `shop/*` at `line`, that read `reads`, with `more` after them.
fn units(line: u32, reads: &[&str], more: &[(&str, Value)]) -> Table {
    let mut keys = vec![("match", text("shop/*")), ("reads", texts(line + 2, reads))];
    keys.extend(more.iter().cloned());
    table(line, &keys)
}

/// Returns the exception at `line` of the rule `rule`, from `shop/domain/a.py` to `shop/infra`.
fn exception(line: u32, rule: &str) -> Table {
    let keys = [
        ("rule", text(rule)),
        ("from", text("shop/domain/a.py")),
        ("to", text("shop/infra")),
        ("why", text("It moves.")),
    ];
    table(line, &keys)
}

/// Each kind of rule change is listed at its place: a rule removed at the base's, a key changed, a default declined, a grant and `open` added, and an exception added, at the head's; a rule that the head adds and a key's `why` give none.
///
/// Scenario: the base declares the forbids `keep-a`, held, and `keep-b`, and a `[[units]]` of `shop/*` that reads `../kernel`. The head lowers `keep-a` to `report` and rewrites its `why`, drops `keep-b`, adds the forbid `keep-c`, lets the units read `../billing` too and opens them, declines `ordy/no-cycle-at-import`, and adds an exception of `keep-a`.
///
/// Expected behavior:
/// - `removed` of `keep-b` at the base's line 6, with no key;
/// - `changed` of `keep-a`'s `mode` at the head's line 5;
/// - `declined` of `ordy/no-cycle-at-import` at the head's line 1;
/// - `added` of the units' `reads` at the head's line 12, and of their `open` at line 13, coded `//shop/*`;
/// - `added` of the exception, its key `exceptions`, coded `keep-a`, at line 20;
/// - nothing of `keep-c`, nor of `keep-a`'s `why`; and the changes in the order of their words, `removed`, `declined`, `changed`, then `added`, and within each of their places.
#[test]
fn each_kind_of_rule_change_is_listed_at_its_place() -> Result<(), Fault> {
    let sets = || (text("shop/domain"), text("shop/infra"));
    let base = files(
        "ordy.toml",
        vec![
            tables(
                "forbid",
                vec![
                    forbid(
                        1,
                        "keep-a",
                        sets(),
                        &[("mode", text("hold")), ("why", text("One."))],
                    ),
                    forbid(6, "keep-b", sets(), &[]),
                ],
            ),
            tables("units", vec![units(10, &["../kernel"], &[])]),
        ],
        Vec::new(),
    )?;
    let head = files(
        "ordy.toml",
        vec![
            entry("decline", 1, texts(1, &["ordy/no-cycle-at-import"])),
            tables(
                "forbid",
                vec![
                    forbid(
                        1,
                        "keep-a",
                        sets(),
                        &[("mode", text("report")), ("why", text("Two."))],
                    ),
                    forbid(15, "keep-c", sets(), &[]),
                ],
            ),
            tables(
                "units",
                vec![units(
                    10,
                    &["../kernel", "../billing"],
                    &[("open", Value::Boolean(true))],
                )],
            ),
            tables("exceptions", vec![exception(20, "keep-a")]),
        ],
        Vec::new(),
    )?;

    let changes = rule_changes(&[&base], &head);

    assert_eq!(
        said(&changes),
        [
            one("removed", "keep-b", None, ("ordy.toml", 6)),
            one(
                "declined",
                "ordy/no-cycle-at-import",
                None,
                ("ordy.toml", 1)
            ),
            one("changed", "keep-a", Some("mode"), ("ordy.toml", 5)),
            one("added", "//shop/*", Some("reads"), ("ordy.toml", 12)),
            one("added", "//shop/*", Some("open"), ("ordy.toml", 13)),
            one("added", "keep-a", Some("exceptions"), ("ordy.toml", 20)),
        ]
    );
    let granted = changes.iter().find_map(|change| match &change.altered {
        Altered::Added(Added::Grant { text, .. }) => Some(text.as_str()),
        Altered::Removed | Altered::Changed(_) | Altered::Declined | Altered::Added(_) => None,
    });
    assert_eq!(granted, Some("../billing"));
    Ok(())
}

/// A rule that moves to another file, and texts rewritten to the same meaning, change nothing.
///
/// Scenario: the base's `pyproject.toml` declares the forbid `keep-a` at line 3, from `shop/domain` to `["shop/infra/x.py", "shop/infra/y.py"]`, and the units of `shop/*` that read `api`; the head's `ordy.toml` declares it at line 9, from `["//shop/domain"]` to the two texts in the other order, and the units read `["api"]`.
///
/// Expected behavior:
/// - no rule change.
#[test]
fn a_rule_that_moves_and_texts_of_one_meaning_change_nothing() -> Result<(), Fault> {
    let base = files(
        "pyproject.toml",
        vec![
            tables(
                "forbid",
                vec![forbid(
                    3,
                    "keep-a",
                    (
                        text("shop/domain"),
                        texts(5, &["shop/infra/x.py", "shop/infra/y.py"]),
                    ),
                    &[],
                )],
            ),
            tables(
                "units",
                vec![table(
                    8,
                    &[("match", text("shop/*")), ("reads", text("api"))],
                )],
            ),
        ],
        Vec::new(),
    )?;
    let head = files(
        "ordy.toml",
        vec![
            tables("units", vec![units(1, &["api"], &[])]),
            tables(
                "forbid",
                vec![forbid(
                    9,
                    "keep-a",
                    (
                        texts(10, &["//shop/domain"]),
                        texts(11, &["shop/infra/y.py", "shop/infra/x.py"]),
                    ),
                    &[],
                )],
            ),
        ],
        Vec::new(),
    )?;

    assert_eq!(said(&rule_changes(&[&base], &head)), []);
    Ok(())
}

/// Returns the configuration whose template `service`, at line 1, states `keys` and gives the forbid `no-client` whose `to` is `to`, applied by the units of `shop/*` and of `lib/*`.
fn templated(keys: &[(&str, Value)], to: &str) -> Vec<Entry> {
    let service = Table {
        line: 1,
        entries: [
            table(1, keys).entries,
            vec![tables(
                "forbid",
                vec![forbid(6, "no-client", (text("domain"), text(to)), &[])],
            )],
        ]
        .concat(),
    };
    let applying = |line, matched| {
        table(
            line,
            &[("match", text(matched)), ("template", text("service"))],
        )
    };
    vec![
        entry(
            "templates",
            1,
            Value::Table(Table {
                line: 1,
                entries: vec![entry("service", 1, Value::Table(service))],
            }),
        ),
        tables("units", vec![applying(12, "shop/*"), applying(15, "lib/*")]),
    ]
}

/// A place of a template is one rule change, however many rules it gives: coded by the match of each `[[units]]` that applies it.
///
/// Scenario: the template `service`, applied by the units of `shop/*` and of `lib/*`, gives a forbid `no-client` to `client`; the head's makes its `to` `client/http`, lowers the template's `mode` to `report`, and lets it read `../kernel`.
///
/// Expected behavior:
/// - `added` of `reads` at line 3, `changed` of `mode` at line 2, and `changed` of the rule's `to` at line 9, each coded `//shop/*, //lib/*`, one each.
#[test]
fn a_place_of_a_template_is_one_rule_change_however_many_rules_it_gives() -> Result<(), Fault> {
    let base = files(
        "ordy.toml",
        templated(&[("mode", text("hold"))], "client"),
        Vec::new(),
    )?;
    let head = files(
        "ordy.toml",
        templated(
            &[("mode", text("report")), ("reads", text("../kernel"))],
            "client/http",
        ),
        Vec::new(),
    )?;

    let code = "//shop/*, //lib/*";
    assert_eq!(
        said(&rule_changes(&[&base], &head)),
        [
            one("changed", code, Some("mode"), ("ordy.toml", 2)),
            one("changed", code, Some("to"), ("ordy.toml", 9)),
            one("added", code, Some("reads"), ("ordy.toml", 3)),
        ]
    );
    Ok(())
}

/// A local file's rules and grants are compared by its path: a rule that it no longer declares is removed at the base's place, coded by its folder, and a grant that its base lacks is added, in a local file that the base lacks too.
///
/// Scenario: the base's `shop/sales/ordy.toml` reads `../kernel` and declares the forbid `no-tax`; the head's reads `../tax` too and declares nothing; and the head adds `shop/tax/ordy.toml`, which reads `../kernel`.
///
/// Expected behavior:
/// - `removed` of the local file's rule `no-tax`, at the base's `shop/sales/ordy.toml` line 3, coded `//shop/sales`;
/// - `added` of `reads` at `shop/sales/ordy.toml`'s line 2, coded `//shop/sales`;
/// - `added` of `reads` at `shop/tax/ordy.toml`'s line 1, coded `//shop/tax`.
#[test]
fn a_local_file_is_compared_by_its_path() -> Result<(), Fault> {
    let local = |reads: Value, rules: Vec<Table>| {
        let mut document = Table {
            line: 1,
            entries: vec![entry("reads", 1, reads)],
        };
        if !rules.is_empty() {
            document.entries.push(tables("forbid", rules));
        }
        document
    };
    let no_tax = forbid(3, "no-tax", (text("."), text("../tax")), &[]);
    let base = files(
        "ordy.toml",
        Vec::new(),
        vec![(
            "shop/sales/ordy.toml",
            local(text("../kernel"), vec![no_tax]),
        )],
    )?;
    let head = files(
        "ordy.toml",
        Vec::new(),
        vec![
            (
                "shop/sales/ordy.toml",
                local(
                    Value::List(vec![(1, text("../kernel")), (2, text("../tax"))]),
                    Vec::new(),
                ),
            ),
            ("shop/tax/ordy.toml", local(text("../kernel"), Vec::new())),
        ],
    )?;

    let changes = rule_changes(&[&base], &head);

    assert_eq!(
        said(&changes),
        [
            one("removed", "//shop/sales", None, ("shop/sales/ordy.toml", 3)),
            one(
                "added",
                "//shop/sales",
                Some("reads"),
                ("shop/sales/ordy.toml", 2)
            ),
            one(
                "added",
                "//shop/tax",
                Some("reads"),
                ("shop/tax/ordy.toml", 1)
            ),
        ]
    );
    let removed = Part::LocalRule("shop/sales/ordy.toml".to_owned(), "no-tax".to_owned());
    assert_eq!(changes.first().map(|change| &change.of), Some(&removed));
    Ok(())
}

/// With two trees of the base, a rule change is listed where both give it, once, at the first's place.
///
/// Scenario: the first base declares `keep-a`, held, at line 1 and `keep-b` at line 6; the second declares `keep-a`, held, at line 1 and `keep-b` at line 11, and the head lowers `keep-a` and drops `keep-b`; then, a third base that lacks `keep-b`.
///
/// Expected behavior:
/// - against the first two: `removed` of `keep-b` at the first's line 6, then `changed` of `keep-a`'s `mode`;
/// - against the first and the third: `changed` alone.
#[test]
fn a_rule_change_is_listed_where_every_tree_of_the_base_gives_it() -> Result<(), Fault> {
    let sets = || (text("shop/domain"), text("shop/infra"));
    let kept = || forbid(1, "keep-a", sets(), &[("mode", text("hold"))]);
    let first = files(
        "ordy.toml",
        vec![tables(
            "forbid",
            vec![kept(), forbid(6, "keep-b", sets(), &[])],
        )],
        Vec::new(),
    )?;
    let second = files(
        "ordy.toml",
        vec![tables(
            "forbid",
            vec![kept(), forbid(11, "keep-b", sets(), &[])],
        )],
        Vec::new(),
    )?;
    let third = files(
        "ordy.toml",
        vec![tables("forbid", vec![kept()])],
        Vec::new(),
    )?;
    let head = files(
        "ordy.toml",
        vec![tables(
            "forbid",
            vec![forbid(1, "keep-a", sets(), &[("mode", text("report"))])],
        )],
        Vec::new(),
    )?;

    assert_eq!(
        said(&rule_changes(&[&first, &second], &head)),
        [
            one("removed", "keep-b", None, ("ordy.toml", 6)),
            one("changed", "keep-a", Some("mode"), ("ordy.toml", 5)),
        ]
    );
    assert_eq!(
        said(&rule_changes(&[&first, &third], &head)),
        [one("changed", "keep-a", Some("mode"), ("ordy.toml", 5))]
    );
    Ok(())
}
