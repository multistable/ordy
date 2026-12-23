// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that a configuration declares, judged beside the default rules: their breaches as findings with the rule's own words and the place that declares it, what each mode refuses, the findings of the declarations, and the files not read whole that they judge (section 12 of `docs/spec/rules.md`, 3.5, 4.3 and 5.1 of `docs/spec/check.md`); in `drawn.rs`, the records of drawn trees of declared forbids and accepts, past the rules that a record names, each read back.

use declarations::{Entry, Table, Value};
use ports::MemoryProjects;
use rules::{Mode, Place, Unmatched};

use super::{Checking, engine, history, judged};
use crate::check::{Judged, Misdeclared, Unjudged, Wrong};

mod drawn;

/// The bytes of the `ordy.toml` of these tests, whose document each test gives.
pub(super) const OWN: &str = "# the rules\n";

/// Returns the entry of `key` at `line` with the text `text`.
pub(super) fn text(key: &str, line: u32, text: &str) -> Entry {
    Entry {
        key: key.to_owned(),
        line,
        value: Value::Text(text.to_owned()),
    }
}

/// Returns the entry of `key` at `line` with the value `true`.
pub(super) fn set(key: &str, line: u32) -> Entry {
    Entry {
        key: key.to_owned(),
        line,
        value: Value::Boolean(true),
    }
}

/// Returns the table named `name` at `line` that holds `entries`.
pub(super) fn rule(name: &'static str, line: u32, entries: Vec<Entry>) -> (&'static str, Table) {
    (name, Table { line, entries })
}

/// Returns the document that declares `rules`, in their order.
pub(super) fn declaring(rules: Vec<(&'static str, Table)>) -> Table {
    let mut entries: Vec<Entry> = Vec::new();
    for (name, table) in rules {
        let item = (table.line, Value::Table(table));
        let held = entries.iter_mut().find(|entry| entry.key == name);
        match held.map(|entry| &mut entry.value) {
            Some(Value::List(items)) => items.push(item),
            Some(_) | None => entries.push(Entry {
                key: name.to_owned(),
                line: item.0,
                value: Value::List(vec![item]),
            }),
        }
    }
    Table { line: 1, entries }
}

/// The files of a tree, each with its text.
pub(super) type Files<'files> = &'files [(&'static str, &'static str)];

/// Returns the engine whose base holds `base` and whose head `head`, each beside an `ordy.toml` whose document is `document`.
pub(super) fn asked((base, head): (Files<'_>, Files<'_>), document: Table) -> Checking {
    let beside = |files: Files<'_>| [files, &[("ordy.toml", OWN)]].concat();
    let (base, head) = (beside(base), beside(head));
    let projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], Ok(Some(document)));
    engine(&head, history(&base, &head), projects)
}

/// A base of three packages of one file, none of which imports another.
const BASE: [(&str, &str); 6] = [
    ("domain/__init__.py", ""),
    ("domain/order.py", "x = 1\n"),
    ("app/__init__.py", ""),
    ("app/place.py", "x = 1\n"),
    ("vendor/__init__.py", ""),
    ("vendor/client.py", "x = 1\n"),
];

