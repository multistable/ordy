// SPDX-License-Identifier: MIT OR Apache-2.0
//! A record as read: every field, the fields a reader does not know, the version and the values of each set; `held.rs` holds what a record holds together.

use serde_json::{Value, json};

use super::example::{EXAMPLE, edited, example, planted};
use super::expected::{EDGES, FOUND, LINE, MODES, PART, STATES, TEXT, TEXTS, VERDICTS, field};
use super::schema::validator;
use crate::{Record, RecordError, Verdict};

/// A record with every field is read as the page states each.
///
/// Scenario: the example record of the page, which holds every field of a record, of a rule's record, of a finding's, of a span and of a hop, is read.
///
/// Expected behavior:
/// - the record is exactly the one that the example states: its producer, commit and base, its two rules with their modes and verdicts, and its one finding with every field.
#[test]
fn a_record_with_every_field_is_read_as_the_page_states_each() {
    let read = Record::read(EXAMPLE);

    assert_eq!(read, Ok(example()));
}

/// A record whose optional fields are absent is read, each of them as absent.
///
/// Scenario: the example record is read with no `base`, and so with no `owed`, no `unaccepted`, no `paid`, no counts in its rules' records and no `cause` in its finding; its finding with no `why`, no `fix` and an empty `chain`, and its state `new` as before.
///
/// Expected behavior:
/// - the record is the example's with no base, no owed or paid part, no `unaccepted` and no counts, and its finding has no cause, no why, no fix and no hop.
#[test]
fn a_record_whose_optional_fields_are_absent_is_read_with_each_absent() {
    let line = planted(|value| {
        let record = value.as_object_mut().unwrap();
        for key in ["base", "owed", "unaccepted", "paid"] {
            record.remove(key);
        }
        for rule in value["rules"]["rules"].as_array_mut().unwrap() {
            for key in ["new", "owed", "paid"] {
                rule.as_object_mut().unwrap().remove(key);
            }
        }
        let finding = value["findings"]["findings"][0].as_object_mut().unwrap();
        finding.remove("cause");
        finding.remove("why");
        finding.remove("fix");
        finding.insert("chain".to_owned(), json!([]));
    });
    let mut expected = example();
    expected.base = None;
    expected.owed = None;
    expected.unaccepted = None;
    expected.paid = None;
    for at in 0..2 {
        edited(&mut expected.rules, at, |rule| rule.counts = None);
    }
    edited(&mut expected.findings, 0, |finding| {
        finding.cause = None;
        finding.why = None;
        finding.fix = None;
        finding.chain = Vec::new();
    });

    let read = Record::read(&line);

    assert_eq!(read, Ok(expected));
}

/// A hop whose edge keeps no line is read with none, and so is the span of a breach whose hop there keeps none; the record is written back as it was and meets the committed schema.
///
/// Scenario: the example record is read with no `line` in its finding's one hop and none in the finding's span, and written back.
///
/// Expected behavior:
/// - the record is the example's with no line in that hop and none in that span;
/// - written back, it is the record read, and it meets the schema of a record.
#[test]
fn a_hop_and_a_span_that_keep_no_line_are_read_with_none_and_written_back() {
    let line = planted(|value| {
        for pointer in ["/findings/findings/0/chain/0", "/findings/findings/0/span"] {
            let object = value.pointer_mut(pointer).unwrap().as_object_mut().unwrap();
            object.remove("line");
        }
    });
    let mut expected = example();
    edited(&mut expected.findings, 0, |finding| {
        finding.chain[0].line = None;
        finding.span.line = None;
    });

    let read = Record::read(&line);

    assert_eq!(read, Ok(expected.clone()));
    let written = expected.value();
    assert_eq!(written, serde_json::from_str::<Value>(&line).unwrap());
    assert!(validator().is_valid(&written));
}

