// SPDX-License-Identifier: MIT OR Apache-2.0
//! That a schema and the engine's reading take and refuse the same files: on the configurations and the local files that the reference model draws, and on files drawn from the keys themselves, whole and spoiled at one place.

use std::collections::{BTreeMap, BTreeSet};

use formats::{RuleFile, RuleKey, RuleValue};
use jsonschema::Validator;
use model::declarations as drawn;
use model::laws::{
    Beside, Mix, Model, Random, beside, document, graph, locals, misdeclared, units_document,
};
use serde_json::{Map, Value as Json, json};

use super::reading::{Said, beneath, configuration};
use super::within;
use crate::rule_files;

/// Returns the validator of the schema of `file`.
fn validator(file: &RuleFile) -> Validator {
    jsonschema::validator_for(&file.schema()).unwrap()
}

/// Returns the model's `table` as JSON's values, `null` for what TOML alone writes, as a date.
fn json(table: &drawn::Table) -> Map<String, Json> {
    fn value(given: &drawn::Value) -> Json {
        match given {
            drawn::Value::Text(text) => json!(text),
            drawn::Value::Whole(number) => json!(number),
            drawn::Value::Boolean(flag) => json!(flag),
            drawn::Value::List(items) => items.iter().map(|(_, item)| value(item)).collect(),
            drawn::Value::Table(held) => Json::Object(json(held)),
            drawn::Value::Other => Json::Null,
        }
    }
    let entries = table.entries.iter();
    entries
        .map(|entry| (entry.key.clone(), value(&entry.value)))
        .collect()
}

/// How many files were read, refused for their shape, and refused for what no schema states.
type Counted = [usize; 3];

/// Sets what the engine `said` of the file `json` beside what its schema, `validator`, says, and counts it in `counted`; returns the file where they part: one read that does not meet the schema, or one refused for its shape that meets it.
fn agreed(
    validator: &Validator,
    (json, said): (Map<String, Json>, Said),
    counted: &mut Counted,
) -> Option<(String, Said)> {
    let json = Json::Object(json);
    let (place, parts) = match (&said, validator.is_valid(&json)) {
        (Said::Read, meets) => (0, !meets),
        (Said::Shape(_), meets) => (1, meets),
        (Said::Outside(_), _) => (2, false),
    };
    if let Some(count) = counted.get_mut(place) {
        *count += 1;
    }
    parts.then(|| (json.to_string(), said))
}

/// On files drawn with no thought of a schema, the schema of each rule file takes what the engine reads and refuses what the engine refuses for its shape.
///
/// Scenario: over the seeds 0 to 1499, the reference model's strategies draw a configuration of rules, the same broken at a place or two, a configuration of units and templates, once in three with exceptions and accepts beside it, and up to two local files, each with or without its own; each is read by the engine, as a check reads an `ordy.toml` at the top or beneath it, and judged by its schema.
///
/// Expected behavior:
/// - each file that is read meets its schema;
/// - each file refused for its shape, as [`Said::Shape`] says, does not;
/// - more than a thousand configurations are read, more than five hundred refused for their shape, and some refused for what no schema states; and of the local files some of each.
#[test]
fn a_drawn_rule_file_meets_its_schema_where_the_engine_takes_its_shape() {
    let files = rule_files();
    let [root, local] = files.each_ref().map(validator);
    let (mut roots, mut beneaths) = (Counted::default(), Counted::default());
    let mut parted = Vec::new();

    for seed in 0..1500 {
        let mut random = Random::new(seed);
        let graph = graph(&mut random, Mix::Mixed);
        let rules = document(&mut random, &Model, &graph);
        let broken = misdeclared(&mut random, &rules);
        let units = units_document(&mut random);
        let units = if random.one_in(3) {
            beside(&mut random, &units, Beside::Root)
        } else {
            units
        };
        for drawn in [rules, broken, units] {
            let drawn = json(&drawn);
            let said = configuration(&drawn);
            parted.extend(agreed(&root, (drawn, said), &mut roots));
        }
        for (_, drawn) in locals(&mut random) {
            let drawn = if random.one_in(2) {
                beside(&mut random, &drawn, Beside::Local)
            } else {
                drawn
            };
            let drawn = json(&drawn);
            let said = beneath(&drawn);
            parted.extend(agreed(&local, (drawn, said), &mut beneaths));
        }
    }

    assert_eq!(parted.first(), None, "{} part", parted.len());
    let [read, shape, outside] = roots;
    assert!(read > 1000 && shape > 500 && outside > 20, "{roots:?}");
    assert!(beneaths.iter().all(|count| *count > 20), "{beneaths:?}");
}

/// Returns a text for the key `key`: the name of the one template that is drawn, or one of a few words that write a path and a name alike.
fn word(random: &mut Random, key: &str) -> Json {
    let words: &[&str] = match key {
        "template" => &["b"],
        "fresh_for" => &["24h", "3d", "072h", "0d"],
        _ => &["shop", "web", "store", "legacy"],
    };
    json!(random.pick(words).unwrap())
}

