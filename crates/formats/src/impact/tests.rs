// SPDX-License-Identifier: MIT OR Apache-2.0
//! The result of `impact` as a reader sees it: each field present where section 3 of `docs/spec/impact.md` says, each list cut at 20 and counted whole, and every result valid against its committed schema.

use serde_json::{Value, json};

use super::{
    Ground, GroundBy, IMPACT_SCHEMA, Impact, Link, Pull, Reachable, ReachableBy, RecordingRead,
    Suite,
};
use crate::{Base, BaseFrom, Edge, Hop, HopWord, SHOWN, Shown};

mod widened;

/// Returns whether `value` meets the committed schema of the result.
fn valid(value: &Value) -> bool {
    let schema: Value = serde_json::from_str(IMPACT_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(value)
}

/// Returns the test at `path`, which reaches `shop/rates.py` by one possible hop, with `chain` as its chain.
fn reached(path: &str, chain: Option<Vec<Hop>>) -> Reachable {
    Reachable {
        path: path.to_owned(),
        by: ReachableBy::Reached {
            certainty: Edge::Possible,
            end: "shop/rates.py".to_owned(),
            length: 1,
            chain: chain.map(|hops| hops.into_iter().map(Link::Edge).collect()),
        },
        says: "It may reach it.".to_owned(),
    }
}

/// Returns a result whose grounds are `grounds`, whose tests are `tests` and whose cause is `shop/rates.py`.
fn result(grounds: Vec<Ground>, tests: Vec<Reachable>) -> Impact {
    let owed = u64::try_from(tests.len()).unwrap();
    Impact {
        producer: "ordy 0.1.0".to_owned(),
        commit: "c2".to_owned(),
        working: true,
        base: Base {
            asked: "origin/main".to_owned(),
            from: BaseFrom::Default,
            commits: vec!["c1".to_owned()],
            shallow: false,
        },
        recording: None,
        untouched: false,
        grounds,
        suite: Suite {
            total: 40,
            owed,
            certain: 0,
        },
        first: Shown::of(Vec::new()),
        tests: Shown::of(tests),
        widened: None,
        causes: Shown::of(vec![Pull {
            end: "shop/rates.py".to_owned(),
            tests: owed,
        }]),
        untested: Shown::of(vec!["shop/alone.py".to_owned()]),
    }
}

/// Returns the ground of no recording.
fn unrecorded() -> Ground {
    Ground {
        by: GroundBy::Unrecorded,
        says: "No recording.".to_owned(),
        fix: "Run every test.".to_owned(),
    }
}

/// A result holds a test's `certainty`, `end` and `length` where a chain joins it, its `chain` where it was asked about, and a ground's `paths` where it is about files, each absent otherwise.
///
/// Scenario: a result with the ground of no recording and that of one file not read whole, whose tests are one that the change touches, one reached, and one reached with its chain of one hop that keeps no line.
///
/// Expected behavior:
/// - the first ground holds `by`, `says` and `fix` alone, and the second `paths` too, counted;
/// - the first test holds `path`, `by` and `says` alone; the second its certainty, its end and its length, and no `chain`; the third its chain, whose hop holds no `line`;
/// - the decision is `everything`, and the result meets the committed schema.
#[test]
fn a_result_holds_each_part_where_it_is_given() {
    let hop = Hop {
        file: "tests/test_c.py".to_owned(),
        line: None,
        imports: "shop/rates.py".to_owned(),
        edge: Edge::Possible,
        when: HopWord::Later,
        mechanism: "import statement".to_owned(),
    };
    let unparsed = Ground {
        by: GroundBy::Unparsed(Shown::of(vec!["shop/broken.py".to_owned()])),
        says: "One is not read whole.".to_owned(),
        fix: "Mend it.".to_owned(),
    };
    let tests = vec![
        Reachable {
            path: "tests/test_a.py".to_owned(),
            by: ReachableBy::Changed,
            says: "The change touches it.".to_owned(),
        },
        reached("tests/test_b.py", None),
        reached("tests/test_c.py", Some(vec![hop])),
    ];

    let value = result(vec![unrecorded(), unparsed], tests).value();

    assert_eq!(
        value["grounds"],
        json!([
            { "by": "unrecorded", "says": "No recording.", "fix": "Run every test." },
            {
                "by": "unparsed",
                "says": "One is not read whole.",
                "fix": "Mend it.",
                "paths": { "count": 1, "total": 1, "truncated": false, "paths": ["shop/broken.py"] }
            }
        ])
    );
    assert_eq!(
        value["tests"]["tests"],
        json!([
            { "path": "tests/test_a.py", "by": "changed", "says": "The change touches it." },
            {
                "path": "tests/test_b.py",
                "by": "reached",
                "certainty": "possible",
                "end": "shop/rates.py",
                "length": 1,
                "says": "It may reach it."
            },
            {
                "path": "tests/test_c.py",
                "by": "reached",
                "certainty": "possible",
                "end": "shop/rates.py",
                "length": 1,
                "chain": [{
                    "file": "tests/test_c.py",
                    "imports": "shop/rates.py",
                    "edge": "possible",
                    "when": "later",
                    "mechanism": "import statement"
                }],
                "says": "It may reach it."
            }
        ])
    );
    assert_eq!(value["decision"], "everything");
    assert!(valid(&value), "{value}");
}

/// A list of a result names its first 20 and counts them all, and the suite counts every test owed.
///
/// Scenario: a result of 30 tests reached.
///
/// Expected behavior:
/// - `tests` counts 20, totals 30, says that it is truncated and names the first 20;
/// - `suite.owed` is 30, and the one cause pulls 30;
/// - the result meets the committed schema.
#[test]
fn a_list_names_its_first_twenty_and_the_suite_counts_every_test() {
    let tests: Vec<Reachable> = (0..30)
        .map(|at| reached(&format!("tests/test_{at:02}.py"), None))
        .collect();

    let value = result(vec![unrecorded()], tests).value();

    let listed = &value["tests"];
    assert_eq!(
        (&listed["count"], &listed["total"], &listed["truncated"]),
        (&json!(SHOWN), &json!(30), &json!(true))
    );
    assert_eq!(listed["tests"].as_array().unwrap().len(), SHOWN);
    assert_eq!(listed["tests"][19]["path"], "tests/test_19.py");
    assert_eq!(
        value["suite"],
        json!({ "total": 40, "owed": 30, "certain": 0 })
    );
    assert_eq!(value["causes"]["causes"][0]["tests"], 30);
    assert!(valid(&value), "{value}");
}

/// The committed schema refuses a result with no ground, with a decision or a word that this version never gives, with a list that does not say whether it is cut, and with a recording named alone.
///
/// Scenario: a valid result, and five made of it: one whose grounds are none, one whose decision is `narrowed`, one whose test is owed by `kept`, a word that no version gives, one whose list of tests holds no `truncated`, and one whose `recording` is the text `r7`.
///
/// Expected behavior:
/// - the first meets the schema, and none of the five does.
#[test]
fn the_schema_refuses_a_result_that_this_version_never_gives() {
    let whole = result(vec![unrecorded()], vec![reached("tests/test_b.py", None)]).value();
    let planted = |plant: &dyn Fn(&mut Value)| {
        let mut value = whole.clone();
        plant(&mut value);
        value
    };

    let groundless = planted(&|value| value["grounds"] = json!([]));
    let narrowed = planted(&|value| value["decision"] = json!("narrowed"));
    let staged = planted(&|value| value["tests"]["tests"][0]["by"] = json!("kept"));
    let uncut = planted(&|value| {
        if let Some(tests) = value["tests"].as_object_mut() {
            tests.remove("truncated");
        }
    });
    let named = planted(&|value| value["recording"] = json!("r7"));

    assert!(valid(&whole), "{whole}");
    for value in [groundless, narrowed, staged, uncut, named] {
        assert!(!valid(&value), "{value}");
    }
}

/// A test that a chain joins holds its `certainty`, its `end` and its `length`, as the writer always writes them: the schema refuses one that lacks any of them, and takes a test that no chain joins with none, as the writer writes it.
///
/// Scenario: a valid result whose one test is reached, and the same test owed by `recorded`; each with its `certainty`, its `end` or its `length` left out; then the test owed by `changed`, by `unrecorded` and by `stage`, each with all three left out.
///
/// Expected behavior:
/// - the reached test and the recorded one meet the schema, and none of the six that lack a field does;
/// - the test owed by `changed`, by `unrecorded` and by `stage` with none of the three meets it.
#[test]
fn a_test_that_a_chain_joins_is_refused_without_its_certainty_its_end_or_its_length() {
    let whole = result(vec![unrecorded()], vec![reached("tests/test_b.py", None)]).value();
    let planted = |by: &str, gone: &[&str]| {
        let mut value = whole.clone();
        value["tests"]["tests"][0]["by"] = json!(by);
        if let Some(test) = value["tests"]["tests"][0].as_object_mut() {
            for field in gone {
                test.remove(*field);
            }
        }
        value
    };

    for by in ["reached", "recorded"] {
        let kept = planted(by, &[]);
        assert!(valid(&kept), "{kept}");
        for field in ["certainty", "end", "length"] {
            let lacking = planted(by, &[field]);
            assert!(!valid(&lacking), "{lacking}");
        }
    }
    for by in ["changed", "unrecorded", "stage"] {
        let bare = planted(by, &["certainty", "end", "length"]);
        assert!(valid(&bare), "{bare}");
    }
}

/// A result of the working tree holds `working`, `true`, and one of a commit leaves it out, as a run's record does; the schema refuses a `working` that is `false`, as version 0 wrote it.
///
/// Scenario: a result made of the working tree, and the same made of a commit; then the second given `working` `false`.
///
/// Expected behavior:
/// - the first holds `"working":true`, the second no `working`, each at version 1, and each meets the committed schema;
/// - the last does not meet it.
#[test]
fn a_result_holds_working_only_where_its_head_is_the_working_tree() {
    let of_tree = result(vec![unrecorded()], vec![reached("tests/test_b.py", None)]);
    let of_commit = Impact {
        working: false,
        ..of_tree.clone()
    };

    let (tree, commit) = (of_tree.value(), of_commit.value());

    assert_eq!(
        (tree.get("working"), commit.get("working")),
        (Some(&json!(true)), None)
    );
    assert_eq!(
        (&tree["format_version"], &commit["format_version"]),
        (&json!(1), &json!(1))
    );
    assert!(valid(&tree) && valid(&commit), "{tree} {commit}");
    let mut planted = commit;
    planted["working"] = json!(false);
    assert!(!valid(&planted), "{planted}");
}

/// A reader holds no list to a number and reads a hop with no `when`, which a hop that no text gives will be: the schema takes both, and still refuses a hop with no mechanism.
///
/// Scenario: a valid result whose one test holds its chain of one hop, and three made of it: one whose list of tests names 21, counted 21; one whose hop holds no `when`; and one whose hop holds no `mechanism`.
///
/// Expected behavior:
/// - the result, the one that names 21 and the one whose hop holds no `when` meet the schema;
/// - the one whose hop holds no `mechanism` does not.
#[test]
fn a_reader_takes_a_list_of_any_length_and_a_hop_with_no_hop_word() {
    let hop = Hop {
        file: "tests/test_b.py".to_owned(),
        line: Some(1),
        imports: "shop/rates.py".to_owned(),
        edge: Edge::Possible,
        when: HopWord::AtImport,
        mechanism: "string".to_owned(),
    };
    let whole = result(
        vec![unrecorded()],
        vec![reached("tests/test_b.py", Some(vec![hop]))],
    )
    .value();
    let planted = |plant: &dyn Fn(&mut Value)| {
        let mut value = whole.clone();
        plant(&mut value);
        value
    };

    let many = planted(&|value| {
        let test = value["tests"]["tests"][0].clone();
        let named = SHOWN + 1;
        value["tests"] = json!({ "count": named, "total": named, "truncated": false, "tests": vec![test; named] });
    });
    let wordless = planted(&|value| {
        if let Some(hop) = value["tests"]["tests"][0]["chain"][0].as_object_mut() {
            hop.remove("when");
        }
    });
    let unknown = planted(&|value| {
        if let Some(hop) = value["tests"]["tests"][0]["chain"][0].as_object_mut() {
            hop.remove("mechanism");
        }
    });

    for value in [&whole, &many, &wordless] {
        assert!(valid(value), "{value}");
    }
    assert!(!valid(&unknown), "{unknown}");
}

/// A result holds a ground where its decision is `everything` and need hold none otherwise, and a cause need not be a file: a reader of this version takes a decision that a later one adds with no ground, as an `enum` that grows, and a cause with no `end`.
///
/// Scenario: a valid result, and three made of it: one whose grounds are none; one whose decision is `narrowed`, as a later version may write, with no ground; and one whose cause holds no `end`. The first two are read against the committed schema with `narrowed` added to its decisions.
///
/// Expected behavior:
/// - against that schema, the one whose grounds are none, its decision `everything`, is refused, and the narrowed one with no ground is taken;
/// - the one whose cause holds no `end` meets the committed schema.
#[test]
fn a_ground_is_owed_where_the_decision_is_everything_and_a_cause_need_be_no_file() {
    let whole = result(vec![unrecorded()], vec![reached("tests/test_b.py", None)]).value();
    let planted = |plant: &dyn Fn(&mut Value)| {
        let mut value = whole.clone();
        plant(&mut value);
        value
    };
    let mut grown: Value = serde_json::from_str(IMPACT_SCHEMA).unwrap();
    if let Some(Value::Array(words)) = grown.pointer_mut("/properties/decision/enum") {
        words.push(json!("narrowed"));
    }
    let later = jsonschema::validator_for(&grown).unwrap();

    let groundless = planted(&|value| value["grounds"] = json!([]));
    let narrowed = planted(&|value| {
        value["decision"] = json!("narrowed");
        value["grounds"] = json!([]);
    });
    let fileless = planted(&|value| {
        if let Some(cause) = value["causes"]["causes"][0].as_object_mut() {
            cause.remove("end");
        }
    });

    assert!(!later.is_valid(&groundless), "{groundless}");
    assert!(later.is_valid(&narrowed), "{narrowed}");
    assert!(valid(&fileless), "{fileless}");
}

/// A narrowed result holds no ground and names its recording, its commit and its unmodelled loads, and a test that a recording owes shows its use as a hop with no line and no hop word; a result that is everything holds each ground's word, those about paths with their paths.
///
/// Scenario: a result with no ground, its recording `r7` of `c7` with three unmodelled loads, and one test by `recorded` whose chain is an edge of the graph and then a use that the recording shows; and one with a ground of each of the six words, the four about paths each with one path, and a test owed at least.
///
/// Expected behavior:
/// - the first says `narrowed`, holds `recording` as an object of the three and an empty `grounds`, and its last hop is `recorded`, certain, with no `line` and no `when`; it meets the schema;
/// - the second says `everything`, its grounds in their order, each about paths with its path; it meets the schema, and does not once its decision is `narrowed`.
#[test]
fn a_narrowed_result_names_its_recording_and_a_recorded_hop_holds_no_line_or_hop_word() {
    let edge = Hop {
        file: "tests/test_rates.py".to_owned(),
        line: Some(3),
        imports: "shop/files.py".to_owned(),
        edge: Edge::Certain,
        when: HopWord::AtImport,
        mechanism: "import statement".to_owned(),
    };
    let used = Link::Recorded {
        file: "shop/files.py".to_owned(),
        imports: "shop/rates.yaml".to_owned(),
    };
    let test = Reachable {
        path: "tests/test_rates.py".to_owned(),
        by: ReachableBy::Recorded {
            certainty: Edge::Certain,
            end: "shop/rates.yaml".to_owned(),
            length: 2,
            chain: Some(vec![Link::Edge(edge), used]),
        },
        says: "It opens it.".to_owned(),
    };
    let (name, commit) = ("r7".to_owned(), "c7".to_owned());
    let recording = Some(RecordingRead {
        name,
        commit,
        unmodelled: Some(3),
    });
    let narrowed = Impact {
        recording,
        ..result(Vec::new(), vec![test])
    };
    let one = || Shown::of(vec!["a.txt".to_owned()]);
    let words = [
        GroundBy::Input(one()),
        GroundBy::Unparsed(one()),
        GroundBy::Unread(one()),
        GroundBy::Recorded(one()),
        GroundBy::Ceiling,
        GroundBy::Unrecorded,
    ];
    let grounds = words.map(|by| Ground {
        by,
        says: "A ground.".to_owned(),
        fix: "Mend it.".to_owned(),
    });
    let everything = result(grounds.to_vec(), vec![reached("tests/test_a.py", None)]).value();

    let value = narrowed.value();
    let hop = &value["tests"]["tests"][0]["chain"][1];
    let read = json!({"name": "r7", "commit": "c7", "unmodelled": 3});
    assert_eq!(
        (&value["decision"], &value["recording"], &value["grounds"]),
        (&json!("narrowed"), &read, &json!([]))
    );
    assert_eq!(
        hop,
        &json!({"file": "shop/files.py", "imports": "shop/rates.yaml", "edge": "certain", "mechanism": "recorded"})
    );
    assert_eq!(value["tests"]["tests"][0]["by"], "recorded");
    assert!(valid(&value));
    let grounds = everything["grounds"].as_array().unwrap();
    let said: Vec<&Value> = grounds.iter().map(|ground| &ground["by"]).collect();
    assert_eq!(
        said,
        [
            "input",
            "unparsed",
            "unread",
            "recorded",
            "ceiling",
            "unrecorded"
        ]
    );
    assert_eq!(everything["grounds"][2]["paths"]["paths"], json!(["a.txt"]));
    assert_eq!(everything["decision"], "everything");
    assert!(valid(&everything));
    let mut wrong = everything;
    wrong["decision"] = json!("narrowed");
    assert!(!valid(&wrong));
}

/// A recording that explains nothing is named with no count, and a test that the recording does not name is owed by `unrecorded`, with no chain.
///
/// Scenario: a result of everything by no recording, which names the stale recording `r7` of `c7`, and owes `tests/test_new.py` because `r7` does not name it.
///
/// Expected behavior:
/// - `recording` holds the name and the commit alone;
/// - the test holds `path`, `by`, `unrecorded`, and `says` alone;
/// - the result meets the committed schema.
#[test]
fn a_recording_that_explains_nothing_has_no_count_and_an_unnamed_test_is_unrecorded() {
    let test = Reachable {
        path: "tests/test_new.py".to_owned(),
        by: ReachableBy::Unrecorded,
        says: "The recording read does not name it.".to_owned(),
    };
    let recording = Some(RecordingRead {
        name: "r7".to_owned(),
        commit: "c7".to_owned(),
        unmodelled: None,
    });
    let stale = Impact {
        recording,
        ..result(vec![unrecorded()], vec![test])
    };

    let value = stale.value();

    assert_eq!(value["recording"], json!({"name": "r7", "commit": "c7"}));
    assert_eq!(
        value["tests"]["tests"][0],
        json!({"path": "tests/test_new.py", "by": "unrecorded", "says": "The recording read does not name it."})
    );
    assert!(valid(&value));
}