/// A reader ignores a field that it does not know, in every object of a record.
///
/// Scenario: the example record gains a field `planted` in the record itself, in the part of its rules, in a rule's record and its counts, in the part of its findings, in its finding, in the finding's span and in its hop, in its base, and in its owed and paid parts and a paid breach.
///
/// Expected behavior:
/// - the record read is exactly the example's.
#[test]
fn a_reader_ignores_a_field_that_it_does_not_know_in_every_object() {
    let line = planted(|value| {
        for pointer in [
            "",
            "/rules",
            "/rules/rules/0",
            "/rules/rules/0/new",
            "/findings",
            "/findings/findings/0",
            "/findings/findings/0/span",
            "/findings/findings/0/chain/0",
            "/base",
            "/owed",
            "/paid",
            "/paid/paid/0",
        ] {
            let object = value.pointer_mut(pointer).unwrap().as_object_mut().unwrap();
            object.insert("planted".to_owned(), json!({ "any": [1] }));
        }
    });

    let read = Record::read(&line);

    assert_eq!(read, Ok(example()));
}

/// A reader refuses a version that it does not know before any other field, and reads version 1 in its plain spelling alone.
///
/// Scenario: the example record is read with `format_version` given as `0`, the version before it, `2`, the text `"1"`, `-1`, `0.5`, `null` and `4294967297`, which is 1 once it is cut to 32 bits, and with none; then with `2` and no `producer`; then as it is, its version `1`; then with the version written into the line in each other spelling of the number 1: a fraction, `1.0`; an exponent in either case, `1e0` and `1E0`; `10e-1` and `0.1e1`; and `1.0000000000000000000001`, which the parser rounds to 1.
///
/// Expected behavior:
/// - each of the eight is refused as an unknown version, holding what the record gave: `0`, `2`, `"1"`, `-1`, `0.5`, `null`, `4294967297` and `nothing`;
/// - the record of version `2` with no producer is refused for its version, and not for the field;
/// - the record that writes `1` is read as the example;
/// - each of the six spellings that is not plain is refused as an unknown version, holding the number as the parser reads it, `1.0`.
#[test]
fn a_reader_refuses_a_version_that_it_does_not_know_before_any_other_field() {
    let given = |version: Option<Value>| {
        planted(|value| {
            let object = value.as_object_mut().unwrap();
            match version {
                Some(version) => object.insert("format_version".to_owned(), version),
                None => object.remove("format_version"),
            };
        })
    };
    let versions = [
        (Some(json!(0)), "0"),
        (Some(json!(2)), "2"),
        (Some(json!("1")), "\"1\""),
        (Some(json!(-1)), "-1"),
        (Some(json!(0.5)), "0.5"),
        (Some(Value::Null), "null"),
        (Some(json!(4_294_967_297_u64)), "4294967297"),
        (None, "nothing"),
    ];
    let unknown_and_bare = planted(|value| {
        let object = value.as_object_mut().unwrap();
        object.insert("format_version".to_owned(), json!(2));
        object.remove("producer");
    });
    let spelt = |spelling: &str| {
        EXAMPLE.replacen(
            "\"format_version\":1",
            &format!("\"format_version\":{spelling}"),
            1,
        )
    };
    let spellings = [
        "1.0",
        "1e0",
        "1E0",
        "10e-1",
        "0.1e1",
        "1.0000000000000000000001",
    ];

    for (version, shown) in versions {
        let read = Record::read(&given(version));
        assert_eq!(
            read,
            Err(RecordError::UnknownVersion(shown.to_owned())),
            "{shown}"
        );
    }
    assert_eq!(
        Record::read(&unknown_and_bare),
        Err(RecordError::UnknownVersion("2".to_owned()))
    );
    assert_eq!(Record::read(EXAMPLE), Ok(example()));
    for spelling in spellings {
        let read = Record::read(&spelt(spelling));
        assert_eq!(
            read,
            Err(RecordError::UnknownVersion("1.0".to_owned())),
            "{spelling}"
        );
    }
}

/// A record that nests 64 levels is read, and one that nests 65 is refused for its depth before its version is read.
///
/// Scenario: the example record gains a field that it does not know, a list nested 63 levels deep, so that the line nests 64 levels with its own object; then one nested a level deeper; then the deeper one with `format_version` 2.
///
/// Expected behavior:
/// - the record of 64 levels is read as the example;
/// - the record of 65 levels is refused for its depth, and so is the one of 65 levels whose version is 2.
#[test]
fn a_record_of_64_levels_is_read_and_one_of_65_is_refused_for_its_depth() {
    let nested = |levels: usize, version: u32| {
        let deep = format!("{}{}", "[".repeat(levels), "]".repeat(levels));
        EXAMPLE.replacen(
            "{\"format_version\":1",
            &format!("{{\"format_version\":{version},\"planted\":{deep}"),
            1,
        )
    };

    let (at, past, past_and_later) = (
        Record::read(&nested(63, 1)),
        Record::read(&nested(64, 1)),
        Record::read(&nested(64, 2)),
    );

    assert_eq!(at, Ok(example()));
    assert_eq!(past, Err(RecordError::TooDeep));
    assert_eq!(past_and_later, Err(RecordError::TooDeep));
}

