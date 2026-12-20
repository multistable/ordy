// SPDX-License-Identifier: MIT OR Apache-2.0
//! The schema of a file that a person writes: what a change to it refuses that the committed one admitted.

use jsonschema::validator_for;
use serde_json::{Value, json};

use crate::{RuleFile, RuleKey, RuleValue, breaks, published};

/// Returns the key `name`, which its table must hold where `required`, and which holds `holds`.
fn key(name: &'static str, required: &str, holds: RuleValue) -> RuleKey {
    RuleKey {
        name,
        required: required == "required",
        says: "What it is.",
        holds,
    }
}

/// Returns the schema of the file `rules.v1`, whose top holds `keys`.
fn rules(keys: Vec<RuleKey>) -> Value {
    let file = RuleFile {
        name: "rules",
        version: 1,
        title: "Rules",
        says: "The rules.".to_owned(),
        keys,
    };
    file.schema()
}

/// Returns a list of texts, or one text.
fn texts() -> RuleValue {
    RuleValue::AnyOf(vec![
        RuleValue::Text,
        RuleValue::SomeOf(Box::new(RuleValue::Text)),
    ])
}

/// Returns the keys of the committed file: a text, a word of two, a limit, a list of texts or one, a share, and tables under names.
fn committed() -> Vec<RuleKey> {
    let named = vec![key("open", "optional", RuleValue::Flag)];
    vec![
        key("mode", "optional", RuleValue::OneOf(vec!["hold", "report"])),
        key("name", "optional", RuleValue::Text),
        key("most", "optional", RuleValue::From(1)),
        key("from", "optional", texts()),
        key("share", "optional", RuleValue::Share(0.5)),
        key(
            "templates",
            "optional",
            RuleValue::Named("^[a-z]+$".to_owned(), named),
        ),
    ]
}

/// Returns the schema of the committed file with its key `name` holding `holds`.
fn with(name: &'static str, holds: RuleValue) -> Value {
    let mut keys = committed();
    if let Some(key) = keys.iter_mut().find(|key| key.name == name) {
        key.holds = holds;
    }
    rules(keys)
}

/// Returns the schema of the committed file with the key `owner`, a text, which the top must hold where `required`.
fn owned(required: &str) -> Value {
    let mut keys = committed();
    keys.push(key("owner", required, RuleValue::Text));
    rules(keys)
}

/// Returns the tables of `templates` that hold `keys`, under names of the form `form`.
fn under(form: &str, keys: Vec<RuleKey>) -> RuleValue {
    RuleValue::Named(form.to_owned(), keys)
}

/// Returns what [`published`] tells of `now`, the schema of `rules.v1`, against the committed one.
fn told(now: &Value) -> Vec<String> {
    let folder = |schema: Value| [("rules.v1.json".to_owned(), schema)];
    published(&folder(rules(committed())), &folder(now.clone()), &[])
        .into_iter()
        .map(|(_, how)| how)
        .collect()
}

/// Returns whether `file` meets `schema`.
fn meets(schema: &Value, file: &Value) -> bool {
    validator_for(schema).unwrap().is_valid(file)
}

