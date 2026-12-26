// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answers of the questions as a reader sees them: each field present where section 2 or 3 of `docs/spec/questions.md` says, a list of members cut at 100 and counting its certain ones, though its schema holds it to no number, and every answer valid against its committed schema.

use serde_json::{Value, json};

use crate::{
    CHAIN_SCHEMA, Chain, Edge, Hop, HopWord, LISTED, Member, Members, Revision, SET_SCHEMA,
    Selection, Unresolved, Witness,
};

/// Returns whether `value` meets the committed schema `schema`.
fn valid(schema: &str, value: &Value) -> bool {
    let schema: Value = serde_json::from_str(schema).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(value)
}

/// Returns a hop from `file` to `imports`, certain and at import by an import statement, on `line`.
fn hop(file: &str, imports: &str, line: Option<u64>) -> Hop {
    Hop {
        file: file.to_owned(),
        line,
        imports: imports.to_owned(),
        edge: Edge::Certain,
        when: HopWord::AtImport,
        mechanism: "import statement".to_owned(),
    }
}

/// Returns the result of `why` from `//a.py` to `//c.py`, with the witness `witness` and `avoiding` as its set avoided.
fn chain(witness: Option<Witness>, avoiding: Option<&str>) -> Chain {
    Chain {
        producer: "ordy 0.1.0".to_owned(),
        revision: Revision::Working,
        from: "//a.py".to_owned(),
        to: "//c.py".to_owned(),
        when: "mentioned".to_owned(),
        avoiding: avoiding.map(str::to_owned),
        witness,
        unresolved: None,
    }
}

/// A result of `why` holds `avoiding`, `witness`, `weakest` and a hop's `line` exactly where they are given, and meets its schema each way.
///
/// Scenario: the result of `why` with a witness of two hops, the second into a package with no line, and a set avoided; with a witness of no hop, its start in the second set; and with no witness, no set avoided and 7 unresolved calls in 1 file left unchecked.
///
/// Expected behavior:
/// - the first holds `avoiding`, and a `witness` that is possible, its weakest hop word `later`, from `a.py` to `ext:httpx`, its first hop on line 3 and its second with no `line`;
/// - the second holds a `witness` of no hop and no `weakest`;
/// - the third holds neither `avoiding` nor `witness`, and its `unresolved`;
/// - each of the three meets the committed schema of `why`'s result.
#[test]
fn a_result_of_why_holds_each_part_where_it_is_given() {
    let mut later = hop("b.py", "ext:httpx", None);
    later.when = HopWord::Later;
    later.edge = Edge::Possible;
    let two = chain(
        Some(Witness {
            certainty: Edge::Possible,
            weakest: Some(HopWord::Later),
            start: "a.py".to_owned(),
            end: "ext:httpx".to_owned(),
            hops: vec![hop("a.py", "b.py", Some(3)), later],
        }),
        Some("//d.py"),
    );
    let none = chain(
        Some(Witness {
            certainty: Edge::Certain,
            weakest: None,
            start: "c.py".to_owned(),
            end: "c.py".to_owned(),
            hops: Vec::new(),
        }),
        None,
    );
    let mut missing = chain(None, None);
    missing.unresolved = Some(Unresolved { calls: 7, files: 1 });

    let (two, none, missing) = (two.value(), none.value(), missing.value());

    assert_eq!(two["avoiding"], json!("//d.py"));
    assert_eq!(
        two["witness"],
        json!({
            "certainty": "possible",
            "weakest": "later",
            "start": "a.py",
            "end": "ext:httpx",
            "hops": [
                { "file": "a.py", "line": 3, "imports": "b.py", "edge": "certain", "when": "at import", "mechanism": "import statement" },
                { "file": "b.py", "imports": "ext:httpx", "edge": "possible", "when": "later", "mechanism": "import statement" }
            ]
        })
    );
    assert_eq!(
        none["witness"],
        json!({ "certainty": "certain", "start": "c.py", "end": "c.py", "hops": [] })
    );
    assert_eq!(
        (missing.get("avoiding"), missing.get("witness")),
        (None, None)
    );
    assert_eq!(missing["unresolved"], json!({ "calls": 7, "files": 1 }));
    for value in [&two, &none, &missing] {
        assert!(valid(CHAIN_SCHEMA, value), "{value}");
    }
}

/// An answer of a question asked at a revision says the commit that it read, by its id, and one asked of the files as they stand says `working`; each meets its schema.
///
/// Scenario: the result of `why` with no witness, and that of `reach` of one file, each written as read at the commit `0123…4567` and as read of the files as they stand.
///
/// Expected behavior:
/// - each `revision` read at the commit is `fixed`, with the commit's id, and each other `working`;
/// - each of the four meets the committed schema of its result.
#[test]
fn an_answer_at_a_revision_says_its_commit_by_its_id() {
    let id = "0123456789abcdef0123456789abcdef01234567";
    let fixed = || Revision::Fixed { id: id.to_owned() };
    let set = |revision| Selection {
        producer: "ordy 0.1.0".to_owned(),
        revision,
        selector: "reach(//a.py)".to_owned(),
        when: "mentioned".to_owned(),
        files: Members::of(vec![Member {
            name: "a.py".to_owned(),
            certainty: Edge::Certain,
        }]),
        packages: Members::of(Vec::new()),
        unresolved: None,
    };
    let chains = [
        Chain {
            revision: fixed(),
            ..chain(None, None)
        }
        .value(),
        chain(None, None).value(),
    ];
    let sets = [set(fixed()).value(), set(Revision::Working).value()];

    let said = [&chains[0], &chains[1], &sets[0], &sets[1]].map(|value| value["revision"].clone());

    let (at, standing) = (json!({ "fixed": { "id": id } }), json!({ "working": {} }));
    assert_eq!(said, [at.clone(), standing.clone(), at, standing]);
    for value in &chains {
        assert!(valid(CHAIN_SCHEMA, value), "{value}");
    }
    for value in &sets {
        assert!(valid(SET_SCHEMA, value), "{value}");
    }
}

