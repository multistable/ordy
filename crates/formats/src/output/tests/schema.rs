// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schemas and the registry as data: each file against what the code states.

use serde_json::{Map, Value, json};

use crate::{
    CHAIN_SCHEMA, CHAIN_VERSION, COMPATIBLE_SCHEMA, DECISION_SCHEMA, DECISION_VERSION,
    DESCRIPTION_SCHEMA, DRAFT_SCHEMA, DRAFT_VERSION, Description, Effect, FORMAT_VERSION,
    Generated, IMPACT_SCHEMA, IMPACT_VERSION, Leaf, MIGRATION_SCHEMA, MIGRATION_VERSION,
    OUTPUT_SCHEMA, Owed, PROFILE_SCHEMA, PROFILE_VERSION, RECORD_SCHEMA, RECORD_VERSION,
    RECORDING_SCHEMA, RECORDING_VERSION, REGISTRY, REGISTRY_SCHEMA, Reason, SET_SCHEMA,
    SET_VERSION, Tree, TreeEntry, TreeOption, breaks, chain_schema, compatible_schema,
    decision_schema, description_schema, draft_schema, generated, impact_schema, migration_schema,
    output_schema, owed, profile_schema, record_schema, recording_schema, registry_schema,
    set_schema,
};

/// Returns a leaf with one example and one refusal, as a description gives it.
fn leaf() -> Leaf {
    Leaf {
        path: "graph reach".to_owned(),
        description: "A stand-in leaf.".to_owned(),
        template: "ordy graph reach <name>".to_owned(),
        parameters: Map::new(),
        result: Map::new(),
        examples: vec!["ordy graph reach a".to_owned()],
        effect: Effect::Read,
        errors: vec![Reason::UnknownOption],
    }
}

/// Returns whether `described` meets the committed schema of a description.
fn meets_the_schema(described: &Value) -> bool {
    let schema: Value = serde_json::from_str(DESCRIPTION_SCHEMA).unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .is_valid(described)
}

/// Returns what a failure of `file` against its `committed` text says: its path, and each break of a reader of the committed schema.
fn differs(file: &Generated, committed: &str) -> String {
    let broken = match (&file.schema, serde_json::from_str::<Value>(committed)) {
        (Some(now), Ok(was)) => breaks(&was, now),
        _ => Vec::new(),
    };
    if broken.is_empty() {
        file.path.clone()
    } else {
        format!(
            "{}, whose change breaks a reader of the committed file: {}",
            file.path,
            broken.join("; ")
        )
    }
}

/// Returns the committed text of each file that the crate generates, in their order.
const fn committed_files() -> [&'static str; 14] {
    [
        OUTPUT_SCHEMA,
        DESCRIPTION_SCHEMA,
        REGISTRY_SCHEMA,
        REGISTRY,
        RECORD_SCHEMA,
        PROFILE_SCHEMA,
        CHAIN_SCHEMA,
        SET_SCHEMA,
        COMPATIBLE_SCHEMA,
        DECISION_SCHEMA,
        IMPACT_SCHEMA,
        RECORDING_SCHEMA,
        MIGRATION_SCHEMA,
        DRAFT_SCHEMA,
    ]
}

