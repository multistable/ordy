// SPDX-License-Identifier: MIT OR Apache-2.0
//! A configuration read by hand: the rule that each key declares, what a key left out says, and each fault at its line (sections 3 and 5 of `docs/spec/documents.md`, section 12 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use super::{Entry, Fault, Mode, Table, Value, Wrong, judged, read};
use crate::graph::{Followed, IMPORT_STATEMENT, Kind, Point};
use crate::rules::{Forbids, Form, Grain, Plain, Subject, Universe};
use crate::selector::Selector;

/// Returns the table at `line` whose entries are `entries`, each on the line after the last.
fn table(line: u32, entries: &[(&str, Value)]) -> Table {
    let entries = entries.iter().zip(line + 1..);
    Table {
        line,
        entries: entries
            .map(|((key, value), line)| Entry {
                key: (*key).to_owned(),
                line,
                value: value.clone(),
            })
            .collect(),
    }
}

/// Returns the configuration that declares `rules`, each the name of its table and the table.
fn declaring(rules: &[(&str, Table)]) -> Table {
    let of = |name: &str| {
        let items = rules.iter().filter(|(of, _)| *of == name);
        let items = items.map(|(_, table)| (table.line, Value::Table(table.clone())));
        Value::List(items.collect())
    };
    let mut document = table(1, &[("forbid", of("forbid")), ("acyclic", of("acyclic"))]);
    document
        .entries
        .retain(|entry| entry.value != Value::List(Vec::new()));
    document
}

/// Returns the forbid `one` at line 10, from `a.py` to `b.py`, with `entries` beside, the first on line 14.
fn forbid(entries: &[(&str, Value)]) -> Table {
    let held = [
        ("id", Value::text("one")),
        ("from", Value::text("a.py")),
        ("to", Value::text("b.py")),
    ];
    table(10, &[held.as_slice(), entries].concat())
}

/// A rule that states its sets alone judges what its source files load, counts every mechanism, and is held; each other key says what its name says.
///
/// Scenario: a configuration declares a forbid with its id and its two sets; the same with `direct`; the same with every key; and an acyclic rule whose members are a list, with `universe`.
///
/// Expected behavior:
/// - the first reaches, up to `loaded`, by every mechanism, over the source files, held, with neither why nor fix;
/// - the second names, up to `mentioned`;
/// - the third avoids, counts up to `at-import` and import statements alone, judges the tests too, holds its possible breaches, and says its why and its fix;
/// - the fourth's members are the union of its two sets, over the universe that it names.
#[test]
fn each_key_of_a_rule_says_what_it_is_named_for_and_one_left_out_says_the_default() {
    let one = |text: &str| Value::List(vec![(0, Value::text(text))]);
    let full = [
        ("avoiding", Value::text("c.py")),
        ("when", Value::text("at-import")),
        ("mechanisms", one(IMPORT_STATEMENT)),
        ("tests", Value::Boolean(true)),
        ("mode", Value::text("hold")),
        ("possible", Value::text("hold")),
        ("why", Value::text("It is so.")),
        ("fix", Value::text("Do this.")),
    ];
    let pair = Value::List(vec![(0, Value::text("a.py")), (0, Value::text("b.py"))]);
    let acyclic = [
        ("id", Value::text("two")),
        ("members", pair),
        ("universe", Value::text("kind:test")),
    ];
    let only = |table: (&'static str, Table)| {
        let read = read(&declaring(&[table])).unwrap();
        read.rules.into_iter().next().unwrap()
    };

    let plain = only(("forbid", forbid(&[])));
    let direct = only(("forbid", forbid(&[("direct", Value::Boolean(true))])));
    let full = only(("forbid", forbid(&full)));
    let acyclic = only(("acyclic", table(10, &acyclic)));

    let files = |set| Subject {
        set,
        grain: Grain::Files,
    };
    let form = |forbids, avoiding| Form::Forbid {
        subject: files(Selector::paths(&["a.py"])),
        to: Selector::paths(&["b.py"]),
        forbids,
        avoiding,
        granted: Vec::new(),
    };
    assert_eq!(plain.rule.form, form(Forbids::Reaching, None));
    assert_eq!(plain.rule.followed, Followed::naming(Point::Loaded, &[]));
    assert_eq!(
        (plain.rule.universe, plain.mode, plain.line),
        (Universe::Sources, Mode::Hold, Some(10))
    );
    assert_eq!((plain.why, plain.fix), (None, None));
    assert_eq!(direct.rule.form, form(Forbids::Naming, None));
    assert_eq!(direct.rule.followed.up_to, Point::Mentioned);
    let avoided = Some(Selector::paths(&["c.py"]));
    assert_eq!(full.rule.form, form(Forbids::Reaching, avoided));
    assert_eq!(
        full.rule.followed,
        Followed::naming(Point::AtImport, &[IMPORT_STATEMENT])
    );
    assert_eq!(
        (full.rule.universe, full.mode),
        (Universe::WithTests, Mode::HoldPossible)
    );
    assert_eq!(
        (full.why.as_deref(), full.fix.as_deref()),
        (Some("It is so."), Some("Do this."))
    );
    let members = Selector::union(Selector::paths(&["a.py"]), Selector::paths(&["b.py"]));
    let subject = files(members);
    assert_eq!(
        acyclic.rule.form,
        Form::Acyclic {
            subject,
            avoiding: None
        }
    );
    assert_eq!(
        acyclic.rule.universe,
        Universe::Named(Plain::Kind(Kind::Test))
    );
}

