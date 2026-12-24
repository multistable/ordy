// SPDX-License-Identifier: MIT OR Apache-2.0
//! How what `nothing_to_freeze` left out keeps the line's bound: its texts are cut before its list gives way.

use serde_json::{Value, json};

use super::longest::left_out;
use super::{arguments, described, escaped, refused};
use crate::output::text::shield;
use crate::{ECHO, LINE, ListedRule, Outcome, Output, Refusal, Shown};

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

/// The texts of what was left out are cut together where the line would pass its bound, and each item is kept.
///
/// Scenario: ten rules left out of twelve, each with a short id and file and a why of 400 letters, so that the line passes 4,096 bytes until each why is cut to 64.
///
/// Expected behavior:
/// - all ten are named, each with its id, its file and its line as they are, and the first 64 letters of its why and `…`;
/// - `count` is `10`, `total` `12` and `truncated` `true`.
#[test]
fn the_whys_of_what_was_left_out_are_cut_before_an_item_is_left_unsaid() {
    let rules = (1..=10).map(|line| ListedRule {
        id: format!("rule-{line}"),
        file: "ordy.toml".to_owned(),
        line,
        why: "w".repeat(400),
    });
    let refusal = Refusal::nothing_to_freeze(".", Shown::naming(12, rules.collect()));
    let output = refused("ordy rules freeze", arguments("."), refusal, described());

    let kept = carried(&output.line());

    let why = format!("{}…", "w".repeat(64));
    let items: Vec<Value> = (1..=10)
        .map(|line| json!({ "id": format!("rule-{line}"), "file": "ordy.toml", "line": line, "why": why }))
        .collect();
    let wanted = json!({ "count": 10, "total": 12, "truncated": true, "left_out": items });
    assert_eq!(kept, wanted);
}

/// The list of what was left out gives way from its tail once every text is cut to nothing, and only as far as the line needs.
///
/// Scenario: a hundred rules left out of 1,000, whose ids, files and whys are each 128 characters U+0085 and `…`, as the arguments and the folder are: once each is `…`, the items still pass the bound.
///
/// Expected behavior:
/// - the items kept are the first, each text `…` alone and each line whole; `count` is how many they are, `total` `1000` and `truncated` `true`;
/// - the line that names one more, its texts cut alike, would pass the bound.
#[test]
fn what_was_left_out_gives_way_from_its_tail_once_every_text_is_cut() {
    let text = escaped(ECHO);
    let refusal = Refusal::nothing_to_freeze(&text, left_out(1_000, &text));
    let output = refused("ordy rules freeze", arguments(&text), refusal, described());

    let kept = carried(&output.line());

    let named = kept["left_out"].as_array().unwrap().len();
    let cut = left_out(1_000, "…").items().to_vec();
    let first = |count: usize| Shown::naming(1_000, cut.iter().take(count).cloned().collect());
    let line = |count: usize| {
        let refusal = Refusal::nothing_to_freeze("…", first(count));
        let output = refused("ordy rules freeze", arguments("…"), refusal, described());
        shield(&output.value().to_string())
    };
    assert_eq!(kept, carried(&line(named)));
    assert_eq!(
        (&kept["count"], &kept["total"], &kept["truncated"]),
        (&json!(named), &json!(1_000), &json!(true))
    );
    assert!(line(named + 1).len() >= LINE);
}