/// A list of members names its first 100 in the order of their names, each once, and counts every member and every certain one.
///
/// Scenario: a set of 150 files, given from the last name to the first, every third certain and one of them given twice; and a set of no package.
///
/// Expected behavior:
/// - its files count 100, total 150, certain 50, and are truncated;
/// - the members named are the first 100 by name, `f000.py` first and `f099.py` last, `f000.py` certain and `f001.py` possible;
/// - its packages count 0, total 0, certain 0, are not truncated and name none;
/// - the result meets the committed schema of `reach`'s and `dependents`' result.
#[test]
fn a_list_of_members_names_its_first_hundred_and_counts_every_certain_one() {
    let mut files: Vec<Member> = (0..150)
        .rev()
        .map(|at| Member {
            name: format!("f{at:03}.py"),
            certainty: if at % 3 == 0 {
                Edge::Certain
            } else {
                Edge::Possible
            },
        })
        .collect();
    files.push(Member {
        name: "f000.py".to_owned(),
        certainty: Edge::Certain,
    });
    let selection = Selection {
        producer: "ordy 0.1.0".to_owned(),
        revision: Revision::Working,
        selector: "reach(//a.py)".to_owned(),
        when: "mentioned".to_owned(),
        files: Members::of(files),
        packages: Members::of(Vec::new()),
        unresolved: None,
    };

    let value = selection.value();

    let listed = &value["files"];
    assert_eq!(
        (
            &listed["count"],
            &listed["total"],
            &listed["certain"],
            &listed["truncated"]
        ),
        (&json!(LISTED), &json!(150), &json!(50), &json!(true))
    );
    let named = listed["members"].as_array().unwrap();
    assert_eq!(named.len(), LISTED);
    assert_eq!(
        named[0],
        json!({ "path": "f000.py", "certainty": "certain" })
    );
    assert_eq!(
        named[1],
        json!({ "path": "f001.py", "certainty": "possible" })
    );
    assert_eq!(named[LISTED - 1]["path"], json!("f099.py"));
    assert_eq!(
        value["packages"],
        json!({ "count": 0, "total": 0, "certain": 0, "truncated": false, "members": [] })
    );
    assert!(valid(SET_SCHEMA, &value));
}

/// The schema of a set holds its lists to no number: how many members a list names is its producer's choice.
///
/// Scenario: a result of `reach` whose `files` name all of their 150 members, as a producer that cuts no list would write it.
///
/// Expected behavior:
/// - it meets the committed schema of `reach`'s and `dependents`' result, though this program would name 100 of them.
#[test]
fn the_schema_of_a_set_holds_its_lists_to_no_number() {
    let mut value = Selection {
        producer: "ordy 0.1.0".to_owned(),
        revision: Revision::Working,
        selector: "reach(//a.py)".to_owned(),
        when: "mentioned".to_owned(),
        files: Members::of(Vec::new()),
        packages: Members::of(Vec::new()),
        unresolved: None,
    }
    .value();
    let named: Vec<Value> = (0..150)
        .map(|at| json!({ "path": format!("f{at:03}.py"), "certainty": "certain" }))
        .collect();
    value["files"] = json!({
        "count": 150, "total": 150, "certain": 150, "truncated": false, "members": named,
    });

    let met = valid(SET_SCHEMA, &value);

    assert!(met);
}

/// Each committed schema refuses an answer that lacks what it always holds or gives a certainty of neither kind.
///
/// Scenario: a result of `why` with no `to`, and one whose witness is `likely`; a result of `reach` with no `packages`, one whose member is `likely`, and one whose unresolved calls are `-1`.
///
/// Expected behavior:
/// - none of the five meets its schema.
#[test]
fn each_schema_refuses_an_answer_that_lacks_a_part_or_misnames_a_certainty() {
    let whole = chain(
        Some(Witness {
            certainty: Edge::Certain,
            weakest: None,
            start: "c.py".to_owned(),
            end: "c.py".to_owned(),
            hops: Vec::new(),
        }),
        None,
    )
    .value();
    let set = Selection {
        producer: "ordy 0.1.0".to_owned(),
        revision: Revision::Working,
        selector: "reach(//a.py)".to_owned(),
        when: "mentioned".to_owned(),
        files: Members::of(vec![Member {
            name: "a.py".to_owned(),
            certainty: Edge::Certain,
        }]),
        packages: Members::of(Vec::new()),
        unresolved: None,
    }
    .value();
    let planted = |value: &Value, plant: &dyn Fn(&mut Value)| {
        let mut value = value.clone();
        plant(&mut value);
        value
    };

    let refused = [
        (
            CHAIN_SCHEMA,
            planted(&whole, &|value| {
                value.as_object_mut().unwrap().remove("to");
            }),
        ),
        (
            CHAIN_SCHEMA,
            planted(&whole, &|value| {
                value["witness"]["certainty"] = json!("likely");
            }),
        ),
        (
            SET_SCHEMA,
            planted(&set, &|value| {
                value.as_object_mut().unwrap().remove("packages");
            }),
        ),
        (
            SET_SCHEMA,
            planted(&set, &|value| {
                value["files"]["members"][0]["certainty"] = json!("likely");
            }),
        ),
        (
            SET_SCHEMA,
            planted(&set, &|value| {
                value["unresolved"] = json!({ "calls": -1, "files": 0 });
            }),
        ),
    ];

    for (schema, value) in refused {
        assert!(!valid(schema, &value), "{value}");
    }
}
