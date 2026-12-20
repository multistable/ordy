// SPDX-License-Identifier: MIT OR Apache-2.0
//! A decision's record as a run writes it: the optional fields, `at_least`, `chain`, `paths` and `working`, written where the record holds them, read back the same, and valid against the committed schema.

use serde_json::Value;

use super::example::{base, recording};
use crate::{
    DECISION_SCHEMA, Decided, Decision, DecisionError, Edge, Hop, HopWord, Link, Tested, TestedBy,
    Unnarrowed, UnnarrowedBy,
};

/// Returns a test's record of `path`, owed by a recording through `chain`.
fn tested(path: &str, chain: Option<Vec<Link>>) -> Tested {
    Tested {
        path: path.to_owned(),
        by: TestedBy::Recorded,
        says: "It opens `shop/rates.yaml`.".to_owned(),
        chain,
    }
}

/// Returns a decision of `decided`, against `c1`, of a change that touches two paths.
fn decision(decided: Decided) -> Decision {
    Decision {
        producer: "ordy 0.1.0".to_owned(),
        base: base("c1"),
        commit: "c2".to_owned(),
        working: false,
        changed: vec!["shop/rates.py".to_owned(), "shop/rates.yaml".to_owned()],
        digests: None,
        recording: Some(recording()),
        suite: None,
        decided,
    }
}

/// A written record holds each optional field where the decision does, reads back as the same decision, and meets the schema.
///
/// Scenario: a narrowed decision whose test holds a chain of an edge of the graph and a use that a recording shows; and a decision that is everything, by `unread` about one path and by `ceiling`, with that test owed at least, and once with nothing owed at least.
///
/// Expected behavior:
/// - each line reads back as its decision, and meets the schema;
/// - the narrowed line holds the chain, its last hop with no `line` and no `when`; the everything line holds `paths` on `unread` alone, and `at_least`, which the last line leaves out.
#[test]
fn a_written_record_holds_its_optional_fields_and_reads_back_the_same() {
    let edge = Hop {
        file: "tests/test_rates.py".to_owned(),
        line: Some(2),
        imports: "shop/files.py".to_owned(),
        edge: Edge::Certain,
        when: HopWord::AtImport,
        mechanism: "import statement".to_owned(),
    };
    let used = Link::Recorded {
        file: "shop/files.py".to_owned(),
        imports: "shop/rates.yaml".to_owned(),
    };
    let chain = Some(vec![Link::Edge(edge), used]);
    let grounds = vec![
        Unnarrowed {
            by: UnnarrowedBy::Unread,
            says: "Nothing says which tests use `docs/notes.txt`.".to_owned(),
            paths: vec!["docs/notes.txt".to_owned()],
        },
        Unnarrowed {
            by: UnnarrowedBy::Ceiling,
            says: "Most tests are owed.".to_owned(),
            paths: Vec::new(),
        },
    ];
    let narrowed = decision(Decided::Narrowed(vec![tested(
        "tests/test_rates.py",
        chain.clone(),
    )]));
    let everything = decision(Decided::Everything {
        grounds: grounds.clone(),
        at_least: Some(vec![tested("tests/test_rates.py", chain)]),
    });
    let bare = decision(Decided::Everything {
        grounds,
        at_least: None,
    });
    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();

    let lines = [&narrowed, &everything, &bare].map(Decision::line);

    let values = lines
        .clone()
        .map(|line| serde_json::from_str::<Value>(&line).unwrap());
    let read = lines.clone().map(|line| Decision::read(&line));
    assert_eq!(read, [Ok(narrowed), Ok(everything), Ok(bare)]);
    assert!(values.iter().all(|value| validator.is_valid(value)));
    let last = &values[0]["tests"][0]["chain"][1];
    assert_eq!(
        (last.get("line"), last.get("when"), &last["mechanism"]),
        (None, None, &Value::from("recorded"))
    );
    let paths: Vec<Option<&Value>> = (0..2)
        .map(|at| values[1]["grounds"][at].get("paths"))
        .collect();
    assert_eq!(paths, [Some(&serde_json::json!(["docs/notes.txt"])), None]);
    assert_eq!(values[1]["at_least"][0]["path"], "tests/test_rates.py");
    assert_eq!(values[2].get("at_least"), None);
}