/// Returns a table of `keys`, each key that it must hold and one in four of the others, each with a value that its key holds.
fn table(random: &mut Random, keys: &[RuleKey]) -> Json {
    let mut held = Map::new();
    for key in keys {
        if key.required || random.one_in(4) {
            held.insert(key.name.to_owned(), whole(random, &key.holds, key.name));
        }
    }
    Json::Object(held)
}

/// Returns a value that the key `key` holds, as `holds` says.
fn whole(random: &mut Random, holds: &RuleValue, key: &str) -> Json {
    match holds {
        RuleValue::Flag => json!(random.one_in(2)),
        RuleValue::Whole(numbers) => json!(random.pick(numbers)),
        RuleValue::From(least) => json!(least + i64::from(random.one_in(2))),
        RuleValue::Share(most) => json!(if random.one_in(2) { *most } else { 0.05 }),
        RuleValue::OneOf(texts) => json!(random.pick(texts)),
        RuleValue::Formed(..) if key == "id" && random.one_in(8) => json!("r"),
        RuleValue::Formed(..) if key == "id" => json!(format!("rule-{}", random.below(1000))),
        RuleValue::Text | RuleValue::Formed(..) => word(random, key),
        RuleValue::List(item) | RuleValue::SomeOf(item) => json!([whole(random, item, key)]),
        RuleValue::Table(keys) => table(random, keys),
        RuleValue::Named(_, keys) => json!({ "b": table(random, keys) }),
        RuleValue::AnyOf(values) => {
            let holds = random.pick(values).unwrap();
            whole(random, holds, key)
        }
    }
}

/// Returns `drawn`, the top of a file, with each `[[units]]` and its template as a file that is read has them: `b` applied where it is declared, and no `template` where it is not.
fn settled(drawn: Json) -> Json {
    let Json::Object(mut top) = drawn else {
        return drawn;
    };
    let declared = top.contains_key("templates");
    match top.get_mut("units") {
        Some(Json::Array(units)) if !declared => {
            let units = units.iter_mut().filter_map(Json::as_object_mut);
            units.for_each(|unit| {
                unit.remove("template");
            });
        }
        _ if declared => {
            let unit = json!({ "match": "shop", "template": "b" });
            top.insert("units".to_owned(), json!([unit]));
        }
        _ => {}
    }
    Json::Object(top)
}

/// Returns the path of each key of `keys` and of each table beneath them, under `above`.
fn paths(keys: &[RuleKey], above: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for key in keys {
        let path = format!("{above}{}", key.name);
        for inner in within(&key.holds) {
            found.extend(paths(inner, &format!("{path}.")));
        }
        found.insert(path);
    }
    found
}

/// Returns the path of each key of `json` and of each table beneath it, under `above`, as [`paths`] writes one: neither a list's places nor the name of the template `b` is a step.
fn standing(json: &Json, above: &str) -> BTreeSet<String> {
    match json {
        Json::Array(items) => items
            .iter()
            .flat_map(|item| standing(item, above))
            .collect(),
        Json::Object(held) => {
            let mut found = BTreeSet::new();
            for (key, value) in held {
                if key == "b" {
                    found.extend(standing(value, above));
                } else {
                    let path = format!("{above}{key}");
                    found.extend(standing(value, &format!("{path}.")));
                    found.insert(path);
                }
            }
            found
        }
        Json::Null | Json::Bool(_) | Json::Number(_) | Json::String(_) => BTreeSet::new(),
    }
}

/// Returns `json` with one thing of it changed, at a place drawn among its values and those beneath them: a value made one of another shape or an empty one, a key taken away, or a key that no table holds put in. The table `impact`, whose entries stand deepest, is the place once in two of where it stands, and a text becomes as often an empty one or a blank.
fn spoiled(random: &mut Random, json: &Json) -> Json {
    let deeper = !random.one_in(6);
    if let Some(held) = json.as_object().filter(|held| deeper && !held.is_empty()) {
        let mut held = held.clone();
        let keys: Vec<String> = held.keys().cloned().collect();
        let policy = keys.iter().find(|key| *key == "impact");
        let policy = policy.filter(|_| random.one_in(2));
        let key = policy.or_else(|| random.pick(&keys)).unwrap();
        match random.below(6) {
            0 => {
                held.remove(key);
            }
            1 => {
                held.insert("spelt".to_owned(), json!("shop"));
            }
            _ => {
                let value = spoiled(random, &json[key.as_str()]);
                held.insert(key.clone(), value);
            }
        }
        return Json::Object(held);
    }
    if let Some(items) = json.as_array().filter(|items| deeper && !items.is_empty()) {
        let mut items = items.clone();
        let at = random.below(items.len());
        items[at] = spoiled(random, &json[at]);
        return Json::Array(items);
    }
    if json.is_string() && random.one_in(2) {
        return json!(if random.one_in(2) { " " } else { "" });
    }
    let others = [
        json!(null),
        json!(true),
        json!(-1),
        json!(2),
        json!(0.75),
        json!(""),
        json!(" "),
        json!("Not One"),
        json!("73h"),
        json!("reads"),
        json!([]),
        json!([""]),
        json!([7]),
        json!({}),
        json!({"spelt": 1}),
    ];
    random.pick(&others).unwrap().clone()
}