/// A check judges the defaults that a configuration does not decline, and then its rules in the order of their lines, whichever table each is in.
///
/// Scenario: a configuration declines the cycle rule and declares an acyclic rule at line 20 and a forbid at line 10.
///
/// Expected behavior:
/// - the rules judged are the missing rule, the forbid, and the acyclic rule.
#[test]
fn a_check_judges_the_defaults_not_declined_and_then_the_rules_by_their_lines() {
    let acyclic = [("id", Value::text("two")), ("members", Value::text("a.py"))];
    let mut document = declaring(&[("acyclic", table(20, &acyclic)), ("forbid", forbid(&[]))]);
    document.entries.push(Entry {
        key: "decline".to_owned(),
        line: 2,
        value: Value::List(vec![(2, Value::text("ordy/no-cycle-at-import"))]),
    });

    let rules = judged(&read(&document).unwrap());

    let ids: Vec<&str> = rules.iter().map(|rule| rule.rule.id.as_str()).collect();
    assert_eq!(ids, ["ordy/no-missing-import", "one", "two"]);
}

/// Each fault of section 5 is found at its line, and every fault of a text is found at once.
///
/// Scenario: a forbid at line 10 is given, one at a time, an entry of line 14, and sometimes a second of line 15, that the page refuses; then a forbid with two faults; and then two forbids of one id.
///
/// Expected behavior:
/// - each is refused with the one fault that its row names, at the line of the key, or of the value in a list;
/// - the one with two faults is refused with both;
/// - the second of the two forbids of one id is refused at its id's line.
#[test]
fn each_fault_of_a_configuration_is_found_at_its_line() {
    let text = Value::text;
    let faults = |entries: &[(&str, Value)]| {
        let found = read(&declaring(&[("forbid", forbid(entries))])).unwrap_err();
        let found: Vec<(u32, Wrong)> = found
            .into_iter()
            .map(|fault| (fault.line, fault.wrong))
            .collect();
        found
    };
    let list = |line, item| Value::List(vec![(line, item)]);
    let rows = [
        (vec![("form", text("x"))], (14, Wrong::UnknownKey)),
        (vec![("direct", text("true"))], (14, Wrong::Shape)),
        (
            vec![("mechanisms", list(19, Value::Whole(1)))],
            (19, Wrong::Shape),
        ),
        (vec![("avoiding", text("a.py |"))], (14, Wrong::Selector)),
        (
            vec![("avoiding", list(17, text("(")))],
            (17, Wrong::Selector),
        ),
        (
            vec![("avoiding", Value::List(Vec::new()))],
            (14, Wrong::Empty),
        ),
        (vec![("why", text(""))], (14, Wrong::Empty)),
        (
            vec![("universe", text("reach(a.py)"))],
            (14, Wrong::Universe),
        ),
        (vec![("universe", text("ext:httpx"))], (14, Wrong::Universe)),
        (
            vec![("tests", Value::Boolean(false)), ("universe", text("a.py"))],
            (15, Wrong::TwoUniverses),
        ),
        (vec![("when", text("later"))], (14, Wrong::Unknown)),
        (
            vec![("mechanisms", list(18, text("magic")))],
            (18, Wrong::Unknown),
        ),
        (
            vec![("mode", text("report")), ("possible", text("hold"))],
            (15, Wrong::PossibleUnderReport),
        ),
    ];

    for (entries, fault) in rows {
        assert_eq!(faults(&entries), [fault], "{entries:?}");
    }
    assert_eq!(
        faults(&[("form", text("x")), ("tests", text("no"))]),
        [(14, Wrong::UnknownKey), (15, Wrong::Shape)]
    );
    let of = |document: &Table| read(document).unwrap_err();
    let lacking = declaring(&[("forbid", table(10, &[("id", text("layers"))]))]);
    let at = |line, wrong| Fault { line, wrong };
    assert_eq!(
        of(&lacking),
        BTreeSet::from([at(10, Wrong::Lacks), at(11, Wrong::Reserved)])
    );
    let mut twice = forbid(&[]);
    twice.line = 30;
    let twice = declaring(&[("forbid", forbid(&[])), ("forbid", twice)]);
    assert_eq!(of(&twice), BTreeSet::from([at(11, Wrong::SameId)]));
    for id in ["", "-a", "a/b", "A", "a_b"] {
        let named = table(
            10,
            &[
                ("id", text(id)),
                ("from", text("a.py")),
                ("to", text("b.py")),
            ],
        );
        let found = of(&declaring(&[("forbid", named)]));
        assert_eq!(found, BTreeSet::from([at(11, Wrong::Id)]), "{id}");
    }
}