/// A hop that is not a recorded use holds `when`: the reader and the schema refuse one that holds none, and take a recorded use that holds neither `line` nor `when`.
///
/// Scenario: the narrowed decision of a test whose chain is an edge of the graph by an import statement, then a use that a recording shows, written; then the same line with the edge's `when` taken away, and with its `line` taken away too.
///
/// Expected behavior:
/// - the line as written is read, and meets the schema;
/// - each line whose edge holds no `when` is refused at `tests.chain.when`, with the three hop words, and does not meet the schema.
#[test]
fn a_hop_that_is_no_recorded_use_and_holds_no_hop_word_is_refused() {
    let edge = Hop {
        file: "tests/test_rates.py".to_owned(),
        line: Some(2),
        imports: "shop/files.py".to_owned(),
        edge: Edge::Certain,
        when: HopWord::AtImport,
        mechanism: "import statement".to_owned(),
    };
    let used = Link::Recorded {
        file: "shop/files.py".to_owned(),
        imports: "shop/rates.yaml".to_owned(),
    };
    let chain = Some(vec![Link::Edge(edge), used]);
    let narrowed = decision(Decided::Narrowed(vec![tested(
        "tests/test_rates.py",
        chain,
    )]));
    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let written: Value = serde_json::from_str(&narrowed.line()).unwrap();
    let without = |keys: &[&str]| {
        let mut value = written.clone();
        let hop = value["tests"][0]["chain"][0].as_object_mut().unwrap();
        for key in keys {
            hop.remove(*key);
        }
        value
    };

    let lines = [without(&["when"]), without(&["when", "line"])];

    assert_eq!(Decision::read(&written.to_string()), Ok(narrowed));
    assert!(validator.is_valid(&written));
    let refused = DecisionError::Field {
        field: "tests.chain.when",
        expected: "`at import`, `later` or `for types only`",
    };
    for line in &lines {
        assert_eq!(
            Decision::read(&line.to_string()),
            Err(refused.clone()),
            "{line}"
        );
        assert!(!validator.is_valid(line), "{line}");
    }
}

/// A use that a recording shows holds neither `line` nor `when`: the reader and the schema refuse one that holds either.
///
/// Scenario: the narrowed decision of a test whose chain is one use that a recording shows, written; then the same line with the use given `line` 3, and with it given `when` `later`.
///
/// Expected behavior:
/// - the line as written is read, and meets the schema;
/// - each other line is refused at `tests.chain`, and does not meet the schema.
#[test]
fn a_recorded_use_that_holds_a_line_or_a_hop_word_is_refused() {
    let used = Link::Recorded {
        file: "tests/test_rates.py".to_owned(),
        imports: "shop/rates.yaml".to_owned(),
    };
    let narrowed = decision(Decided::Narrowed(vec![tested(
        "tests/test_rates.py",
        Some(vec![used]),
    )]));
    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let written: Value = serde_json::from_str(&narrowed.line()).unwrap();
    let with = |key: &str, given: Value| {
        let mut value = written.clone();
        value["tests"][0]["chain"][0][key] = given;
        value
    };

    let lines = [
        with("line", Value::from(3)),
        with("when", Value::from("later")),
    ];

    assert_eq!(Decision::read(&written.to_string()), Ok(narrowed));
    assert!(validator.is_valid(&written));
    let refused = DecisionError::Field {
        field: "tests.chain",
        expected: "a use that a recording shows, with neither `line` nor `when`",
    };
    for line in &lines {
        assert_eq!(
            Decision::read(&line.to_string()),
            Err(refused.clone()),
            "{line}"
        );
        assert!(!validator.is_valid(line), "{line}");
    }
}

/// A decision of a head that is the working tree holds `working`, `true`, and one of a commit leaves it out, as a run's record does; each reads back the same, and the reader and the schema refuse a `working` that is not `true`.
///
/// Scenario: the decision of everything, made of the working tree, and of a commit, written; then the first line with its `working` given as `false`, and as the text `"yes"`.
///
/// Expected behavior:
/// - the first line holds `"working":true`, the second no `working`; each reads back the same and meets the schema;
/// - the last two are refused at `working`, which is `true` or absent, and neither meets the schema.
#[test]
fn a_decision_of_the_working_tree_says_so() {
    let grounds = vec![Unnarrowed {
        by: UnnarrowedBy::Unrecorded,
        says: "No recording was given.".to_owned(),
        paths: Vec::new(),
    }];
    let of_commit = decision(Decided::Everything {
        grounds,
        at_least: None,
    });
    let working = Decision {
        working: true,
        ..of_commit.clone()
    };
    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();

    let lines = [&working, &of_commit].map(Decision::line);

    let values = lines
        .clone()
        .map(|line| serde_json::from_str::<Value>(&line).unwrap());
    assert_eq!(
        (values[0].get("working"), values[1].get("working")),
        (Some(&Value::Bool(true)), None)
    );
    assert_eq!(
        lines.clone().map(|line| Decision::read(&line)),
        [Ok(working), Ok(of_commit)]
    );
    assert!(values.iter().all(|value| validator.is_valid(value)));
    let refused = DecisionError::Field {
        field: "working",
        expected: "`true`, or absent",
    };
    for given in [Value::Bool(false), Value::from("yes")] {
        let mut planted = values[0].clone();
        planted["working"] = given;
        assert_eq!(Decision::read(&planted.to_string()), Err(refused.clone()));
        assert!(!validator.is_valid(&planted), "{planted}");
    }
}