/// Each committed file is what the code states, and carries the format's version in its name.
///
/// Scenario: the files that the crate generates are listed, and each text is compared with the committed text of the same file.
///
/// Expected behavior:
/// - the files are `schemas/output.v1.json`, `schemas/description.v1.json`, `schemas/registry.v1.json`, `registry.v1.json`, `schemas/record.v1.json`, `schemas/profile.v0.json`, `schemas/chain.v0.json`, `schemas/set.v0.json`, `schemas/compatible.v0.json`, `schemas/decision.v0.json`, `schemas/impact.v0.json`, `schemas/recording.v0.json`, `schemas/migration.v0.json` and `schemas/draft.v0.json`, the number being the version of the output's format and of the record's, `1`, and of the profile's, the chain's, the set's, the compatible reading's, the decision's, the impact's, the recording's, the migration's and the draft's, `0`;
/// - the thirteen schemas carry the schema that the code states, against which a change to each is judged, and the registry's data none;
/// - each schema states as its `$id` the name of its file without `.json`, `output.v1`, `description.v1`, `registry.v1`, `record.v1`, `profile.v0`, `chain.v0`, `set.v0`, `compatible.v0`, `decision.v0`, `impact.v0`, `recording.v0`, `migration.v0` and `draft.v0`;
/// - each committed text is byte for byte the text that the code states, so that a file edited by hand fails here.
#[test]
fn each_committed_file_is_what_the_code_states_and_carries_the_version_in_its_name() {
    let files = generated();

    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(
        (
            FORMAT_VERSION,
            RECORD_VERSION,
            PROFILE_VERSION,
            CHAIN_VERSION,
            SET_VERSION,
            DECISION_VERSION,
            IMPACT_VERSION,
            RECORDING_VERSION,
            MIGRATION_VERSION,
            DRAFT_VERSION
        ),
        (1, 1, 0, 0, 0, 0, 0, 0, 0, 0)
    );
    assert_eq!(
        paths,
        [
            "schemas/output.v1.json",
            "schemas/description.v1.json",
            "schemas/registry.v1.json",
            "registry.v1.json",
            "schemas/record.v1.json",
            "schemas/profile.v0.json",
            "schemas/chain.v0.json",
            "schemas/set.v0.json",
            "schemas/compatible.v0.json",
            "schemas/decision.v0.json",
            "schemas/impact.v0.json",
            "schemas/recording.v0.json",
            "schemas/migration.v0.json",
            "schemas/draft.v0.json"
        ]
    );
    let judged: Vec<Option<Value>> = files.iter().map(|file| file.schema.clone()).collect();
    assert_eq!(
        judged,
        [
            Some(output_schema()),
            Some(description_schema()),
            Some(registry_schema()),
            None,
            Some(record_schema()),
            Some(profile_schema()),
            Some(chain_schema()),
            Some(set_schema()),
            Some(compatible_schema()),
            Some(decision_schema()),
            Some(impact_schema()),
            Some(recording_schema()),
            Some(migration_schema()),
            Some(draft_schema())
        ]
    );
    let ids: Vec<Option<&str>> = judged
        .iter()
        .flatten()
        .map(|schema| schema.get("$id").and_then(Value::as_str))
        .collect();
    assert_eq!(
        ids,
        [
            Some("output.v1"),
            Some("description.v1"),
            Some("registry.v1"),
            Some("record.v1"),
            Some("profile.v0"),
            Some("chain.v0"),
            Some("set.v0"),
            Some("compatible.v0"),
            Some("decision.v0"),
            Some("impact.v0"),
            Some("recording.v0"),
            Some("migration.v0"),
            Some("draft.v0")
        ]
    );
    for (file, committed) in files.iter().zip(committed_files()) {
        assert_eq!(file.text, committed, "{}", differs(file, committed));
    }
}

/// Returns the generated file of the schema of an output, its schema changed by `plant`.
fn output_planted(plant: impl FnOnce(&mut Map<String, Value>)) -> Generated {
    let mut schema = output_schema();
    if let Some(result) = schema
        .pointer_mut("/$defs/Result/properties")
        .and_then(Value::as_object_mut)
    {
        plant(result);
    }
    Generated {
        path: "schemas/output.v1.json".to_owned(),
        text: format!("{schema:#}\n"),
        schema: Some(schema),
    }
}

/// A run that refuses a break owes each break and no file, not even one whose change breaks nothing.
///
/// Scenario: the generator's files are given with their committed texts: the schema of an output drops the result's `args`; the schema of a description is stale, its committed text holding one space more; the registry's schema and its data are as committed.
///
/// Expected behavior:
/// - what is owed is exactly one break, of `schemas/output.v1.json`: `` the property `args` of `#/$defs/Result` is removed ``;
/// - no file is owed as changed.
#[test]
fn a_run_that_refuses_a_break_owes_each_break_and_no_file() {
    let mut files: Vec<(Generated, Option<String>)> = generated()
        .into_iter()
        .zip([OUTPUT_SCHEMA, DESCRIPTION_SCHEMA, REGISTRY_SCHEMA, REGISTRY])
        .map(|(file, committed)| (file, Some(committed.to_owned())))
        .collect();
    files[0].0 = output_planted(|result| {
        result.remove("args");
    });
    files[1].1 = Some(format!(" {DESCRIPTION_SCHEMA}"));

    let decided = owed(files);

    assert_eq!(
        decided,
        Ok(vec![Owed::Break {
            path: "schemas/output.v1.json".to_owned(),
            how: "the property `args` of `#/$defs/Result` is removed".to_owned(),
        }])
    );
    assert!(
        decided
            .iter()
            .flatten()
            .all(|owed| !matches!(owed, Owed::Changed(_)))
    );
}