/// A change to the schema of a file that a person writes is no break where it takes all that it took.
///
/// Scenario: the committed schema `rules.v1` closes its top, as its `additionalProperties` says, and holds `mode`, one of two words; `name`, a text; `most`, a whole number from 1; `from`, a text or a list of one at least; `share`, a number up to 0.5; and `templates`, tables under names of small letters, each with the flag `open`. Judged against it in turn are the same schema; one whose words differ; one with a key more; one with a word more; one whose limit is 0, and one whose limit is any number; one whose `from` takes a table too, and one whose `mode` takes a word or a list of them; one whose share goes to 1; and one whose templates hold a key more.
///
/// Expected behavior:
/// - none is a break, where [`crate::breaks`], for what ordy prints, finds one in six of them.
#[test]
fn a_rule_file_s_schema_that_takes_more_is_no_break() {
    let mut reworded = rules(committed());
    reworded["title"] = json!("Other words");
    let mut fractional = rules(committed());
    fractional["properties"]["most"]["type"] = json!("number");
    let open = || key("open", "optional", RuleValue::Flag);
    let shut = key("shut", "optional", RuleValue::Flag);
    let table = RuleValue::Table(vec![open()]);
    let modes = || RuleValue::OneOf(vec!["hold", "report"]);
    let wider = [
        rules(committed()),
        reworded,
        owned("optional"),
        with("mode", RuleValue::OneOf(vec!["hold", "report", "warn"])),
        with("most", RuleValue::From(0)),
        fractional,
        with(
            "from",
            RuleValue::AnyOf(vec![RuleValue::Text, table, texts()]),
        ),
        with(
            "mode",
            RuleValue::AnyOf(vec![modes(), RuleValue::List(Box::new(modes()))]),
        ),
        with("share", RuleValue::Share(1.0)),
        with("templates", under("^[a-z]+$", vec![open(), shut])),
    ];

    let found: Vec<Vec<String>> = wider.iter().map(told).collect();

    assert_eq!(found, vec![Vec::<String>::new(); 10]);
    let was = rules(committed());
    let printed = wider.iter().filter(|now| !breaks(&was, now).is_empty());
    assert_eq!(printed.count(), 6);
}

/// A change to the schema of a file that a person writes is a break where a file that met the committed one no longer meets it, told at its place.
///
/// Scenario: against the schema of the test above stand, in turn, each with a file that met the committed one: one without the key `mode`; one that requires a key `owner`; one whose `mode` takes `hold` alone; one whose `most` is from 2; one whose `name` is of small letters alone; one whose `from` is a text alone, and one whose `from` is a text or a list of flags; one whose share goes to 0.25; one whose templates hold no key; and one whose templates' names open with a letter from `c`.
///
/// Expected behavior:
/// - each is the one break that its line tells;
/// - the file beside each met the committed schema, and does not meet the new one.
#[test]
fn a_rule_file_s_schema_that_refuses_a_file_that_met_it_breaks_at_the_place() {
    let modeless = committed().into_iter().skip(1).collect();
    let open = || vec![key("open", "optional", RuleValue::Flag)];
    let template = json!({ "templates": { "base": { "open": true } } });
    let report = json!({ "mode": "report" });
    let flags = RuleValue::SomeOf(Box::new(RuleValue::Flag));
    let cases = [
        (
            rules(modeless),
            report.clone(),
            "`#` no longer takes the key `mode`",
        ),
        (owned("required"), json!({}), "`#` requires `owner`"),
        (
            with("mode", RuleValue::OneOf(vec!["hold"])),
            report,
            "`#/properties/mode` no longer takes `report`",
        ),
        (
            with("most", RuleValue::From(2)),
            json!({ "most": 1 }),
            "the `minimum` of `#/properties/most` is changed",
        ),
        (
            with("name", RuleValue::Formed("^[a-z]+$".to_owned(), Vec::new())),
            json!({ "name": "A" }),
            "the `pattern` of `#/properties/name` is added",
        ),
        (
            with("from", RuleValue::AnyOf(vec![RuleValue::Text, flags])),
            json!({ "from": ["a"] }),
            "`#/properties/from/items` no longer takes `string`",
        ),
        (
            with("from", RuleValue::Text),
            json!({ "from": ["a"] }),
            "`#/properties/from` no longer takes `array`",
        ),
        (
            with("share", RuleValue::Share(0.25)),
            json!({ "share": 0.5 }),
            "the `maximum` of `#/properties/share` is changed",
        ),
        (
            with("templates", under("^[a-z]+$", Vec::new())),
            template.clone(),
            "`#/properties/templates/additionalProperties` no longer takes the key `open`",
        ),
        (
            with("templates", under("^[c-z]+$", open())),
            template,
            "the `propertyNames` of `#/properties/templates` is changed",
        ),
    ];

    for (now, file, how) in cases {
        assert_eq!(told(&now).first().map(String::as_str), Some(how), "{now}");
        let met = (meets(&rules(committed()), &file), meets(&now, &file));
        assert_eq!(met, (true, false), "{how}");
    }
}
