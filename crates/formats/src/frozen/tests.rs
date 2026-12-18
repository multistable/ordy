// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `rules freeze` returns, as a reader sees it: the file written, how many contracts it holds, each part of what was listed under its own name, and every result valid against its committed schema.

use serde_json::{Value, json};

use crate::{FROZEN_SCHEMA, Frozen, ListedRule, Shown};

/// Returns whether `value` meets the committed schema of the result.
fn valid(value: &Value) -> bool {
    let schema: Value = serde_json::from_str(FROZEN_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(value)
}

/// Returns a rule listed: `id`, declared at line 3 of `ordy.toml`, for the reason `why`.
fn listed(id: &str, why: &str) -> ListedRule {
    ListedRule {
        id: id.to_owned(),
        file: "ordy.toml".to_owned(),
        line: 3,
        why: why.to_owned(),
    }
}

/// A result names the file written and its contracts, and lists each rule under the part that says how it was written.
///
/// Scenario: a freezing that wrote `.importlinter` with two contracts, left one rule out, widened one and narrowed none.
///
/// Expected behavior:
/// - the file and the count of contracts are named;
/// - the rule left out is under `left_out`, the one widened under `widened`, and `narrowed` counts none;
/// - the result is valid against the committed schema, and a result whose listed rule stands at line 0 is not.
#[test]
fn a_freezing_names_its_file_and_lists_each_rule_by_how_it_was_written() {
    let frozen = Frozen {
        producer: "ordy 0.1.0".to_owned(),
        file: ".importlinter".to_owned(),
        contracts: 2,
        left_out: Shown::of(vec![listed("units", "It only reports its breaches.")]),
        widened: Shown::of(vec![listed("apart", "It judges the source files alone.")]),
        narrowed: Shown::of(Vec::new()),
    };

    let value = frozen.value();

    assert_eq!(value["file"], json!(".importlinter"));
    assert_eq!(value["contracts"], json!(2));
    assert_eq!(value["left_out"]["left_out"][0]["id"], json!("units"));
    assert_eq!(value["widened"]["widened"][0]["id"], json!("apart"));
    assert_eq!(value["narrowed"]["total"], json!(0));
    assert!(valid(&value), "{value:#}");
    let mut nowhere = value;
    nowhere["widened"]["widened"][0]["line"] = json!(0);
    assert!(!valid(&nowhere));
}
