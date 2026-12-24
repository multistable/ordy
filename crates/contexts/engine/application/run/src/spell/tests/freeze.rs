// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a freezing: the file named as the engine answers it, each rule listed under the part that says how it was written, and each refusal by its reason.

use compat::{Listed, Listing};
use rules::Place;
use serde_json::{Value, json};

use super::AT;
use crate::Because;
use crate::check::Unjudged;
use crate::engine::{Asked, InMemory};
use crate::flat::{Frozen, Unfrozen};
use crate::migrated::{How, Text};
use crate::spell::freeze::freeze;

/// Returns the rule `id` listed as `listing`, declared at line `line` of `ordy.toml`.
fn listed(id: &str, listing: Listing, line: u32) -> Listed {
    Listed {
        place: Place {
            file: "ordy.toml".to_owned(),
            line,
        },
        listing,
        id: id.to_owned(),
        why: "Why.".to_owned(),
    }
}

/// A freezing is spelled with the file that it makes, how many contracts it holds, and each rule under its part, and hands the file's text to the caller.
///
/// Scenario: an engine that freezes the folder into `.importlinter`, with one contract, one rule left out and two widened.
///
/// Expected behavior:
/// - the result names `.importlinter` and one contract, and the file to make holds the flat text;
/// - `left_out` names the one rule left out, `widened` the two widened, in their order, and `narrowed` none.
#[test]
fn a_freezing_is_spelled_by_its_file_and_each_part_of_what_it_listed() {
    let file = ".importlinter".to_owned();
    let text = Text {
        file: file.clone(),
        how: How::Created,
        text: "[importlinter]\n".to_owned(),
    };
    let frozen = Frozen {
        file,
        contracts: 1,
        listed: vec![
            listed("closed", Listing::LeftOut, 2),
            listed("apart", Listing::Widened, 5),
            listed("apart-too", Listing::Widened, 9),
        ],
        texts: vec![text.clone()],
    };
    let engine = InMemory::new().with_freezing(".", ".importlinter", Ok(frozen));

    let freezing = freeze(&engine, &Asked::here(), ".importlinter", AT)
        .ok()
        .unwrap();

    let value = freezing.frozen.value();
    assert_eq!(value["file"], ".importlinter");
    assert_eq!(value["contracts"], 1);
    assert_eq!(freezing.texts, [text]);
    let ids = |part: &str| -> Vec<String> {
        value[part][part]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["id"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(ids("left_out"), ["closed"]);
    assert_eq!(ids("widened"), ["apart", "apart-too"]);
    assert_eq!(ids("narrowed"), Vec::<String>::new());
}

/// A freezing refused is spelled by its reason.
///
/// Scenario: an engine that refuses the freezing of the folder because no configuration declares anything, because a file stands where the flat file is made, and as a check refuses two configurations and one that does not read.
///
/// Expected behavior:
/// - the reasons are `no_configuration`, `output_exists`, `two_configurations` and `invalid_configuration`, in that order;
/// - `no_configuration` names the folder as it was asked, and `output_exists` the file.
#[test]
fn a_freezing_refused_is_spelled_by_its_reason() {
    let refusals = [
        Unfrozen::NoConfiguration {
            folder: "/work/here".to_owned(),
        },
        Unfrozen::OutputExists {
            file: "setup.cfg".to_owned(),
        },
        Unfrozen::Unread(Unjudged::TwoConfigurations {
            folder: ".".to_owned(),
        }),
        Unfrozen::Unread(Unjudged::InvalidConfiguration {
            file: "ordy.toml".to_owned(),
            line: Some(2),
            why: Because::words("why"),
        }),
    ];

    let spelled = refusals.map(|refusal| {
        let engine = InMemory::new().with_freezing(".", "setup.cfg", Err(refusal));
        let refused = freeze(&engine, &Asked::here(), "setup.cfg", AT)
            .err()
            .unwrap();
        let details = refused.refusal.details().values();
        let details: Vec<String> = details.map(ToString::to_string).collect();
        (refused.refusal.reason().to_owned(), details)
    });

    let reasons: Vec<&str> = spelled.iter().map(|(reason, _)| reason.as_str()).collect();
    assert_eq!(
        reasons,
        [
            "no_configuration",
            "output_exists",
            "two_configurations",
            "invalid_configuration"
        ]
    );
    assert_eq!(spelled[0].1, [r#"".""#]);
    assert_eq!(spelled[1].1, [r#""setup.cfg""#]);
}

/// A freezing that would hold no contract is refused with what was left out and why, in the shape of `frozen.v0`'s `left_out`, the first ten at most.
///
/// Scenario: an engine that refuses the freezing since every rule is left out: one, listed widened too; thirty; one whose id and file are each of 129 characters; and none, as of a folder that declares an open unit alone.
///
/// Expected behavior:
/// - each refusal is `nothing_to_freeze`, naming the folder;
/// - of the first, `left_out` counts and names the rule left out, by its id, its place and why, and not what widens it;
/// - of the second, it names the first ten in their order, `count` being `10`, `total` `30` and `truncated` `true`;
/// - of the third, the id and the file are each their first 128 characters and `…`;
/// - of the fourth, it names nothing, `count` and `total` being `0`.
#[test]
fn a_freezing_that_leaves_every_rule_out_says_why_of_each() {
    let thirty = (1..=30).map(|line| listed(&format!("rule-{line}"), Listing::LeftOut, line));
    let mut long = listed(&"é".repeat(129), Listing::LeftOut, 5);
    long.place.file = "a".repeat(129);
    let cases = [
        vec![
            listed("apart", Listing::Widened, 5),
            listed("apart", Listing::LeftOut, 5),
        ],
        thirty.collect(),
        vec![long],
        Vec::new(),
    ];

    let said = cases.map(|listed| {
        let refusal = Unfrozen::NothingToFreeze {
            folder: ".".to_owned(),
            listed,
        };
        let engine = InMemory::new().with_freezing(".", "flat.ini", Err(refusal));
        let refused = freeze(&engine, &Asked::here(), "flat.ini", AT)
            .err()
            .unwrap();
        assert_eq!(refused.refusal.reason(), "nothing_to_freeze");
        Value::Object(refused.refusal.details().clone())
    });

    let item =
        |id: &str, file: &str, line| json!({ "id": id, "file": file, "line": line, "why": "Why." });
    let left_out = |total: usize, items: Vec<Value>| {
        let (count, truncated) = (items.len(), items.len() < total);
        let shown =
            json!({ "count": count, "total": total, "truncated": truncated, "left_out": items });
        json!({ "folder": ".", "left_out": shown })
    };
    let ten = (1..=10).map(|line| item(&format!("rule-{line}"), "ordy.toml", line));
    let (id, file) = (
        format!("{}…", "é".repeat(128)),
        format!("{}…", "a".repeat(128)),
    );
    let wanted = [
        left_out(1, vec![item("apart", "ordy.toml", 5)]),
        left_out(30, ten.collect()),
        left_out(1, vec![item(&id, &file, 5)]),
        left_out(0, Vec::new()),
    ];
    assert_eq!(said, wanted);
}
