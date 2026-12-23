// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a record says of declared rules: a rule and its finding with where they are declared, the findings of the declarations, a default rule declined, and each fault of them refused (sections 2 to 4 and 6.9 of `docs/spec/record.md`).

use serde_json::{Value, json};

use super::example::{edited, example, planted};
use super::schema::validator;
use crate::{
    Configuration, DeclarationFinding, LocalFile, MATCHES_NOTHING, NOT_EXHAUSTIVE, OUTSIDE,
    OVERRIDDEN, Place, Record, RecordError, Related, SAME_NAME, Shown, UNIMPORTABLE, UNITS_NEST,
    UNUSED,
};

/// Returns the place at `line` of `ordy.toml`.
fn place(line: u64) -> Place {
    Place {
        file: "ordy.toml".to_owned(),
        line,
    }
}

/// Returns the example record, whose first rule a configuration declares at line 3, holding its possible breaches too, and whose second it declares at line 9, with one path that matches nothing; the configuration declines a default rule.
fn declared() -> Record {
    let mut record = example();
    record.configuration = Some(Configuration {
        file: "ordy.toml".to_owned(),
        table: None,
        declined: vec!["ordy/no-missing-import".to_owned()],
    });
    edited(&mut record.rules, 0, |rule| {
        rule.declared = Some(place(3));
        rule.holds_possible = true;
    });
    edited(&mut record.findings, 0, |found| {
        found.declared = Some(place(3));
    });
    edited(&mut record.rules, 1, |rule| rule.declared = Some(place(9)));
    record.declarations = vec![DeclarationFinding {
        code: "billing/no-cycles".to_owned(),
        says: MATCHES_NOTHING.to_owned(),
        name: Some("//billing/gone".to_owned()),
        declared: place(9),
        message: "The path `//billing/gone` names no file.".to_owned(),
        fix: "Take it out.".to_owned(),
        refuses: true,
        related: Vec::new(),
    }];
    record
}

/// A record of declared rules is written with where each is declared, read back as the same record, and meets the committed schema; one with none writes no field of them.
///
/// Scenario: the record of two declared rules, one of which holds its possible breaches, with a finding of the declarations and a default rule declined, is written and read back; and the example record, of rules that no file declares, is written.
///
/// Expected behavior:
/// - the first is read back as it was, and meets `record.v1`;
/// - its first rule says `possible` and `declared`, its finding `declared`, its configuration `declined`, and its `declarations` its one finding, under `findings`, with its eight fields, `name` the path that matches nothing;
/// - the second holds no `declarations`, no `possible` and no `declared`.
#[test]
fn a_record_of_declared_rules_says_where_each_is_declared_and_is_read_back() {
    let record = declared();

    let written = record.value();
    let read = Record::read(&written.to_string());
    let plain = example().value();

    assert_eq!(read, Ok(record));
    assert!(validator().is_valid(&written));
    let at = |line: u64| json!({ "file": "ordy.toml", "line": line });
    assert_eq!(written["rules"]["rules"][0]["possible"], json!("hold"));
    assert_eq!(written["rules"]["rules"][0]["declared"], at(3));
    assert_eq!(written["findings"]["findings"][0]["declared"], at(3));
    assert_eq!(
        written["configuration"]["declined"],
        json!(["ordy/no-missing-import"])
    );
    assert_eq!(
        written["declarations"],
        json!({ "findings": [{
            "code": "billing/no-cycles",
            "says": "matches_nothing",
            "name": "//billing/gone",
            "file": "ordy.toml",
            "line": 9,
            "message": "The path `//billing/gone` names no file.",
            "fix": "Take it out.",
            "refuses": true,
        }] })
    );
    assert!(plain.get("declarations").is_none());
    for key in ["possible", "declared"] {
        assert!(plain["rules"]["rules"][0].get(key).is_none(), "{key}");
        assert!(plain["findings"]["findings"][0].get(key).is_none(), "{key}");
    }
}

