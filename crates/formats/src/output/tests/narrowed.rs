// SPDX-License-Identifier: MIT OR Apache-2.0
//! The schema of a file that a person writes: what a change to it refuses that the committed one admitted.

use jsonschema::validator_for;
use serde_json::{Value, json};

use crate::{
    CONFIGURATION_SCHEMA, LOCAL_FILE_SCHEMA, OUTPUT_SCHEMA, RuleFile, RuleKey, RuleValue, breaks,
    narrowings, published,
};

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

/// Returns a table whose keys, each a text that it may leave out, are `names`.
fn points(names: &[&'static str]) -> RuleValue {
    let keys = names
        .iter()
        .map(|name| key(name, "optional", RuleValue::Text));
    RuleValue::Table(keys.collect())
}

/// Returns the keys of the committed file: a text, a word of two, a limit, a list of texts or one, a share, a table of two points, and tables under names.
fn committed() -> Vec<RuleKey> {
    let named = vec![key("open", "optional", RuleValue::Flag)];
    vec![
        key("mode", "optional", RuleValue::OneOf(vec!["hold", "report"])),
        key("name", "optional", RuleValue::Text),
        key("most", "optional", RuleValue::From(1)),
        key("from", "optional", texts()),
        key("share", "optional", RuleValue::Share(0.5)),
        key("when", "optional", points(&["layers", "levels"])),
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

/// Returns what [`narrowings`] tells of `now`, the schema of `rules.v1`, against the committed one.
fn told(now: &Value) -> Vec<String> {
    let folder = |schema: Value| [("rules.v1.json".to_owned(), schema)];
    narrowings(&folder(rules(committed())), &folder(now.clone()), &[])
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
        assert_eq!(told(&now), [how], "{now}");
        let met = (meets(&rules(committed()), &file), meets(&now, &file));
        assert_eq!(met, (true, false), "{how}");
    }
}

/// A table that comes to take another shape beside it is no break, and what no longer takes it is told of the table alone.
///
/// Scenario: against the committed schema, whose `when` is a table of `layers` and `levels`, stand in turn a `when` of a flag or that table, of that table or a list of such tables, and of a text or that table with a key more; then a `when` of a flag or a table of `layers` alone, one of a flag or a table of neither key that must hold two others, and one of a flag or a text.
///
/// Expected behavior:
/// - the first three are no break;
/// - the fourth is the one break that the table no longer takes `levels`;
/// - of the fifth, what is told is what its table no longer takes and now requires, and nothing of the flag;
/// - the last is the one break that `when` no longer takes a table, and names no key of it.
#[test]
fn a_table_that_takes_another_shape_beside_it_is_held_by_the_alternative_that_is_a_table() {
    let both = || points(&["layers", "levels"]);
    let or = |one, other| with("when", RuleValue::AnyOf(vec![one, other]));
    let others = vec![
        key("from", "required", RuleValue::Text),
        key("to", "required", RuleValue::Text),
    ];

    let wider = [
        or(RuleValue::Flag, both()),
        or(both(), RuleValue::List(Box::new(both()))),
        or(RuleValue::Text, points(&["layers", "levels", "units"])),
    ];
    let one = told(&or(RuleValue::Flag, points(&["layers"])));
    let two = told(&or(RuleValue::Flag, RuleValue::Table(others)));
    let none = told(&or(RuleValue::Flag, RuleValue::Text));

    let at = "`#/properties/when`";
    assert_eq!(
        wider.each_ref().map(told),
        [const { Vec::<String>::new() }; 3]
    );
    assert_eq!(one, [format!("{at} no longer takes the key `levels`")]);
    assert_eq!(
        two,
        [
            format!("{at} no longer takes the key `layers`"),
            format!("{at} no longer takes the key `levels`"),
            format!("{at} requires `from`"),
            format!("{at} requires `to`"),
        ]
    );
    assert_eq!(none, [format!("{at} no longer takes `object`")]);
}

/// Puts in `found` the place of each table and each list of `schema`, as a JSON Pointer, and of those within it, under `at`.
fn places(schema: &Value, at: &str, found: &mut Vec<String>) {
    if schema["type"] == "object" || schema["type"] == "array" {
        found.push(at.to_owned());
    }
    match schema {
        Value::Object(keywords) => {
            for (keyword, stated) in keywords {
                places(stated, &format!("{at}/{keyword}"), found);
            }
        }
        Value::Array(items) => {
            for (place, item) in items.iter().enumerate() {
                places(item, &format!("{at}/{place}"), found);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Every table and every list of `ordy.toml` may come to take a flag or a text beside it, and is held to what it took then too.
///
/// Scenario: at each place of the two committed schemas of a rule file that is a table or a list, the top apart, stands in turn a flag, a text or what stood there; and, where it is a table of keys, a flag or the table without its first key.
///
/// Expected behavior:
/// - the first is no break at any of the places, more than fifty;
/// - the second is one break at each, which names the key.
#[test]
fn every_table_and_list_of_a_rule_file_may_take_another_shape_beside_it() {
    let judged = |was: &Value, now: Value| {
        let folder = |schema: Value| [("rules.v1.json".to_owned(), schema)];
        narrowings(&folder(was.clone()), &folder(now), &[])
    };
    let mut judged_places = 0;
    for text in [CONFIGURATION_SCHEMA, LOCAL_FILE_SCHEMA] {
        let was: Value = serde_json::from_str(text).unwrap();
        let mut found = Vec::new();
        places(&was, "", &mut found);
        for at in found.iter().filter(|at| !at.is_empty()) {
            let beside = |stood: Value| {
                let mut now = was.clone();
                let others = json!([{ "type": "boolean" }, { "type": "string" }, stood]);
                *now.pointer_mut(at).unwrap() = json!({ "anyOf": others });
                now
            };
            let mut stood = was.pointer(at).unwrap().clone();

            assert_eq!(judged(&was, beside(stood.clone())), [], "{at}");
            judged_places += 1;

            let Some(keys) = stood["properties"].as_object_mut() else {
                continue;
            };
            let first = keys.keys().next().unwrap().clone();
            keys.remove(&first);
            let told = judged(&was, beside(stood));
            let [(_, how)] = told.as_slice() else {
                panic!("{at}: {told:?}");
            };
            let lost = format!(" no longer takes the key `{first}`");
            assert!(how.ends_with(&lost), "{at}: {how}");
        }
    }
    assert!(judged_places > 50, "{judged_places}");
}

/// A break of a reader of what ordy prints and one of a file that a person wrote are told apart, each format by the one that judges it.
///
/// Scenario: a folder holds the committed schema of `rules.v1`, a file that a person writes, and that of an output. Judged against it, with nothing retired, are a folder whose `rules.v1` no longer takes the key `mode` and whose output drops the result's `args`, and one that holds neither format; then the second with `rules.v1` retired.
///
/// Expected behavior:
/// - of the first folder, [`published`] tells the output's break alone, and [`narrowings`] the key `mode` alone;
/// - of the second, each tells the format that it judges as published no more, the rule file's as one that no file meets;
/// - with `rules.v1` retired, [`narrowings`] tells nothing.
#[test]
fn a_break_of_a_reader_and_one_of_a_file_that_a_person_wrote_are_told_apart() {
    let file = |name: &str, schema: Value| (format!("{name}.v1.json"), schema);
    let output: Value = serde_json::from_str(OUTPUT_SCHEMA).unwrap();
    let mut silent = output.clone();
    let result = silent.pointer_mut("/$defs/Result/properties").unwrap();
    result.as_object_mut().unwrap().remove("args").unwrap();
    let modeless = rules(committed().into_iter().skip(1).collect());
    let was = [file("output", output), file("rules", rules(committed()))];
    let changed = [file("output", silent), file("rules", modeless)];

    let broken = published(&was, &changed, &[]);
    let refused = narrowings(&was, &changed, &[]);
    let gone = (published(&was, &[], &[]), narrowings(&was, &[], &[]));
    let retired = narrowings(&was, &[], &["rules.v1".to_owned()]);

    let told = |name: &str, how: &str| vec![(format!("{name}.v1.json"), how.to_owned())];
    let lost = |name: &str, words: &str| {
        let how = format!(
            "the format `{name}.v1`, which the committed schemas publish, is no longer published, {words}"
        );
        told(name, &how)
    };
    let args = "the property `args` of `#/$defs/Result` is removed";
    assert_eq!(broken, told("output", args));
    assert_eq!(refused, told("rules", "`#` no longer takes the key `mode`"));
    let (read, met) = ("and a reader of it loses it", "and no file meets it");
    assert_eq!(gone, (lost("output", read), lost("rules", met)));
    assert_eq!(retired, []);
}
