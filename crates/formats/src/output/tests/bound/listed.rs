// SPDX-License-Identifier: MIT OR Apache-2.0
//! How what `nothing_to_freeze` left out keeps the line's bound: its list gives way before any text, so that each item says why.

use serde_json::{Value, json};

use super::{arguments, described, refused};
use crate::output::text::shield;
use crate::{LINE, ListedRule, Outcome, Output, Refusal, Shown};

/// Returns the refusal that `line` carries as `rules freeze` prints it, which holds the bound and both next actions whole: its `left_out`.
fn carried(line: &str) -> Value {
    let read = Output::read(line).unwrap();
    assert!(line.len() < LINE, "{}", line.len());
    assert_eq!(read.next_actions(), described());
    let Outcome::Refusal { refusal, .. } = read.outcome() else {
        panic!("the line is read as a result");
    };
    refusal.details()["left_out"].clone()
}

/// Returns the rule left out at the line `line` of `ordy.toml`, for the reason `why`.
fn rule(line: u32, why: &str) -> ListedRule {
    ListedRule {
        id: format!("rule-{line}"),
        file: "ordy.toml".to_owned(),
        line,
        why: why.to_owned(),
    }
}

/// What was left out gives way from its tail where the line would pass its bound, only as far as the line needs, and what stays says why in whole words.
///
/// Scenario: ten rules left out of twelve, each with a why of 600 letters.
///
/// Expected behavior:
/// - the rules kept are the first, each with its id, its file, its line and its why whole, and the folder and the arguments are as given;
/// - `count` is how many they are, more than one and fewer than ten, `total` `12` and `truncated` `true`;
/// - the line that names one more, as whole, would pass the bound.
#[test]
fn what_was_left_out_gives_way_from_its_tail_before_any_why_is_cut() {
    let why = "w".repeat(600);
    let first = |count: u32| {
        let rules = (1..=count).map(|line| rule(line, &why));
        let refusal = Refusal::nothing_to_freeze(".", Shown::naming(12, rules.collect()));
        refused("ordy rules freeze", arguments("."), refusal, described())
    };

    let line = first(10).line();

    let kept = carried(&line);
    let named = u32::try_from(kept["left_out"].as_array().unwrap().len()).unwrap();
    assert!((2..10).contains(&named), "{named}");
    let written = |count: u32| shield(&first(count).value().to_string());
    assert_eq!(line, written(named));
    let counted = json!([named, 12, true]);
    assert_eq!(
        json!([kept["count"], kept["total"], kept["truncated"]]),
        counted
    );
    assert!(written(named + 1).len() >= LINE);
}

/// A text of what was left out is cut only where the line does not hold the first rule alone.
///
/// Scenario: three rules left out, the first with a why of 5,000 letters and the others with one of a word.
///
/// Expected behavior:
/// - the first alone is named, its id, its file and its line as they are, with the first 64 letters of its why and `…`;
/// - `count` is `1`, `total` `3` and `truncated` `true`.
#[test]
fn a_why_is_cut_only_where_the_line_does_not_hold_the_first_rule_alone() {
    let rules = vec![
        rule(1, &"w".repeat(5_000)),
        rule(2, "Two."),
        rule(3, "Three."),
    ];
    let refusal = Refusal::nothing_to_freeze(".", Shown::of(rules));
    let output = refused("ordy rules freeze", arguments("."), refusal, described());

    let kept = carried(&output.line());

    let why = format!("{}…", "w".repeat(64));
    let item = json!({ "id": "rule-1", "file": "ordy.toml", "line": 1, "why": why });
    let wanted = json!({ "count": 1, "total": 3, "truncated": true, "left_out": [item] });
    assert_eq!(kept, wanted);
}