/// Returns [`BASE`] with the file at `path` of the text `text`.
fn changed(changes: &[(&str, &'static str)]) -> Vec<(&'static str, &'static str)> {
    BASE.into_iter()
        .map(|(path, held)| {
            let text = changes.iter().find(|(changed, _)| *changed == path);
            (path, text.map_or(held, |(_, text)| text))
        })
        .collect()
}

/// Each new breach of `judged` by its rule and its message.
fn messages(judged: &Judged) -> Vec<(&str, &str)> {
    judged
        .new
        .iter()
        .map(|breach| (breach.code.as_str(), breach.message.as_str()))
        .collect()
}

/// A declared rule is judged beside the default rules, and its new breach says what it judges, where the rule is declared, and its own why and fix.
///
/// Scenario: a change makes `domain/order.py` import `app.place`, and `app/place.py` import `vendor.client` in a function's body. `ordy.toml` declares, at line 3, a forbid of `domain` loading `vendor` with a why and a fix; at line 9, one of `domain` naming `vendor`, `direct`; and at line 14 one of `domain` naming `app` with neither why nor fix.
///
/// Expected behavior:
/// - the judged rules are the three and the two defaults, in the order of their ids;
/// - the first finds that `domain/order.py` can now load `vendor/client.py`, over the two hops, and the file of its package, each with its why and its fix, declared at line 3 of `ordy.toml`;
/// - the second is kept, since no file of `domain` names one of `vendor`;
/// - the third finds that `domain/order.py` now names `app/place.py`, and says neither a why nor a fix.
#[test]
fn a_declared_rule_is_judged_beside_the_default_rules_and_says_where_it_is_declared() {
    let forbid = |line, id, to, words: Vec<Entry>| {
        let sets = vec![
            text("id", line + 1, id),
            text("from", line + 2, "domain"),
            text("to", line + 3, to),
        ];
        rule("forbid", line, [sets, words].concat())
    };
    let words = vec![
        text("why", 7, "The domain stays pure."),
        text("fix", 8, "Ask through a port."),
    ];
    let document = declaring(vec![
        forbid(3, "domain-loads-no-vendor", "vendor", words),
        forbid(
            9,
            "domain-names-no-vendor",
            "vendor",
            vec![set("direct", 13)],
        ),
        forbid(14, "domain-names-no-app", "app", vec![set("direct", 18)]),
    ]);
    let head = changed(&[
        ("domain/order.py", "import app.place\n"),
        ("app/place.py", "def f():\n    import vendor.client\n"),
    ]);

    let judged = judged(&asked((&BASE, &head), document)).unwrap();

    let ids: Vec<&str> = judged.rules.iter().map(|rule| rule.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "domain-loads-no-vendor",
            "domain-names-no-app",
            "domain-names-no-vendor",
            "ordy/no-cycle-at-import",
            "ordy/no-missing-import",
        ]
    );
    assert_eq!(
        messages(&judged),
        [
            (
                "domain-loads-no-vendor",
                "domain/order.py can now load vendor/__init__.py."
            ),
            (
                "domain-loads-no-vendor",
                "domain/order.py can now load vendor/client.py."
            ),
            (
                "domain-names-no-app",
                "domain/order.py now names app/place.py."
            ),
        ]
    );
    let [_, loads, names] = &judged.new[..] else {
        panic!("three new breaches: {:?}", judged.new);
    };
    assert_eq!(loads.chain.len(), 2);
    assert_eq!(
        (loads.why.as_deref(), loads.fix.as_deref()),
        (Some("The domain stays pure."), Some("Ask through a port."))
    );
    assert_eq!(
        loads.place,
        Some(Place {
            file: "ordy.toml".to_owned(),
            line: 3,
        })
    );
    assert_eq!((&names.why, &names.fix), (&None, &None));
    assert_eq!(judged.declarations, []);
}

/// A breach of a declared rule that the base holds is owed, and an acyclic rule says that its two members load each other.
///
/// Scenario: the base holds `domain/order.py` and `app/place.py` importing each other, the second in a function's body; the change makes `app/place.py` and `vendor/client.py` do the same. `ordy.toml` declares an acyclic rule of `domain`, `app` and `vendor`, as a list.
///
/// Expected behavior:
/// - the rule owes one breach and finds one new, which says that `app/place.py` and `vendor/client.py` now load each other, and not that they do at import.
#[test]
fn a_declared_acyclic_rule_owes_what_the_base_holds_and_finds_what_the_change_adds() {
    let members = Entry {
        key: "members".to_owned(),
        line: 3,
        value: Value::List(
            ["domain", "app", "vendor"]
                .map(|text| (3, Value::Text(text.to_owned())))
                .to_vec(),
        ),
    };
    let document = declaring(vec![rule(
        "acyclic",
        1,
        vec![text("id", 2, "packages-stand-apart"), members],
    )]);
    let base = changed(&[
        ("domain/order.py", "import app.place\n"),
        ("app/place.py", "def f():\n    import domain.order\n"),
    ]);
    let head = changed(&[
        ("domain/order.py", "import app.place\n"),
        (
            "app/place.py",
            "def f():\n    import domain.order\n    import vendor.client\n",
        ),
        ("vendor/client.py", "import app.place\n"),
    ]);

    let judged = judged(&asked((&base, &head), document)).unwrap();

    let owed: Vec<[String; 2]> = judged
        .owed
        .iter()
        .map(|breach| breach.fingerprint.clone())
        .collect();
    assert_eq!(owed, [["app/place.py", "domain/order.py"]]);
    assert!(messages(&judged).contains(&(
        "packages-stand-apart",
        "app/place.py and vendor/client.py now load each other."
    )));
}

/// A declared rule states what its breaches refuse, and the default rules stay held beside a configuration.
///
/// Scenario: `ordy.toml` declares three forbids of `domain` loading `vendor`: one that states no mode, one in `mode = "report"`, and one with `possible = "hold"`. It declines the rule of missing imports.
///
/// Expected behavior:
/// - the cycle rule alone stays of the defaults, held, and the declined rule's id is said with the configuration;
/// - the three rules hold, report, and hold their possible breaches too.
#[test]
fn a_declared_rule_states_its_mode_and_the_default_that_is_not_declined_stays_held() {
    let forbid = |line, id, stated: Option<Entry>| {
        let mut entries = vec![
            text("id", line, id),
            text("from", line, "domain"),
            text("to", line, "vendor"),
        ];
        entries.extend(stated);
        rule("forbid", line, entries)
    };
    let mut document = declaring(vec![
        forbid(3, "held", None),
        forbid(4, "reported", Some(text("mode", 4, "report"))),
        forbid(5, "sure", Some(text("possible", 5, "hold"))),
    ]);
    document.entries.push(Entry {
        key: "decline".to_owned(),
        line: 1,
        value: Value::List(vec![(1, Value::Text("ordy/no-missing-import".to_owned()))]),
    });

    let judged = judged(&asked((&BASE, &BASE), document)).unwrap();

    let modes: Vec<(&str, Mode)> = judged
        .rules
        .iter()
        .map(|rule| (rule.id.as_str(), rule.mode))
        .collect();
    assert_eq!(
        modes,
        [
            ("held", Mode::Hold),
            ("ordy/no-cycle-at-import", Mode::Hold),
            ("reported", Mode::Report),
            ("sure", Mode::HoldPossible),
        ]
    );
    assert_eq!(
        judged.configuration.unwrap().declined,
        ["ordy/no-missing-import"]
    );
}

/// What of a declared rule names nothing on the head is a finding of the declarations, and every rule is judged beside it; on the base it raises none.
///
/// Scenario: `ordy.toml` declares at line 3 a forbid of `domain` loading `gone`, a folder that only the base holds, and at line 7 one of `absent` loading `vendor`. The change takes `gone` away and makes `domain/order.py` import `vendor.client`. A third rule, at line 11, forbids `domain` loading `vendor`.
///
/// Expected behavior:
/// - the findings are, in the order of their places, of the path `gone` of the first, and then of the path `absent` of the second and of that rule itself, each at its rule's line;
/// - the two are judged and kept, and the third finds the new import.
#[test]
fn what_of_a_declared_rule_names_nothing_is_a_finding_and_every_rule_is_judged() {
    let forbid = |line, id, from, to| {
        let entries = vec![
            text("id", line, id),
            text("from", line, from),
            text("to", line, to),
        ];
        rule("forbid", line, entries)
    };
    let document = declaring(vec![
        forbid(3, "domain-loads-no-gone", "domain", "gone"),
        forbid(7, "absent-loads-no-vendor", "absent", "vendor"),
        forbid(11, "domain-loads-no-vendor", "domain", "vendor"),
    ]);
    let base = [BASE.as_slice(), &[("gone/__init__.py", "")]].concat();
    let head = changed(&[("domain/order.py", "import vendor.client\n")]);

    let judged = judged(&asked((&base, &head), document)).unwrap();

    let found = |code: &str, line, what| Misdeclared {
        code: code.to_owned(),
        place: Place {
            file: "ordy.toml".to_owned(),
            line,
        },
        what: Wrong::Unmatched(what),
        related: Vec::new(),
    };
    assert_eq!(
        judged.declarations,
        [
            found(
                "domain-loads-no-gone",
                3,
                Unmatched::Path("gone".to_owned())
            ),
            found(
                "absent-loads-no-vendor",
                7,
                Unmatched::Path("absent".to_owned())
            ),
            found("absent-loads-no-vendor", 7, Unmatched::Rule),
        ]
    );
    let new: Vec<(&str, usize)> = judged
        .rules
        .iter()
        .map(|rule| (rule.id.as_str(), rule.new.certain))
        .collect();
    assert_eq!(
        new[..3],
        [
            ("absent-loads-no-vendor", 0),
            ("domain-loads-no-gone", 0),
            ("domain-loads-no-vendor", 2),
        ]
    );
}

/// A forbid whose second set names files with no module name alone is a finding of the declarations, `unimportable`, at its line, beside what matches nothing, and is judged all the same.
///
/// Scenario: the base and the head hold `my-tools/run.py`, a file with no module name, beside the three packages; the change makes `domain/order.py` import `vendor.client`. `ordy.toml` declares at line 3 a forbid of `domain` loading `my-tools`, and at line 7 one of `domain` loading `gone`, which no graph holds.
///
/// Expected behavior:
/// - the findings are, in the order of their places, the first rule's, which names `my-tools/run.py` in its canonical form, and then the path `gone` of the second;
/// - both rules are judged and kept.
#[test]
fn a_forbid_into_files_with_no_module_name_is_a_finding_and_is_judged() {
    let forbid = |line, id, to| {
        let entries = vec![
            text("id", line, id),
            text("from", line, "domain"),
            text("to", line, to),
        ];
        rule("forbid", line, entries)
    };
    let document = declaring(vec![
        forbid(3, "domain-loads-no-tools", "my-tools"),
        forbid(7, "domain-loads-no-gone", "gone"),
    ]);
    let base = [BASE.as_slice(), &[("my-tools/run.py", "")]].concat();
    let head = [
        changed(&[("domain/order.py", "import vendor.client\n")]),
        vec![("my-tools/run.py", "")],
    ]
    .concat();

    let judged = judged(&asked((&base, &head), document)).unwrap();

    let at = |line| Place {
        file: "ordy.toml".to_owned(),
        line,
    };
    let found = |code: &str, line, what| Misdeclared {
        code: code.to_owned(),
        place: at(line),
        what,
        related: Vec::new(),
    };
    assert_eq!(
        judged.declarations,
        [
            found(
                "domain-loads-no-tools",
                3,
                Wrong::Unimportable(graph::Selector::written_path("my-tools/run.py"))
            ),
            found(
                "domain-loads-no-gone",
                7,
                Wrong::Unmatched(Unmatched::Path("gone".to_owned()))
            ),
        ]
    );
    let kept: Vec<(&str, usize)> = judged
        .rules
        .iter()
        .map(|rule| (rule.id.as_str(), rule.new.certain))
        .collect();
    assert_eq!(
        kept[..2],
        [("domain-loads-no-gone", 0), ("domain-loads-no-tools", 0)]
    );
}

/// A file that the change touches and that is not read whole refuses the check where its imports could make a breach of a held declared rule, though it bears no module name, and refuses nothing elsewhere.
///
/// Scenario: the change breaks `my-tools/run.py` and `my-tools/conftest.py`, which stands above `my-tools/test_run.py`: files with no module name. `ordy.toml` declares one rule at a time: a forbid of `my-tools/run.py` loading `vendor`; the same in `mode = "report"`; a forbid of `domain` loading `my-tools`; an acyclic rule of `my-tools`; a forbid of `my-tools/test_run.py` loading `vendor`, with `tests = true`; and a forbid of what loads `vendor` loading `domain`. Then it declares none.
///
/// Expected behavior:
/// - the first is refused as an unread change of `my-tools/run.py`, its member;
/// - the fifth is refused as one of `my-tools/conftest.py`, which pytest loads for its member;
/// - the sixth is refused as one of `my-tools/run.py`, a source file, which would be a member if it loads `vendor`;
/// - the others run: the second holds nothing, no file imports one that the third and the fourth judge, and the last declares no rule.
#[test]
fn a_file_not_read_whole_refuses_the_check_where_a_held_declared_rule_weighs_it() {
    let tools = |text| {
        [
            ("my-tools/conftest.py", text),
            ("my-tools/run.py", text),
            ("my-tools/test_run.py", "x = 1\n"),
        ]
    };
    let base = [BASE.as_slice(), &tools("x = 1\n")].concat();
    let head = [BASE.as_slice(), &tools("def (\n")].concat();
    let refusing = |name, entries: Vec<Entry>| {
        let entries = [vec![text("id", 2, "weighs")], entries].concat();
        let document = declaring(vec![rule(name, 1, entries)]);
        match judged(&asked((&base, &head), document)) {
            Err(Unjudged::UnreadChange { files, .. }) => files,
            Err(other) => vec![format!("{other:?}")],
            Ok(_) => Vec::new(),
        }
    };
    let forbid = |from, to, more: Option<Entry>| {
        let mut entries = vec![text("from", 3, from), text("to", 4, to)];
        entries.extend(more);
        refusing("forbid", entries)
    };

    let member = forbid("my-tools/run.py", "vendor", None);
    let passed = forbid("my-tools/test_run.py", "vendor", Some(set("tests", 5)));
    let drawn = forbid("dependents(vendor)", "domain", None);
    let nothing = [
        forbid("my-tools/run.py", "vendor", Some(text("mode", 5, "report"))),
        forbid("domain", "my-tools", None),
        refusing("acyclic", vec![text("members", 3, "my-tools")]),
    ];
    let undeclared = judged(&asked((&base, &head), Table::default()));

    assert_eq!(member, ["my-tools/run.py"]);
    assert_eq!(passed, ["my-tools/conftest.py"]);
    assert_eq!(drawn, ["my-tools/run.py"]);
    assert_eq!(nothing, [const { Vec::<String>::new() }; 3]);
    assert!(undeclared.is_ok());
}

/// A default rule that the configuration declines makes no file that is not read whole refuse the check, as no rule that holds could judge it.
///
/// Scenario: the change breaks `app/place.py`, a file with a module name. `ordy.toml` declines no default rule, then the one of cycles, then both, and then both beside a forbid of `domain` loading `vendor`.
///
/// Expected behavior:
/// - the first two are refused as an unread change of the file, which a default rule still judges;
/// - the others run, since nothing imports the file and no rule has it as a member.
#[test]
fn a_file_not_read_whole_refuses_nothing_where_the_default_rules_are_declined() {
    let head = changed(&[("app/place.py", "def (\n")]);
    let refusing = |declined: &[&str], rules| {
        let mut document = declaring(rules);
        let ids = declined
            .iter()
            .map(|id| (1, Value::Text((*id).to_owned())))
            .collect();
        document.entries.push(Entry {
            key: "decline".to_owned(),
            line: 1,
            value: Value::List(ids),
        });
        match judged(&asked((&BASE, &head), document)) {
            Err(Unjudged::UnreadChange { files, .. }) => files,
            Err(other) => vec![format!("{other:?}")],
            Ok(_) => Vec::new(),
        }
    };
    let both = ["ordy/no-cycle-at-import", "ordy/no-missing-import"];
    let forbid = vec![
        text("id", 3, "domain-loads-no-vendor"),
        text("from", 4, "domain"),
        text("to", 5, "vendor"),
    ];

    let refused = [
        refusing(&[], Vec::new()),
        refusing(&both[..1], Vec::new()),
        refusing(&both, Vec::new()),
        refusing(&both, vec![rule("forbid", 2, forbid)]),
    ];

    let file = || vec!["app/place.py".to_owned()];
    assert_eq!(refused, [file(), file(), Vec::new(), Vec::new()]);
}

/// A declared rule that names the member in hand where none is in hand is not judged, and says why, and the rules beside it are judged (3.7 of `docs/spec/check.md`).
///
/// Scenario: `ordy.toml` declares a forbid from `self`, one with `avoiding = "siblings(self)"`, one of `domain` loading `missing:`, and one of `domain` loading `vendor`, which the change breaks.
///
/// Expected behavior:
/// - the first two are not judged, each saying that no member is in hand where it holds `self`;
/// - the third is not judged, saying where a rule may hold missing names;
/// - the last is broken by its two new breaches, the vendor and its package, and nothing of the four is a finding of the declarations.
#[test]
fn a_declared_rule_that_names_a_member_where_none_is_in_hand_is_not_judged() {
    let forbid = |line, id, from, to, avoiding: Option<&str>| {
        let mut entries = vec![
            text("id", line, id),
            text("from", line, from),
            text("to", line, to),
        ];
        entries.extend(avoiding.map(|set| text("avoiding", line, set)));
        rule("forbid", line, entries)
    };
    let document = declaring(vec![
        forbid(1, "from-self", "self", "vendor", None),
        forbid(
            2,
            "past-siblings",
            "domain",
            "vendor",
            Some("siblings(self)"),
        ),
        forbid(3, "loads-missing", "domain", "missing:", None),
        forbid(4, "domain-loads-no-vendor", "domain", "vendor", None),
    ]);
    let head = changed(&[("domain/order.py", "import vendor.client\n")]);

    let judged = judged(&asked((&BASE, &head), document)).unwrap();

    let of = |id: &str| judged.rules.iter().find(|rule| rule.id == id).unwrap();
    let (own, siblings) = (of("from-self"), of("past-siblings"));
    let (missing, last) = (of("loads-missing"), of("domain-loads-no-vendor"));
    for unbound in [own, siblings] {
        assert_eq!(unbound.verdict, None);
        let why = unbound.refused.as_deref().unwrap();
        assert!(why.contains("where no member is in hand"), "{why}");
    }
    assert_eq!(missing.verdict, None);
    let why = missing.refused.as_deref().unwrap();
    assert!(why.starts_with("The rule holds `missing:`"), "{why}");
    assert_eq!((last.refused.as_deref(), last.new.certain), (None, 2));
    assert_eq!(judged.declarations, []);
}
