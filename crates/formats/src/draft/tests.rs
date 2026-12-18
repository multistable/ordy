// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `init` returns, as a reader sees it: the file only where one was written, the grants counted, each unit with its own, and every result valid against its committed schema.

use serde_json::{Value, json};

use crate::{DRAFT_SCHEMA, Draft, DraftedUnit, Shown};

/// Returns whether `value` meets the committed schema of the result.
fn valid(value: &Value) -> bool {
    let schema: Value = serde_json::from_str(DRAFT_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(value)
}

/// A result names the file written, counts its units and grants, and says that they held.
///
/// Scenario: a draft of twenty-one units, the first of which reads two and publishes one, written into `ordy.toml`.
///
/// Expected behavior:
/// - the file is named, and the grants are two reads and one published;
/// - the units count twenty-one and name twenty, the first with its match and its two counts;
/// - `held` is `true`;
/// - the result is valid against the committed schema, and one that says `held` is `false` is not.
#[test]
fn a_draft_names_its_file_and_its_first_units() {
    let unit = |at: usize| DraftedUnit {
        name: format!("u{at:02}"),
        matched: format!("//shop/u{at:02}"),
        reads: if at == 0 { 2 } else { 0 },
        publishes: usize::from(at == 0),
    };
    let draft = Draft {
        producer: "ordy 0.1.0".to_owned(),
        file: Some("ordy.toml".to_owned()),
        reads: 2,
        publishes: 1,
        units: Shown::of((0..21).map(unit).collect()),
    };

    let value = draft.value();

    assert_eq!(value["file"], json!("ordy.toml"));
    assert_eq!(value["grants"], json!({ "reads": 2, "publishes": 1 }));
    assert_eq!(value["units"]["total"], json!(21));
    assert_eq!(value["units"]["units"].as_array().map(Vec::len), Some(20));
    assert_eq!(
        value["units"]["units"][0],
        json!({ "name": "u00", "match": "//shop/u00", "reads": 2, "publishes": 1 })
    );
    assert_eq!(value["held"], json!(true));
    assert!(valid(&value), "{value:#}");
    let mut unheld = value;
    unheld["held"] = json!(false);
    assert!(!valid(&unheld));
}

/// A draft of no unit names no file, and is a result as any other is.
///
/// Scenario: a draft with no unit, for which nothing is written.
///
/// Expected behavior:
/// - the result has no `file`, counts no unit and no grant, and says that it held;
/// - it is valid against the committed schema.
#[test]
fn a_draft_of_no_unit_names_no_file() {
    let draft = Draft {
        producer: "ordy 0.1.0".to_owned(),
        file: None,
        reads: 0,
        publishes: 0,
        units: Shown::of(Vec::new()),
    };

    let value = draft.value();

    assert_eq!(value.get("file"), None);
    assert_eq!(value["units"]["total"], json!(0));
    assert_eq!(value["grants"], json!({ "reads": 0, "publishes": 0 }));
    assert_eq!(value["held"], json!(true));
    assert!(valid(&value), "{value:#}");
}