/// Each field of a declared rule that holds another value than the page gives it refuses the record at that field.
///
/// Scenario: the record of two declared rules is planted with one fault at a time: a `possible` that says `report`; a rule's `declared` that is a text, and one at line 0; a finding's with no file; an empty `declined`; an empty `declarations.findings`; and a finding of the declarations with no `code`, no `says`, an empty `name`, no `line`, no `message`, no `fix`, and a `refuses` that is a text.
///
/// Expected behavior:
/// - each is refused at its field, named by its path, with what the reader expected there.
#[test]
fn each_fault_of_a_declared_rule_is_refused_at_its_field() {
    let plant = |pointer: &str, value: Option<Value>| {
        let mut record = declared().value();
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        let parent = record.pointer_mut(parent).unwrap().as_object_mut().unwrap();
        match value {
            Some(value) => drop(parent.insert(key.to_owned(), value)),
            None => drop(parent.remove(key)),
        }
        match Record::read(&record.to_string()) {
            Err(RecordError::Field { field, .. }) => field,
            other => panic!("{pointer}: {other:?}"),
        }
    };

    let refused = [
        plant("/rules/rules/0/possible", Some(json!("report"))),
        plant("/rules/rules/0/declared", Some(json!("ordy.toml:3"))),
        plant(
            "/rules/rules/0/declared",
            Some(json!({ "file": "ordy.toml", "line": 0 })),
        ),
        plant("/findings/findings/0/declared/file", None),
        plant("/configuration/declined", Some(json!([]))),
        plant("/declarations/findings", Some(json!([]))),
        plant("/declarations/findings/0/code", None),
        plant("/declarations/findings/0/says", None),
        plant("/declarations/findings/0/name", Some(json!(""))),
        plant("/declarations/findings/0/line", None),
        plant("/declarations/findings/0/message", None),
        plant("/declarations/findings/0/fix", None),
        plant("/declarations/findings/0/refuses", Some(json!("true"))),
    ];

    assert_eq!(
        refused,
        [
            "rules.possible",
            "rules.declared",
            "rules.declared",
            "findings.declared",
            "configuration.declined",
            "declarations.findings",
            "declarations.findings.code",
            "declarations.findings.says",
            "declarations.findings.name",
            "declarations.findings",
            "declarations.findings.message",
            "declarations.findings.fix",
            "declarations.findings.refuses",
        ]
    );
}

/// What a record says of declared rules holds together (6.9): only a held rule holds its possible breaches, a finding is declared where its rule is, and a finding of the declarations names a rule at its place.
///
/// Scenario: the record of two declared rules is planted with one fault at a time: its second rule, in `report`, says `possible`; its finding is declared at another line than its rule, and nowhere; its finding of the declarations names no rule, then stands above its rule's line, in another file, and, as a `matches_nothing`, a `units_nest`, a `not_exhaustive`, a `same_name` and an `unimportable`, below its rule's line. And the example record, whose rule no file declares, has its finding declared. Last, the record's `rules` counts a third rule that it does not name, of which its finding of the declarations is; with every rule named, the finding's code is a match, `//shop/*`; and the finding, an `unused`, an `overridden` or a later word, stands at line 12, below its rule's line 9.
///
/// Expected behavior:
/// - each is refused for 6.9, naming the rule;
/// - an `unused` or an `overridden` below its rule's line, at the line of the entry that it is about, is read, and so is a word that the reader does not know;
/// - the record whose `rules` counts a rule that it does not name is read, since that rule is declared where its findings say;
/// - so is the record whose finding of the declarations is of a `[[units]]`, its code the table's match, `//shop/*`, which no rule's id can be, though `rules` names every rule.
#[test]
fn a_record_whose_declared_rules_do_not_hold_together_is_refused() {
    let unheld = |record: &Record| match Record::read(&record.value().to_string()) {
        Err(RecordError::Unheld { statement, name }) => (statement, name),
        other => panic!("{other:?}"),
    };
    let faulty = |fault: fn(&mut Record)| {
        let mut record = declared();
        fault(&mut record);
        unheld(&record)
    };

    let refused = [
        faulty(|record| edited(&mut record.rules, 1, |rule| rule.holds_possible = true)),
        faulty(|record| {
            edited(&mut record.findings, 0, |found| {
                found.declared = Some(place(4));
            });
        }),
        faulty(|record| edited(&mut record.findings, 0, |found| found.declared = None)),
        faulty(|record| "gone".clone_into(&mut record.declarations[0].code)),
        faulty(|record| record.declarations[0].declared = place(2)),
        faulty(|record| "other.toml".clone_into(&mut record.declarations[0].declared.file)),
        faulty(|record| record.declarations[0].declared = place(12)),
        faulty(|record| below_as(record, UNITS_NEST)),
        faulty(|record| below_as(record, NOT_EXHAUSTIVE)),
        faulty(|record| below_as(record, SAME_NAME)),
        faulty(|record| below_as(record, UNIMPORTABLE)),
    ];
    let undeclared = planted(|value| {
        value["findings"]["findings"][0]["declared"] = json!({ "file": "ordy.toml", "line": 3 });
    });
    let mut unnamed = declared();
    "billing/unnamed".clone_into(&mut unnamed.declarations[0].code);
    unnamed.rules = Shown::naming(3, unnamed.rules.items().to_vec());
    let mut of_units = declared();
    "//shop/*".clone_into(&mut of_units.declarations[0].code);
    let mut below = declared();
    below_as(&mut below, UNUSED);
    let mut overridden = declared();
    below_as(&mut overridden, OVERRIDDEN);
    let mut unknown = declared();
    below_as(&mut unknown, "a_later_word");

    let named = |name: &str| ("6.9", name.to_owned());
    assert_eq!(
        refused,
        [
            named("billing/no-cycles"),
            named("billing/ledger-stays-pure"),
            named("billing/ledger-stays-pure"),
            named("gone"),
            named("billing/no-cycles"),
            named("billing/no-cycles"),
            named("billing/no-cycles"),
            named("billing/no-cycles"),
            named("billing/no-cycles"),
            named("billing/no-cycles"),
            named("billing/no-cycles"),
        ]
    );
    assert_eq!(
        Record::read(&undeclared),
        Err(RecordError::Unheld {
            statement: "6.9",
            name: "billing/ledger-stays-pure".to_owned(),
        })
    );
    assert_eq!(Record::read(&unnamed.value().to_string()), Ok(unnamed));
    assert_eq!(Record::read(&of_units.value().to_string()), Ok(of_units));
    assert_eq!(Record::read(&below.value().to_string()), Ok(below));
    assert_eq!(
        Record::read(&overridden.value().to_string()),
        Ok(overridden)
    );
    assert_eq!(Record::read(&unknown.value().to_string()), Ok(unknown));
}