/// A configuration of version 0 is read as one of version 1, and so is one that states no version; another version is refused.
///
/// Scenario: a forbid is declared beside no `format_version`, and beside each of 0, 1, 2 and -1, at line 2.
///
/// Expected behavior:
/// - the first three declare the same, the forbid's rule;
/// - the last two are each refused at line 2 for the version.
#[test]
fn version_0_and_no_version_are_read_as_version_1_and_another_is_refused() {
    let of = |version: Option<i64>| {
        let mut document = declaring(&[("forbid", forbid(&[]))]);
        document.entries.extend(version.map(|version| Entry {
            key: "format_version".to_owned(),
            line: 2,
            value: Value::Whole(version),
        }));
        read(&document)
    };

    let [unstated, old, new, next, below] = [None, Some(0), Some(1), Some(2), Some(-1)].map(of);

    assert_eq!(unstated.as_ref().map(|read| read.rules.len()), Ok(1));
    assert_eq!((&old, &new), (&unstated, &unstated));
    let refused = BTreeSet::from([Fault {
        line: 2,
        wrong: Wrong::Version,
    }]);
    assert_eq!((next, below), (Err(refused.clone()), Err(refused)));
}

/// The policy of selection, `impact`, is a key of the top that this page passes over, whatever it holds; and the fault that refuses a configuration is its first unknown key, before a fault of an earlier line.
///
/// Scenario: a top with a forbid and `impact`, which holds a table and then a whole number; then a top whose forbid holds `form`, on line 14, beside a top of another version, on line 2.
///
/// Expected behavior:
/// - the first two are read, with the forbid's rule alone;
/// - the third has both faults, and is refused for the unknown key of line 14.
#[test]
fn impact_is_passed_over_and_an_unknown_key_refuses_before_an_earlier_fault() {
    let with_impact = |value: Value| {
        let mut document = declaring(&[("forbid", forbid(&[]))]);
        document.entries.push(Entry {
            key: "impact".to_owned(),
            line: 30,
            value,
        });
        document
    };
    let mut misspelt = declaring(&[("forbid", forbid(&[("form", Value::text("x"))]))]);
    misspelt.entries.push(Entry {
        key: "format_version".to_owned(),
        line: 2,
        value: Value::Whole(2),
    });

    let tabled = read(&with_impact(Value::Table(table(30, &[])))).unwrap();
    let numbered = read(&with_impact(Value::Whole(1))).unwrap();
    let faults = read(&misspelt).unwrap_err();

    let ids = |read: &super::Declarations| -> Vec<String> {
        read.rules.iter().map(|rule| rule.rule.id.clone()).collect()
    };
    assert_eq!(
        (ids(&tabled), ids(&numbered)),
        (vec!["one".to_owned()], vec!["one".to_owned()])
    );
    let at = |line, wrong| Fault { line, wrong };
    assert_eq!(
        faults,
        BTreeSet::from([at(2, Wrong::Version), at(14, Wrong::UnknownKey)])
    );
    assert_eq!(super::refusing(&faults), Some(at(14, Wrong::UnknownKey)));
}