/// Each field that is always present, by the place of its object in the example's line and its name, with the refusal of a record that lacks it.
const PRESENT: [(&str, &str, RecordError); 24] = [
    ("", "producer", field("producer", TEXT)),
    ("", "commit", field("commit", TEXT)),
    ("", "refuses", field("refuses", "`true` or `false`")),
    ("", "rules", field("rules", PART)),
    ("", "findings", field("findings", PART)),
    ("/rules", "rules", field("rules", PART)),
    ("/findings", "findings", field("findings", PART)),
    ("/rules/rules/0", "id", field("rules.id", TEXT)),
    ("/rules/rules/0", "mode", field("rules.mode", MODES)),
    (
        "/rules/rules/0",
        "verdict",
        field("rules.verdict", VERDICTS),
    ),
    ("/findings/findings/0", "code", field("findings.code", TEXT)),
    (
        "/findings/findings/0",
        "mode",
        field("findings.mode", MODES),
    ),
    (
        "/findings/findings/0",
        "verdict",
        field("findings.verdict", FOUND),
    ),
    (
        "/findings/findings/0",
        "state",
        field("findings.state", STATES),
    ),
    (
        "/findings/findings/0",
        "message",
        field("findings.message", TEXT),
    ),
    (
        "/findings/findings/0",
        "span",
        field("findings.span", "an object"),
    ),
    (
        "/findings/findings/0/span",
        "file",
        field("findings.span.file", TEXT),
    ),
    (
        "/findings/findings/0",
        "chain",
        field("findings.chain", "a list"),
    ),
    (
        "/findings/findings/0/chain/0",
        "file",
        field("findings.chain.file", TEXT),
    ),
    (
        "/findings/findings/0/chain/0",
        "imports",
        field("findings.chain.imports", TEXT),
    ),
    (
        "/findings/findings/0/chain/0",
        "edge",
        field("findings.chain.edge", EDGES),
    ),
    (
        "/findings/findings/0/chain/0",
        "when",
        field(
            "findings.chain.when",
            "`at import`, `later` or `for types only`",
        ),
    ),
    (
        "/findings/findings/0/chain/0",
        "mechanism",
        field("findings.chain.mechanism", TEXT),
    ),
    (
        "/findings/findings/0",
        "fingerprint",
        field("findings.fingerprint", TEXTS),
    ),
];

/// A field that is always present and is missing is refused by its path in the record.
///
/// Scenario: the members are each field that the page's tables give as always present, at every level, each removed in turn from the example record by its place.
///
/// Expected behavior:
/// - each of the 24 records is refused for the missing field, named by its path, with what the reader expected there.
#[test]
fn a_field_that_is_always_present_and_missing_is_refused_by_its_path() {
    for (place, key, refused) in PRESENT {
        let line = planted(|value| {
            value
                .pointer_mut(place)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(key);
        });
        assert_eq!(Record::read(&line), Err(refused), "{place}/{key}");
    }
}