/// On files drawn from the keys themselves, whole and then changed at one place, the schema of each rule file and the engine agree on the shape of each, and every key of every table stands in a file that the engine reads.
///
/// Scenario: over the seeds 0 to 5999, a configuration and a local file are drawn from the keys that the schemas state, `impact` among them, each key that a table must hold and one in four of the others, with values that their keys hold; each is judged and read, and so is each with one thing changed, a value of another shape, a word or a number that its key does not take, an empty one, a key taken away or one put in that no table holds.
///
/// Expected behavior:
/// - each file drawn whole meets its schema, and is read, or refused for what no schema states;
/// - of the changed files, each that is read meets its schema, and each refused for its shape does not;
/// - the changed files that the engine refuses for its shape are more than a thousand of each file;
/// - every key of every table, by its path, stands in a whole file that is read, so that the schema states no key that the engine refuses.
#[test]
fn a_rule_file_drawn_from_the_keys_is_taken_and_refused_by_both_alike() {
    for (file, read) in rule_files()
        .iter()
        .zip([configuration as fn(&Map<String, Json>) -> Said, beneath])
    {
        let validator = validator(file);
        let (mut changed, mut parted) = (Counted::default(), Vec::new());
        let mut stood = BTreeSet::new();
        let mut outside: BTreeMap<String, usize> = BTreeMap::new();
        for seed in 0..6000 {
            let mut random = Random::new(seed);
            let drawn = table(&mut random, &file.keys);
            let drawn = if random.one_in(2) {
                settled(drawn)
            } else {
                drawn
            };
            let (here, meets) = (drawn.as_object().unwrap(), validator.is_valid(&drawn));
            let said = read(here);
            match &said {
                Said::Read if meets => stood.extend(standing(&drawn, "")),
                Said::Outside(why) if meets => *outside.entry(why.clone()).or_default() += 1,
                Said::Read | Said::Outside(_) | Said::Shape(_) => {
                    parted.push((drawn.to_string(), said));
                }
            }
            let Json::Object(other) = spoiled(&mut random, &drawn) else {
                continue;
            };
            let said = read(&other);
            parted.extend(agreed(&validator, (other, said), &mut changed));
        }

        assert_eq!(parted.first(), None, "{} part", parted.len());
        let all = paths(&file.keys, "");
        let unread: Vec<&String> = all.difference(&stood).collect();
        assert_eq!(unread, Vec::<&String>::new(), "{outside:?}");
        assert!(changed[0] > 100 && changed[1] > 1000, "{changed:?}");
    }
}

/// A `why` of `impact` made of one character is refused by both where Unicode says that the character is white space, and by neither where it does not.
///
/// Scenario: an entry of `inert` gives as its `why` each character that Unicode says is white space, the one before and the one after each, and U+180E, U+200B and U+FEFF, which some readers of a pattern take for white space; each file is judged by the schema of a configuration and read by the engine.
///
/// Expected behavior:
/// - white space is twenty-five characters, and each is refused for its shape and does not meet the schema;
/// - a file of any other is read, and meets it.
#[test]
fn a_why_of_one_character_is_blank_to_both_where_unicode_says_that_it_is_white_space() {
    let [root, _] = rule_files();
    let validator = validator(&root);
    let white: BTreeSet<char> = (char::MIN..=char::MAX)
        .filter(|each| each.is_whitespace())
        .collect();
    let beside = |each: &char| {
        let code = u32::from(*each);
        [code - 1, code, code + 1]
            .into_iter()
            .filter_map(char::from_u32)
    };
    let tried: BTreeSet<char> = white
        .iter()
        .flat_map(beside)
        .chain(['\u{180e}', '\u{200b}', '\u{feff}'])
        .collect();

    let mut blank = BTreeSet::new();
    for each in tried {
        let file =
            json!({ "impact": { "inert": [{ "change": "docs", "why": each.to_string() }] } });
        let said = configuration(file.as_object().unwrap());
        assert_eq!(
            said == Said::Read,
            validator.is_valid(&file),
            "{each:?}: {said:?}"
        );
        if matches!(said, Said::Shape(_)) {
            blank.insert(each);
        }
    }

    assert_eq!((white.len(), &blank), (25, &white));
}
