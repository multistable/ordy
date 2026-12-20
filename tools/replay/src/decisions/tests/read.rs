// SPDX-License-Identifier: MIT OR Apache-2.0
//! The planted faults that are not a reader's: an oracle's file with no header or another one, a decision twice on either side, and a decision's record that `formats::Decision::read` refuses; each a failed comparer, exit `2`.

use serde_json::json;

use super::given::{changed, compared, oracle, records, store};

/// What standard error says of an oracle's file whose first line is no header of the version that the reader reads.
const REFUSED: &str = "error: `oracle.jsonl`, line 1: The first line is not the header of `oracle.decisions` at version 1, so the file is not a file of an oracle's decisions that this reader reads.";

/// An oracle's file with no first line of its format, or one of another version, is a failed comparer.
///
/// Scenario: the members are three runs: the oracle's file is the store with no first line; the first line names version 2; the oracle's file is empty.
///
/// Expected behavior:
/// - the first two print on standard error that the first line of `oracle.jsonl` is not the header of `oracle.decisions` at version 1;
/// - the empty file is refused at its line 1 as holding no line;
/// - each prints nothing on standard output and exits `2`.
#[test]
fn an_oracle_s_file_with_no_header_of_its_version_is_a_failed_comparer() {
    let runs = [
        (
            compared(&records(&store()), &records(&store()), None),
            REFUSED,
        ),
        (
            compared(
                &oracle(&store()).replacen("\"version\": 1", "\"version\": 2", 1),
                &records(&store()),
                None,
            ),
            REFUSED,
        ),
        (
            compared("", &records(&store()), None),
            "error: `oracle.jsonl`, line 1: The file holds no line, and so no header.",
        ),
    ];

    for (ran, line) in runs {
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (0, vec![line.to_owned()], 2),
            "{line}"
        );
    }
}

/// An oracle's file of version 0 is refused at its first line, whatever its lines hold, and never at a later one.
///
/// Scenario: the oracle's file is whole as version 0 had it: a first line that names version 0 and counts 5 lines; the store's decisions, each of `format_version` `0`, its `base` the text of its first commit and its `recording` a text; and a line of a decision not made whose `base` is the text `b5`. The records are the store.
///
/// Expected behavior:
/// - standard error holds one line, which refuses line 1 of `oracle.jsonl` as no header of `oracle.decisions` at version 1, and names no later line;
/// - nothing is printed on standard output, and the exit is `2`.
#[test]
fn an_oracle_s_file_of_version_0_is_refused_at_its_first_line() {
    let mut old: Vec<_> = store()
        .into_iter()
        .map(|mut decision| {
            decision["format_version"] = json!(0);
            decision["base"] = decision["base"]["commits"][0].take();
            if let Some(recording) = decision.get_mut("recording") {
                *recording = recording["name"].take();
            }
            decision
        })
        .collect();
    old.push(json!({"base": "b5", "commit": "c5", "failed": "The run stopped."}));
    let file = oracle(&old).replacen("\"version\": 1", "\"version\": 0", 1);

    let ran = compared(&file, &records(&store()), None);

    assert_eq!(
        (ran.out, ran.err, ran.exit),
        (Vec::new(), vec![REFUSED.to_owned()], 2)
    );
}

/// A side that decides one change twice gives no outcome.
///
/// Scenario: the members are two runs: the records hold `b2 c2` a second time, after the store; the oracle's file, counting 5 lines, does too.
///
/// Expected behavior:
/// - each is refused at the second line of `b2 c2`, line 5 of the records and line 6 of the oracle's file, which a side answers once;
/// - each prints nothing on standard output and exits `2`.
#[test]
fn a_side_that_decides_one_change_twice_gives_no_outcome() {
    let mut twice = store();
    twice.push(store()[1].clone());
    let runs = [
        (
            compared(&oracle(&store()), &records(&twice), None),
            "error: `records.jsonl`, line 5: The decision of the base `b2` and the commit `c2` has a second line, and a side answers one change once.",
        ),
        (
            compared(&oracle(&twice), &records(&store()), None),
            "error: `oracle.jsonl`, line 6: The decision of the base `b2` and the commit `c2` has a second line, and a side answers one change once.",
        ),
    ];

    for (ran, line) in runs {
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (0, vec![line.to_owned()], 2),
            "{line}"
        );
    }
}

/// A decision's record that the reader of the format refuses is a failed comparer, at its line and in the reader's words.
///
/// Scenario: the members are eight records' files, each the store with one fault planted in one decision: `b2 c2` of version 0; `b2 c2` decided `partial`; its first test with no `by`; `b1 c1`'s reason by `full`; `b2 c2`'s first test given twice; its first test's path `a/../b.py`; `b1 c1` with `tests` beside its reasons; `b1 c1` with no reason.
///
/// Expected behavior:
/// - each prints nothing on standard output, and on standard error the one line beside it in the body, which names `records.jsonl`, the decision's line and the reader's refusal;
/// - each exits `2`.
#[test]
fn a_record_that_the_reader_refuses_is_a_failed_comparer() {
    let line = |number: usize, said: &str| format!("error: `records.jsonl`, line {number}: {said}");
    let held = |name: &str, expected: &str| {
        format!(
            "The decision's record does not hold statement 9.4 of `docs/spec/record.md` at `{name}`, where {expected}. Give the reader a record that holds together."
        )
    };
    let field = |field: &str, expected: &str| {
        format!(
            "The decision's record's `{field}` is not {expected}. Give the reader a decision's record of version 1."
        )
    };
    let everything = "a decision `everything` has `grounds`, one at least, and no `tests`";
    let runs = [
        (
            changed(1, |decision| decision["format_version"] = json!(0)),
            line(
                2,
                "The decision's record states `format_version` 0, and this reader reads version 1. Read the record with a reader of its own version.",
            ),
        ),
        (
            changed(1, |decision| decision["decision"] = json!("partial")),
            line(2, &field("decision", "`narrowed` or `everything`")),
        ),
        (
            changed(1, |decision| {
                decision["tests"][0].as_object_mut().unwrap().remove("by");
            }),
            line(
                2,
                &field(
                    "tests.by",
                    "`changed`, `reached`, `recorded`, `unrecorded` or `stage`",
                ),
            ),
        ),
        (
            changed(0, |decision| decision["grounds"][0]["by"] = json!("full")),
            line(
                1,
                &field(
                    "grounds.by",
                    "`input`, `unparsed`, `unread`, `recorded`, `stage`, `ceiling`, `unrecorded` or `asked`",
                ),
            ),
        ),
        (
            changed(1, |decision| {
                let first = decision["tests"][0].clone();
                decision["tests"].as_array_mut().unwrap().push(first);
            }),
            line(2, &held("tests/test_a.py", "no two tests have one path")),
        ),
        (
            changed(1, |decision| {
                decision["tests"][0]["path"] = json!("a/../b.py");
            }),
            line(2, &held("a/../b.py", "each test's path names a file")),
        ),
        (
            changed(0, |decision| decision["tests"] = json!([])),
            line(1, &held("everything", everything)),
        ),
        (
            changed(0, |decision| decision["grounds"] = json!([])),
            line(1, &held("everything", everything)),
        ),
    ];

    for (planted, refused) in runs {
        let ran = compared(&oracle(&store()), &records(&planted), None);
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (0, vec![refused.clone()], 2),
            "{refused}"
        );
    }
}