/// Makes the first finding of the declarations of `record` say `says`, at
/// line 12, below its rule's line 9.
fn below_as(record: &mut Record, says: &str) {
    if let Some(found) = record.declarations.first_mut() {
        found.declared = place(12);
        says.clone_into(&mut found.says);
    }
}

/// Returns the record of declared rules with local files: `billing/ordy.toml`, of the units `billing` and `billing/domain`, with one rule and two grants, and `shop/ordy.toml` of no unit; its findings of the declarations an `overridden` of `billing/no-cycles`, declared at line 9 of `ordy.toml`, standing at line 2 of `billing/ordy.toml` and relating `billing/ledger-stays-pure` at line 3 of `ordy.toml`, and an `outside` of the folder `//billing` there.
fn with_local_files() -> Record {
    let mut record = declared();
    record.local_files = vec![
        LocalFile {
            file: "billing/ordy.toml".to_owned(),
            units: vec!["billing".to_owned(), "billing/domain".to_owned()],
            rules: vec!["billing/no-gift".to_owned()],
            grants: 2,
        },
        LocalFile {
            file: "shop/ordy.toml".to_owned(),
            units: Vec::new(),
            rules: Vec::new(),
            grants: 1,
        },
    ];
    let local = Place {
        file: "billing/ordy.toml".to_owned(),
        line: 2,
    };
    if let Some(found) = record.declarations.first_mut() {
        found.declared = local.clone();
        OVERRIDDEN.clone_into(&mut found.says);
        found.related = vec![Related {
            code: "billing/ledger-stays-pure".to_owned(),
            declared: place(3),
            message:
                "The rule `billing/ledger-stays-pure` forbids every pair that the grant takes."
                    .to_owned(),
        }];
    }
    record.declarations.insert(
        0,
        DeclarationFinding {
            code: "//billing".to_owned(),
            says: OUTSIDE.to_owned(),
            name: Some("//sales/api".to_owned()),
            declared: local.clone(),
            message: "`//sales/api` names no file of `billing`.".to_owned(),
            fix: "Take it out.".to_owned(),
            refuses: true,
            related: Vec::new(),
        },
    );
    record
}

