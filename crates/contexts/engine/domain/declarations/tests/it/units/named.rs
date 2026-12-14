// SPDX-License-Identifier: MIT OR Apache-2.0
//! A text of a `[[units]]` names what its selector names: a module by its file or as a unit, a unit that is made, and a child of an exhaustive unit as `layers` spell it; one that names nothing is a finding, and grants nothing (13.9 of `docs/spec/rules.md`, 1.2 of `docs/spec/selector.md`).

use ordy_declarations::{Grants, Says, Value, read, resolve};

use super::{PATHS, table, text, texts, top};

/// A text of `reads`, of `publishes`, of a `to` or of `exhaustive.except` that its selector names no file of matches nothing, and grants nothing; a module is named by its `.py`.
///
/// Scenario: on the head of `PATHS`, whose `shop/util.py` is a module, `shop/*`, exhaustive but for `api.py`, reads `../util`, `../util.py` and `unit:ghost`, and publishes its folder to `unit:nobody`; a second `[[units]]` matches the module `shop/util`, named `tool`, open, and publishes `.`.
///
/// Expected behavior:
/// - `shop/*` matches nothing at `//shop/*/api.py`, since a child is spelled as a layer is, with no `.py`; at `//shop/util`, the module's path with no `.py`; at `unit:ghost` and `unit:nobody`, which no unit is; and `shop/util` at `//shop/util`, the module's `.`;
/// - `../util.py` grants, and `../util` and `unit:ghost` grant nothing.
#[test]
fn a_text_matches_nothing_where_its_selector_names_no_file() {
    let to = Value::Table(table(
        5,
        &[("path", text(".")), ("to", texts(7, &["unit:nobody"]))],
    ));
    let shop = table(
        2,
        &[
            ("match", text("shop/*")),
            ("reads", texts(3, &["../util", "../util.py", "unit:ghost"])),
            ("publishes", Value::List(vec![(4, to)])),
            (
                "exhaustive",
                Value::Table(table(5, &[("except", texts(6, &["api.py"]))])),
            ),
        ],
    );
    let tool = table(
        9,
        &[
            ("match", text("shop/util")),
            ("name", text("tool")),
            ("publishes", texts(12, &["."])),
            ("open", Value::Boolean(true)),
        ],
    );
    let declarations = read(&top(vec![shop, tool]), "ordy.toml").unwrap();

    let made = resolve(&declarations, &PATHS);

    let nothing: Vec<(u32, &str)> = made
        .found
        .iter()
        .filter_map(|found| match &found.says {
            Says::MatchesNothing(pattern) => Some((found.place.line, pattern.as_str())),
            Says::NotExhaustive(_)
            | Says::SameName(_)
            | Says::Unused(_)
            | Says::Overridden { .. } => None,
        })
        .collect();
    assert_eq!(
        nothing,
        [
            (2, "//shop/*/api.py"),
            (2, "//shop/util"),
            (2, "unit:ghost"),
            (2, "unit:nobody"),
            (9, "//shop/util"),
        ]
    );
    let read: Vec<&str> = made
        .grants
        .iter()
        .filter_map(|grant| match &grant.entry {
            Grants::Reads(text) => Some(text.as_str()),
            Grants::Publishes(_) | Grants::PublishesTo(_) => None,
        })
        .collect();
    assert!(read.iter().all(|text| *text == "../util.py"), "{read:?}");
    assert_eq!(read.len(), 3);
}

/// A unit whose name needs quotes in a selector keeps every rule: its sets are made with the name as it is, never read back from a text.
///
/// Scenario: on the head of `PATHS`, `shop/*` is named `team *`, so its units are `team billing`, `team sales` and `team util`.
///
/// Expected behavior:
/// - each unit makes its `reads` and `publishes`, six rules, and `team sales/reads`'s subject is written `files(unit:"team sales")`.
#[test]
fn a_unit_whose_name_needs_quotes_keeps_its_rules() {
    let shop = table(2, &[("match", text("shop/*")), ("name", text("team *"))]);
    let declarations = read(&top(vec![shop]), "ordy.toml").unwrap();

    let made = resolve(&declarations, &PATHS);

    let ids: Vec<&str> = made
        .rules
        .iter()
        .map(|rule| rule.rule.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "team billing/publishes",
            "team billing/reads",
            "team sales/publishes",
            "team sales/reads",
            "team util/publishes",
            "team util/reads",
        ]
    );
    let subject = made
        .rules
        .iter()
        .find(|rule| rule.rule.id == "team sales/reads")
        .map(|rule| rule.rule.form.subject().set.to_string());
    assert_eq!(subject.as_deref(), Some("files(unit:\"team sales\")"));
}