/// A change that breaks no reader, and a file that is not there, are owed as changed, and a file as committed owes nothing.
///
/// Scenario: the schema of an output gains a property `planted` in its result, against its committed text; the schema of a description has no committed file; the registry's data is as committed.
///
/// Expected behavior:
/// - what is owed is the two schemas, each as changed with the text that the code states, in the generator's order;
/// - the registry is owed nothing.
#[test]
fn a_change_that_breaks_no_reader_and_a_missing_file_are_owed_as_changed() {
    let grown = output_planted(|result| {
        result.insert("planted".to_owned(), json!({ "type": "string" }));
    });
    let [_, description, _, registry, _, _, _, _, _, _, _, _, _, _] =
        <[Generated; 14]>::try_from(generated()).unwrap();
    let files = vec![
        (grown.clone(), Some(OUTPUT_SCHEMA.to_owned())),
        (description.clone(), None),
        (registry, Some(REGISTRY.to_owned())),
    ];

    let decided = owed(files).unwrap();

    assert_eq!(decided, [Owed::Changed(grown), Owed::Changed(description)]);
    assert!(
        !decided
            .iter()
            .any(|owed| matches!(owed, Owed::Changed(file) if file.path == "registry.v1.json"))
    );
}

/// A committed schema that is not JSON is refused with a sentence, since a change to it cannot be judged.
///
/// Scenario: the schema of an output is given with the committed text `not json`.
///
/// Expected behavior:
/// - the decision is refused with a sentence that opens ``the committed file `schemas/output.v1.json` is not JSON (`` and ends with what to do.
#[test]
fn a_committed_schema_that_is_not_json_is_refused_with_a_sentence() {
    let output = generated().remove(0);

    let refused = owed(vec![(output, Some("not json".to_owned()))]).unwrap_err();

    assert!(refused.starts_with("the committed file `schemas/output.v1.json` is not JSON ("));
    assert!(
        refused.ends_with(
            "so a change to it cannot be judged: restore it, then run the generator again"
        )
    );
}