/// A record that names local files in `declarations.files` is written and read back, and meets the committed schema; a finding of an entry of a rule may stand in a file that `declarations.files` names, and a place that a finding relates in that file or the configuration's, and in no other.
///
/// Scenario: the record of declared rules names, in `declarations.files`, the local file `billing/ordy.toml` of the units `billing` and `billing/domain`, with one rule and two grants, and `shop/ordy.toml` of no unit; its findings of the declarations are an `overridden` of `billing/no-cycles`, declared at line 9 of `ordy.toml`, standing at line 2 of `billing/ordy.toml` and relating the rule `billing/ledger-stays-pure` at line 3 of `ordy.toml`, and an `outside` of the folder `//billing` there. The same record is then read with no local files, with the related rule placed at `elsewhere.toml`, with the related rule placed in the local file, and with the finding, then the related rule, placed at `sales/ordy.toml`, an `ordy.toml` that `declarations.files` does not name.
///
/// Expected behavior:
/// - the first is read back as it was, and meets `record.v1`; so is the one whose related rule stands in the local file;
/// - with no local files it is refused for 6.9, naming `billing/no-cycles`, and with the related rule elsewhere, naming `billing/ledger-stays-pure`;
/// - at `sales/ordy.toml`, the finding is refused naming `billing/no-cycles`, and the related rule naming `billing/ledger-stays-pure`.
#[test]
fn a_record_of_local_files_is_read_back_and_places_a_finding_in_a_file_that_it_names() {
    let record = with_local_files();
    let mut alone = record.clone();
    alone.local_files.clear();
    let relate = |file: &str| {
        let mut moved = record.clone();
        if let Some(related) = moved
            .declarations
            .get_mut(1)
            .and_then(|found| found.related.first_mut())
        {
            file.clone_into(&mut related.declared.file);
        }
        moved
    };
    let (elsewhere, beside) = (relate("elsewhere.toml"), relate("billing/ordy.toml"));
    let unlisted = relate("sales/ordy.toml");
    let mut standing = record.clone();
    if let Some(found) = standing.declarations.get_mut(1) {
        "sales/ordy.toml".clone_into(&mut found.declared.file);
    }

    assert_eq!(
        Record::read(&record.value().to_string()),
        Ok(record.clone())
    );
    assert!(validator().is_valid(&record.value()));
    assert_eq!(
        Record::read(&beside.value().to_string()),
        Ok(beside.clone())
    );
    let unheld = |name: &str| {
        Err(RecordError::Unheld {
            statement: "6.9",
            name: name.to_owned(),
        })
    };
    assert_eq!(
        Record::read(&alone.value().to_string()),
        unheld("billing/no-cycles")
    );
    assert_eq!(
        Record::read(&elsewhere.value().to_string()),
        unheld("billing/ledger-stays-pure")
    );
    assert_eq!(
        Record::read(&standing.value().to_string()),
        unheld("billing/no-cycles")
    );
    assert_eq!(
        Record::read(&unlisted.value().to_string()),
        unheld("billing/ledger-stays-pure")
    );
}

/// Each fault of a record's `declarations` is refused at its field, and fails the committed schema.
///
/// Scenario: the record of `with_local_files` is read with `declarations` given as an empty object, then as an object of a key that it does not hold alone, its `files` as an empty list, an item of it with no `grants` or with an empty unit, and an empty `related`.
///
/// Expected behavior:
/// - each is refused at its field, named by its path;
/// - each fails `record.v1`.
#[test]
fn each_fault_of_the_declarations_is_refused_at_its_field() {
    let record = with_local_files();
    let faulty = |at: &str, part: Value| {
        let mut value = record.value();
        match at {
            "declarations" => value["declarations"] = part,
            "related" => value["declarations"]["findings"][1]["related"] = part,
            _ => value["declarations"]["files"] = part,
        }
        (
            Record::read(&value.to_string()),
            validator().is_valid(&value),
        )
    };

    for (at, part, field) in [
        ("declarations", json!({}), "declarations"),
        ("declarations", json!({ "later": [1] }), "declarations"),
        ("files", json!([]), "declarations.files"),
        (
            "files",
            json!([{ "file": "billing/ordy.toml" }]),
            "declarations.files",
        ),
        (
            "files",
            json!([{ "file": "billing/ordy.toml", "units": [""], "grants": 0 }]),
            "declarations.files",
        ),
        ("related", json!([]), "declarations.findings.related"),
    ] {
        let (refused, valid) = faulty(at, part.clone());
        assert!(
            matches!(&refused, Err(RecordError::Field { field: said, .. }) if *said == field),
            "{part}: {refused:?}"
        );
        assert!(!valid, "{part}");
    }
}
