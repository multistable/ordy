// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lists that a rendering cuts, each followed by how many more it holds: a check's rules, with what the record tells of those that it does not name, and the paths of a ground of `impact`.

use formats::{Outcome, Output};
use serde_json::{Map, Value, json};

use crate::render;

/// The page of the check, whose example result is rendered.
const PAGE: &str = include_str!("../../../../../../docs/spec/check.md");

/// Returns the page's example of a check's result, its record counting `more` rules more than it names, past the last that it names, holding `new` new and `owed` owed breaches among them, the last rule named having a new breach where `last` is [`Last::New`], as it is rendered.
fn cut(more: u64, new: u64, owed: u64, last: Last) -> String {
    let line = PAGE
        .lines()
        .find(|line| line.starts_with(r#"{"format_version":1,"ok":true,"command":"ordy check""#))
        .unwrap();
    let mut result = serde_json::from_str::<Value>(line).unwrap()["result"].clone();
    result["rules"]["total"] = json!(2 + more);
    result["rules"]["truncated"] = json!(true);
    let mut findings = 1 + new;
    if last == Last::New {
        result["rules"]["rules"][1]["verdict"] = json!("broken");
        result["rules"]["rules"][1]["new"] = json!({ "certain": 1, "possible": 0 });
        findings += 1;
    }
    result["findings"]["total"] = json!(findings);
    result["findings"]["truncated"] = json!(findings > 1);
    result["owed"]["total"] = json!(owed);
    result["owed"]["truncated"] = json!(owed > 0);
    result["unaccepted"] = json!({ "certain": owed, "possible": 0 });
    let outcome = Outcome::Result {
        args: Map::new(),
        result,
    };
    render(&Output::new("ordy check", outcome, Vec::new()))
}

/// What the last rule that a record names has.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Last {
    /// A new breach.
    New,
    /// None: it is kept.
    Kept,
}

/// The rules that a check's record counts and does not name are told after those that it names, by how many, and by what the record tells of them.
///
/// Scenario: the page's example result, which names two rules, the second kept, its record counting 23 more with no breach among them; then 23 more holding 7 owed breaches; then 23 more holding 2 new ones and none owed, the second named rule with a new breach.
///
/// Expected behavior:
/// - the first says `and 23 more rules, counted and not named: each kept`, after the second rule's lines;
/// - the second says `0 new and 7 owed breaches among them`;
/// - the third says `2 new and 0 owed breaches among them`, and that which were judged is not told, since the record names a rule not judged only after those with a new breach.
#[test]
fn the_rules_that_a_record_does_not_name_are_told_by_how_many_and_what_it_tells_of_them() {
    let (kept, owed, new) = (
        cut(23, 0, 0, Last::Kept),
        cut(23, 0, 7, Last::Kept),
        cut(23, 2, 0, Last::New),
    );

    let after = "0 by a file with no module name
and 23 more rules, counted and not named: each kept
";
    assert!(kept.contains(after), "{kept}");
    let among = "and 23 more rules, counted and not named: 0 new and 7 owed breaches among them\n";
    assert!(owed.contains(among), "{owed}");
    let told = "and 23 more rules, counted and not named: 2 new and 0 owed breaches among them, and which were judged is not told\n";
    assert!(new.contains(told), "{new}");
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