/// A value outside those that the page lists for a field is refused.
///
/// Scenario: the example record is read with one value planted at a time: a rule's mode `loud` and verdict `maybe`, a finding's verdict `kept` and `not_judged`, its state `old`, its hop's edge `eager`, its hop's line and its span's each `0`, `-1`, `null` and the text `3`, `refuses` a text, an empty message, a fingerprint that holds a number, and one that holds an empty name.
///
/// Expected behavior:
/// - each of the eighteen is refused at its own field, with the values that the page lists there or the form it gives: a line that no edge keeps is absent, and none of the four is read as an absent one.
#[test]
fn a_value_outside_those_that_the_page_lists_for_a_field_is_refused() {
    let chain = ["/findings/findings/0/chain/0/line", "findings.chain.line"];
    let span = ["/findings/findings/0/span/line", "findings.span.line"];
    let lines = [chain, span].into_iter().flat_map(|[place, at]| {
        let wrong = [json!(0), json!(-1), Value::Null, json!("3")];
        wrong.map(|given| (place, given, field(at, LINE)))
    });
    let values = [
        (
            "/refuses",
            json!("yes"),
            field("refuses", "`true` or `false`"),
        ),
        (
            "/rules/rules/0/mode",
            json!("loud"),
            field("rules.mode", MODES),
        ),
        (
            "/rules/rules/0/verdict",
            json!("maybe"),
            field("rules.verdict", VERDICTS),
        ),
        (
            "/findings/findings/0/verdict",
            json!("kept"),
            field("findings.verdict", FOUND),
        ),
        (
            "/findings/findings/0/verdict",
            json!("not_judged"),
            field("findings.verdict", FOUND),
        ),
        (
            "/findings/findings/0/state",
            json!("old"),
            field("findings.state", STATES),
        ),
        (
            "/findings/findings/0/chain/0/edge",
            json!("eager"),
            field("findings.chain.edge", EDGES),
        ),
        (
            "/findings/findings/0/message",
            json!(""),
            field("findings.message", TEXT),
        ),
        (
            "/findings/findings/0/fingerprint",
            json!(["billing/ledger", 7]),
            field("findings.fingerprint", TEXTS),
        ),
        (
            "/findings/findings/0/fingerprint",
            json!(["billing/ledger", ""]),
            field("findings.fingerprint", TEXTS),
        ),
    ];

    let values: Vec<_> = values.into_iter().chain(lines).collect();
    assert_eq!(values.len(), 18);
    for (place, given, refused) in values {
        let line = planted(|value| *value.pointer_mut(place).unwrap() = given.clone());
        assert_eq!(Record::read(&line), Err(refused), "{place} = {given}");
    }
}

/// Two records that list the same rules and findings in two orders are read as one record.
///
/// Scenario: the example record gains a second finding of its broken rule, one that is possible, which the rule counts; the record is read with its rules and its findings as given, and again with each list reversed.
///
/// Expected behavior:
/// - both are read, and the two records are equal;
/// - the rules are in the order of their ids, and the findings in the order of their fingerprints under one code.
#[test]
fn two_orders_of_the_same_rules_and_findings_are_read_as_one_record() {
    let grown = |reversed: bool| {
        planted(|value| {
            let mut second = value["findings"]["findings"][0].clone();
            second["verdict"] = json!("possibly_broken");
            second["fingerprint"] = json!(["billing/ledger", "billing/audit.py"]);
            let found = &mut value["findings"];
            found["findings"].as_array_mut().unwrap().push(second);
            found["count"] = json!(2);
            found["total"] = json!(2);
            value["rules"]["rules"][0]["new"]["possible"] = json!(1);
            if reversed {
                for part in ["rules", "findings"] {
                    value[part][part].as_array_mut().unwrap().reverse();
                }
            }
        })
    };

    let (given, reversed) = (Record::read(&grown(false)), Record::read(&grown(true)));

    let given = given.unwrap();
    assert_eq!(Ok(given.clone()), reversed);
    let rules = given.rules.items().iter();
    let ids: Vec<&str> = rules.map(|rule| rule.id.as_str()).collect();
    assert_eq!(ids, ["billing/ledger-stays-pure", "billing/no-cycles"]);
    let fingerprints: Vec<(&str, Verdict)> = given
        .findings
        .items()
        .iter()
        .map(|finding| (finding.fingerprint[1].as_str(), finding.verdict))
        .collect();
    assert_eq!(
        fingerprints,
        [
            ("billing/audit.py", Verdict::PossiblyBroken),
            ("billing/client.py", Verdict::Broken)
        ]
    );
}

/// A line that is not JSON, or is JSON and no object, is refused as such.
///
/// Scenario: the reader is given `not json`, then `[1]`.
///
/// Expected behavior:
/// - the first is refused as not JSON, with the parser's words;
/// - the second is refused as no object.
#[test]
fn a_line_that_is_not_json_or_no_object_is_refused_as_such() {
    let (text, list) = (Record::read("not json"), Record::read("[1]"));

    assert!(matches!(text, Err(RecordError::NotJson(said)) if said.starts_with("expected ident")));
    assert_eq!(list, Err(RecordError::NotAnObject));
}