/// Every file that the crate publishes is a schema, or data whose schema the crate publishes beside the other schemas.
///
/// Scenario: each file that the crate generates and that states no schema is looked for among the schemas by its name; the registry's data is then given to the validator with its committed schema.
///
/// Expected behavior:
/// - the one file of data is `registry.v1.json`, and `schemas/registry.v1.json` is a schema that the crate generates;
/// - the committed registry meets its committed schema, and the registry with a code renamed does not.
#[test]
fn every_file_that_the_crate_publishes_is_a_schema_or_has_one() {
    let files = generated();

    let data: Vec<(&str, bool)> = files
        .iter()
        .filter(|file| file.schema.is_none())
        .map(|file| {
            let beside = format!("schemas/{}", file.path);
            let has = files
                .iter()
                .any(|other| other.path == beside && other.schema.is_some());
            (file.path.as_str(), has)
        })
        .collect();
    let schema: Value = serde_json::from_str(REGISTRY_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let registry: Value = serde_json::from_str(REGISTRY).unwrap();
    let mut renamed = registry.clone();
    renamed["codes"][0]["name"] = json!("planted");

    assert_eq!(data, [("registry.v1.json", true)]);
    assert!(
        validator.is_valid(&registry),
        "the committed registry does not meet its committed schema"
    );
    assert!(!validator.is_valid(&renamed));
}

/// Each committed schema is a JSON Schema that a validator takes.
///
/// Scenario: the three committed schemas, of an output, of a description and of the registry's data, are given to the validator.
///
/// Expected behavior:
/// - each is JSON, names the dialect of 2020-12, and is taken as a schema.
#[test]
fn each_committed_schema_is_a_json_schema_that_a_validator_takes() {
    for committed in [OUTPUT_SCHEMA, DESCRIPTION_SCHEMA, REGISTRY_SCHEMA] {
        let schema: Value = serde_json::from_str(committed).unwrap();

        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        assert!(jsonschema::validator_for(&schema).is_ok());
    }
}

/// The tree is described under `tree`, with its leaves and the options that every command takes.
///
/// Scenario: a tree of one leaf and one option is described.
///
/// Expected behavior:
/// - the value is one object whose one key is `tree`, holding `leaves` and `options`, each entry with its two fields in order;
/// - the value meets the committed schema of a description.
#[test]
fn the_tree_is_described_under_tree_with_its_leaves_and_options() {
    let described = Description::Tree(Tree {
        leaves: vec![TreeEntry {
            path: "describe".to_owned(),
            description: "Describes.".to_owned(),
        }],
        options: vec![TreeOption {
            name: "--human".to_owned(),
            description: "Renders.".to_owned(),
        }],
    })
    .value();

    assert_eq!(
        described.to_string(),
        r#"{"tree":{"leaves":[{"path":"describe","description":"Describes."}],"options":[{"name":"--human","description":"Renders."}]}}"#
    );
    assert!(meets_the_schema(&described));
}

/// A leaf is described under `leaf`, with the eight fields of the page, and each refusal with its code, its exit class and its fix.
///
/// Scenario: a stand-in leaf that reads and lists the refusal `unknown_option` is described.
///
/// Expected behavior:
/// - the value is one object whose one key is `leaf`, holding `path`, `description`, `template`, `parameters`, `result`, `examples`, `effect` and `errors`, in that order;
/// - the refusal is written with `reason`, `code`, `exit_class` and `fix`, from the registry;
/// - the value meets the committed schema, and the same leaf with an effect that is none of the three does not.
#[test]
fn a_leaf_is_described_under_leaf_with_the_fields_of_the_page() {
    let described = Description::Leaf(Box::new(leaf())).value();

    assert_eq!(
        described,
        json!({
            "leaf": {
                "path": "graph reach",
                "description": "A stand-in leaf.",
                "template": "ordy graph reach <name>",
                "parameters": {},
                "result": {},
                "examples": ["ordy graph reach a"],
                "effect": "read",
                "errors": [{
                    "reason": "unknown_option",
                    "code": "usage",
                    "exit_class": 2,
                    "fix": "Give only options that the command takes: its description lists its own, and the list of every leaf gives those that every command takes."
                }]
            }
        })
    );
    let keys: Vec<&str> = described["leaf"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "path",
            "description",
            "template",
            "parameters",
            "result",
            "examples",
            "effect",
            "errors"
        ]
    );
    assert!(meets_the_schema(&described));
    let mut signalling = described.clone();
    signalling["leaf"]["effect"] = json!("signal");
    assert!(!meets_the_schema(&signalling));
}

/// No object of a description is closed in the schema: a field added inside any of them still meets it.
///
/// Scenario: the description of a tree and that of a leaf are checked against `schemas/description.v1.json` with a field that version 1 does not name added, one at a time, beside `tree`, inside `tree`, inside a leaf of the tree, inside an option, beside `leaf`, inside `leaf`, and inside a refusal that the leaf lists.
///
/// Expected behavior:
/// - each of the seven descriptions is valid.
#[test]
fn no_object_of_a_description_is_closed_in_the_schema() {
    let tree = Description::Tree(Tree {
        leaves: vec![TreeEntry {
            path: "describe".to_owned(),
            description: "Describes.".to_owned(),
        }],
        options: vec![TreeOption {
            name: "--human".to_owned(),
            description: "Renders.".to_owned(),
        }],
    })
    .value();
    let leaf = Description::Leaf(Box::new(leaf())).value();
    let added = json!(1);

    let mut later = Vec::new();
    for pointer in ["", "/tree", "/tree/leaves/0", "/tree/options/0"] {
        let mut described = tree.clone();
        let object = described
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap();
        object.insert("added_later".to_owned(), added.clone());
        later.push(described);
    }
    for pointer in ["", "/leaf", "/leaf/errors/0"] {
        let mut described = leaf.clone();
        let object = described
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap();
        object.insert("added_later".to_owned(), added.clone());
        later.push(described);
    }

    assert_eq!(later.len(), 7);
    for described in later {
        assert!(meets_the_schema(&described), "{described}");
    }
}

/// The three effects are spelt `read`, `write` and `destructive`.
///
/// Scenario: every effect is asked for its name.
///
/// Expected behavior:
/// - the names are `read`, `write` and `destructive`, in order of consequence.
#[test]
fn the_three_effects_are_spelt_read_write_and_destructive() {
    let names: Vec<&str> = Effect::ALL.iter().map(|effect| effect.name()).collect();

    assert_eq!(names, ["read", "write", "destructive"]);
}
