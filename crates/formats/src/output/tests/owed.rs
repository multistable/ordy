// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the generator owes each file that the code states: a file that is not as committed is written, unless the schemas that the code states break a reader of the base's, which a branch's own earlier change never stands in for; a format that the base publishes and the code no longer states breaks, unless the change retires it.

use serde_json::{Map, Value, json};

use crate::{
    Before, CONFIGURATION_SCHEMA, DESCRIPTION_SCHEMA, Generated, OUTPUT_SCHEMA, Owed, REGISTRY,
    REGISTRY_SCHEMA, generated, output_schema, owed,
};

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

/// Returns the committed schemas of an output and of a description, each with the name of its file: the folder before a change, as a base holds it.
fn base() -> Vec<(String, Value)> {
    [
        ("output.v1.json", OUTPUT_SCHEMA),
        ("description.v1.json", DESCRIPTION_SCHEMA),
    ]
    .into_iter()
    .map(|(name, text)| (name.to_owned(), serde_json::from_str(text).unwrap()))
    .collect()
}

/// A run that refuses a break owes each break and no file, not even one whose change breaks nothing.
///
/// Scenario: the generator's files are given with their committed texts, and judged against the base's schemas of an output and of a description: the schema of an output drops the result's `args`; the schema of a description is stale, its committed text holding one space more; the registry's schema and its data are as committed.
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
    let schemas = base();

    let decided = owed(
        files,
        Some(Before {
            schemas: &schemas,
            retired: &[],
        }),
    );

    assert_eq!(
        decided,
        vec![Owed::Break {
            path: "schemas/output.v1.json".to_owned(),
            how: "the property `args` of `#/$defs/Result` is removed".to_owned(),
        }]
    );
    assert!(decided.iter().all(|owed| !matches!(owed, Owed::Changed(_))));
}

/// A change that breaks no reader, and a file that is not there, are owed as changed, and a file as committed owes nothing.
///
/// Scenario: judged against the base's schemas of an output and of a description, the schema of an output gains a property `planted` in its result, against its committed text; the schema of a description has no committed file; the registry's data is as committed.
///
/// Expected behavior:
/// - what is owed is the two schemas, each as changed with the text that the code states, in the generator's order;
/// - the registry is owed nothing.
#[test]
fn a_change_that_breaks_no_reader_and_a_missing_file_are_owed_as_changed() {
    let grown = output_planted(|result| {
        result.insert("planted".to_owned(), json!({ "type": "string" }));
    });
    let all = generated();
    let named = |path: &str| all.iter().find(|file| file.path == path).cloned().unwrap();
    let (description, registry) = (
        named("schemas/description.v1.json"),
        named("registry.v1.json"),
    );
    let files = vec![
        (grown.clone(), Some(OUTPUT_SCHEMA.to_owned())),
        (description.clone(), None),
        (registry, Some(REGISTRY.to_owned())),
    ];
    let schemas = base();

    let decided = owed(
        files,
        Some(Before {
            schemas: &schemas,
            retired: &[],
        }),
    );

    assert_eq!(decided, [Owed::Changed(grown), Owed::Changed(description)]);
    assert!(
        !decided
            .iter()
            .any(|owed| matches!(owed, Owed::Changed(file) if file.path == "registry.v1.json"))
    );
}

/// A schema that a branch reworks is judged against the base's, not against the branch's own earlier change, and with no base nothing is judged.
///
/// Scenario: the branch's first change gave the result of an output a property `planted`, which the committed schema holds; it now states `kept` in its place. That schema is judged against the base's schema of an output, which holds neither, then with no base; last, the schema of an output that drops the result's `args` is judged with no base.
///
/// Expected behavior:
/// - against the base, the reworked schema is owed as changed and nothing breaks, though its committed text holds `planted` and the code drops it;
/// - with no base, it is owed as changed too;
/// - with no base, the schema that drops `args` is owed as changed and is no break.
#[test]
fn a_schema_that_a_branch_reworks_is_judged_against_the_base_and_not_its_own_earlier_change() {
    let first = output_planted(|result| {
        result.insert("planted".to_owned(), json!({ "type": "string" }));
    });
    let reworked = output_planted(|result| {
        result.insert("kept".to_owned(), json!({ "type": "string" }));
    });
    let narrowed = output_planted(|result| {
        result.remove("args");
    });
    let mut schemas = base();
    schemas.truncate(1);
    let committed = || Some(first.text.clone());

    let against_the_base = owed(
        vec![(reworked.clone(), committed())],
        Some(Before {
            schemas: &schemas,
            retired: &[],
        }),
    );
    let with_no_base = owed(vec![(reworked.clone(), committed())], None);
    let narrowed_with_no_base = owed(
        vec![(narrowed.clone(), Some(OUTPUT_SCHEMA.to_owned()))],
        None,
    );

    assert_eq!(against_the_base, [Owed::Changed(reworked.clone())]);
    assert_eq!(with_no_base, [Owed::Changed(reworked)]);
    assert_eq!(narrowed_with_no_base, [Owed::Changed(narrowed)]);
}

/// A format that the base publishes and the code no longer states is a break, unless the change retires it.
///
/// Scenario: the code states the schema of an output alone, as committed, and is judged against the base's schemas of an output and of a description, and of a configuration, which another crate's generator gives: with no format retired, then with `description.v1` retired.
///
/// Expected behavior:
/// - with none retired, what is owed is one break, at `schemas/description.v1.json`: the format `description.v1` is no longer published;
/// - with `description.v1` retired, nothing is owed;
/// - the configuration's is told in neither: a change to it is judged from the folder itself ([`crate::narrowings`]).
#[test]
fn a_format_that_the_code_no_longer_states_breaks_unless_the_change_retires_it() {
    let output = generated().remove(0);
    let files = || vec![(output.clone(), Some(OUTPUT_SCHEMA.to_owned()))];
    let mut schemas = base();
    let configuration = serde_json::from_str(CONFIGURATION_SCHEMA).unwrap();
    schemas.push(("configuration.v1.json".to_owned(), configuration));
    let retired = ["description.v1".to_owned()];

    let kept = owed(
        files(),
        Some(Before {
            schemas: &schemas,
            retired: &[],
        }),
    );
    let declared = owed(
        files(),
        Some(Before {
            schemas: &schemas,
            retired: &retired,
        }),
    );

    assert_eq!(
        kept,
        [Owed::Break {
            path: "schemas/description.v1.json".to_owned(),
            how: "the format `description.v1`, which the committed schemas publish, is no longer published, and a reader of it loses it".to_owned(),
        }]
    );
    assert_eq!(declared, []);
}
