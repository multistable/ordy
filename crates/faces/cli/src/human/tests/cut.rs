// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lists that a rendering cuts, each followed by how many more it holds: a check's rules, with the new and the owed breaches among those that it does not name, and the paths of a ground of `impact`.

use formats::{Outcome, Output};
use serde_json::{Map, Value, json};

use crate::render;

/// The page of the check, whose example result is rendered.
const PAGE: &str = include_str!("../../../../../../docs/spec/check.md");

/// Returns the page's example of a check's result, its record counting `more` rules more than the two that it names, holding `new` new and `owed` owed breaches among them, as it is rendered.
fn cut(more: u64, new: u64, owed: u64) -> String {
    let line = PAGE
        .lines()
        .find(|line| line.starts_with(r#"{"format_version":1,"ok":true,"command":"ordy check""#))
        .unwrap();
    let mut result = serde_json::from_str::<Value>(line).unwrap()["result"].clone();
    result["rules"]["total"] = json!(2 + more);
    result["rules"]["truncated"] = json!(true);
    result["findings"]["total"] = json!(1 + new);
    result["findings"]["truncated"] = json!(new > 0);
    result["owed"]["total"] = json!(owed);
    result["owed"]["truncated"] = json!(owed > 0);
    result["unaccepted"] = json!({ "certain": owed, "possible": 0 });
    let outcome = Outcome::Result {
        args: Map::new(),
        result,
    };
    render(&Output::new("ordy check", outcome, Vec::new()))
}

/// The rules that a check's record counts and does not name are told after those that it names, by how many, with the new and the owed breaches among them: the record's totals less those of the rules that it names.
///
/// Scenario: the page's example result, which names two rules, one of them with a new breach, its record counting 23 more with no breach among them; then 23 more holding 7 owed breaches; then one more holding 2 new ones.
///
/// Expected behavior:
/// - the first says `and 23 more rules, with 0 new and 0 owed`, after the second rule's lines;
/// - the second says `and 23 more rules, with 0 new and 7 owed`;
/// - the third says `and 1 more rule, with 2 new and 0 owed`.
#[test]
fn the_rules_that_a_record_does_not_name_are_told_by_how_many_with_their_breaches() {
    let (none, owed, new) = (cut(23, 0, 0), cut(23, 0, 7), cut(1, 2, 0));

    let after = "0 by a file with no module name\nand 23 more rules, with 0 new and 0 owed\n";
    assert!(none.contains(after), "{none}");
    assert!(
        owed.contains("\nand 23 more rules, with 0 new and 7 owed\n"),
        "{owed}"
    );
    assert!(
        new.contains("\nand 1 more rule, with 2 new and 0 owed\n"),
        "{new}"
    );
}

/// The paths that a ground of `impact` names are followed by how many more it holds.
///
/// Scenario: a result of `impact` whose one ground, `unread`, names two of 25 paths, rendered; and the same naming both of its two.
///
/// Expected behavior:
/// - the first renders the two paths and then `    … and 23 more`, before the ground's fix;
/// - the second renders no such line.
#[test]
fn the_paths_that_a_ground_names_are_followed_by_how_many_more() {
    let rendered = |total: u64| {
        let none: [Value; 0] = [];
        let result = json!({
            "commit": "5e1f9b2c0d4a6e8f1b3c5d7e9f0a2b4c6d8e0f1a", "working": false,
            "base": { "asked": "HEAD~1", "from": "option", "commits": ["9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b"], "shallow": false },
            "suite": { "total": 4, "owed": 0 },
            "decision": "everything",
            "grounds": [{
                "by": "unread", "says": "Nothing says which tests use them.", "fix": "Say which tests use them.",
                "paths": { "count": 2, "total": total, "truncated": total > 2, "paths": ["data/a.csv", "data/b.csv"] },
            }],
            "causes": { "count": 0, "total": 0, "truncated": false, "causes": none },
            "untested": { "count": 0, "total": 0, "truncated": false, "files": none },
        });
        let outcome = Outcome::Result {
            args: Map::new(),
            result,
        };
        render(&Output::new("ordy impact", outcome, Vec::new()))
    };

    let (cut, whole) = (rendered(25), rendered(2));

    let paths =
        "    data/a.csv\n    data/b.csv\n    … and 23 more\n    fix: Say which tests use them.\n";
    assert!(cut.contains(paths), "{cut}");
    assert!(!whole.contains("more"), "{whole}");
}
