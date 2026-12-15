// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that templates give units, judged by a check: each named by its unit, an acyclic rule among them, the findings of a template's entry told once, and two rules of one id that units of other names make refused, whether judged or not (section 14 and 13.9 of `docs/spec/rules.md`).

use declarations::{Emptied, Entry, Of, Table, Value};

use super::super::declared::{asked, declaring, rule, set, text};
use super::super::judged;
use super::texts;
use crate::check::{Unjudged, Verdict, Wrong};

/// Returns `document` with the template `name` of `entries`, its name on line `line`.
fn templated(mut document: Table, (name, line): (&str, u32), entries: Vec<Entry>) -> Table {
    let template = Table { line, entries };
    document.entries.push(Entry {
        key: "templates".to_owned(),
        line: line - 1,
        value: Value::Table(Table {
            line: line - 1,
            entries: vec![Entry {
                key: name.to_owned(),
                line,
                value: Value::Table(template),
            }],
        }),
    });
    document
}

/// The files of `shop`: `sales`, whose domain names its api, and `billing` and `web`, whose domains name nothing.
const FILES: [(&str, &str); 10] = [
    ("shop/__init__.py", ""),
    ("shop/sales/__init__.py", ""),
    ("shop/sales/api.py", "x = 1\n"),
    ("shop/sales/domain.py", "from shop.sales import api\n"),
    ("shop/billing/__init__.py", ""),
    ("shop/billing/api.py", "x = 1\n"),
    ("shop/billing/domain.py", "x = 1\n"),
    ("shop/web/__init__.py", ""),
    ("shop/web/api.py", "x = 1\n"),
    ("shop/web/domain.py", "x = 1\n"),
];

/// A rule that a template gives is judged once for each unit, by the id `<unit>/<id>`, declared at the rule's line; and an entry of the template's `publishes` that no unit uses is told once, about the template, by the match of the `[[units]]` that applies it, at the entry's line.
///
/// Scenario: `shop/*` applies a template whose rule at line 30 forbids `domain.py` to name `api.py`, and whose `publishes` gives `api.py` to `../billing` alone at line 22, which neither `sales` nor `web` uses; `sales`'s domain names its api.
///
/// Expected behavior:
/// - `sales/domain-names-no-api` is broken, `billing/domain-names-no-api` and `web/domain-names-no-api` kept, each declared at line 30;
/// - the declarations hold one finding, `unused`, of `//shop/*` at line 22, and not one for each of `sales` and `web`.
#[test]
fn a_template_s_rule_is_judged_for_each_unit_and_its_unused_entry_is_told_once() {
    let units = rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            text("template", 3, "context"),
            texts("reads", 4, &[".."]),
        ],
    );
    let given = Table {
        line: 30,
        entries: vec![
            text("id", 31, "domain-names-no-api"),
            text("from", 32, "domain.py"),
            text("to", 33, "api.py"),
            set("direct", 34),
        ],
    };
    let published = Table {
        line: 22,
        entries: vec![text("path", 23, "api.py"), texts("to", 24, &["../billing"])],
    };
    let template = vec![
        Entry {
            key: "publishes".to_owned(),
            line: 21,
            value: Value::List(vec![(22, Value::Table(published))]),
        },
        Entry {
            key: "forbid".to_owned(),
            line: 30,
            value: Value::List(vec![(30, Value::Table(given))]),
        },
    ];
    let document = templated(declaring(vec![units]), ("context", 20), template);

    let judged = judged(&asked((&FILES, &FILES), document)).unwrap();

    let given: Vec<(&str, Option<Verdict>, Option<u64>)> = judged
        .rules
        .iter()
        .filter(|rule| rule.id.ends_with("/domain-names-no-api"))
        .map(|rule| {
            let line = rule.place.as_ref().map(|place| u64::from(place.line));
            (rule.id.as_str(), rule.verdict, line)
        })
        .collect();
    assert_eq!(
        given,
        [
            ("billing/domain-names-no-api", Some(Verdict::Kept), Some(30)),
            ("sales/domain-names-no-api", Some(Verdict::Broken), Some(30)),
            ("web/domain-names-no-api", Some(Verdict::Kept), Some(30))
        ]
    );
    let found: Vec<(&str, u32, &Wrong)> = judged
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), found.place.line, &found.what))
        .collect();
    let unused = Wrong::Unused {
        path: "//shop/*/api.py".to_owned(),
        to: "//shop/billing".to_owned(),
    };
    assert_eq!(found, [("//shop/*", 22, &unused)]);
}

/// Returns a `[[units]]` at `line` that matches `path`, names its unit `name`, and has the layers `top` over `reads`.
fn named(line: u32, path: &str, name: &str) -> (&'static str, Table) {
    let layers = texts("layers", line + 3, &["top", "reads"]);
    let entries = vec![
        text("match", line + 1, path),
        text("name", line + 2, name),
        layers,
    ];
    rule("units", line, entries)
}

/// The packages of `p`, `q`, `r` and `s`, each with `top` and `reads`.
const NESTED: [(&str, &str); 12] = [
    ("p/__init__.py", ""),
    ("p/top/__init__.py", ""),
    ("p/reads/__init__.py", ""),
    ("q/__init__.py", ""),
    ("q/top/__init__.py", ""),
    ("q/reads/__init__.py", ""),
    ("r/__init__.py", ""),
    ("r/top/__init__.py", ""),
    ("r/reads/__init__.py", ""),
    ("s/__init__.py", ""),
    ("s/top/__init__.py", ""),
    ("s/reads/__init__.py", ""),
];

/// Two rules of one id that units of other names make are refused, though each is of units that share a name and is judged on no graph; and where a rule judged on no graph meets a judged one, the refusal stands at the later line of the two.
///
/// Scenario: `p` and `q` are both named `a`, with the layers `top` over `reads`, which makes `a/layers/reads` twice; then `r` and `s` are both named `a/layers`, whose closure makes `a/layers/reads` of another unit's name; then, apart, `p` and `q` named `a` again beside `r` alone named `a/layers`, at line 20.
///
/// Expected behavior:
/// - the first is refused `invalid_configuration` at line 20, naming `a/layers/reads` and the lines 1 and 20, the first of each name's rules;
/// - the second at line 20 too, naming the lines 1 and 20, though the rule judged on no graph is the one read after.
#[test]
fn two_rules_of_one_id_of_units_of_other_names_are_refused_judged_or_not() {
    let refused = |tables: Vec<(&'static str, Table)>| match judged(&asked(
        (&NESTED, &NESTED),
        declaring(tables),
    )) {
        Err(Unjudged::InvalidConfiguration { line, why, .. }) => (line, why.to_string()),
        other => panic!("{other:?}"),
    };

    let folded = refused(vec![
        named(1, "p", "a"),
        named(10, "q", "a"),
        named(20, "r", "a/layers"),
        named(30, "s", "a/layers"),
    ]);
    let judged_once = refused(vec![
        named(1, "p", "a"),
        named(10, "q", "a"),
        named(20, "r", "a/layers"),
    ]);

    let words = |first: u32, second: u32| {
        format!(
            "The rule id `a/layers/reads` is made twice, at line {first} and at line {second}: two units' names, with a layer's path or a template's rule after one of them, spell it alike. Give one of the units another name, with the `name` of its `[[units]]` or, where one `match` makes both, with a `[[units]]` for each; or give the layer or the rule another name."
        )
    };
    assert_eq!(folded, (Some(20), words(1, 20)));
    assert_eq!(judged_once, (Some(20), words(1, 20)));
}

/// A layer that no unit of a template's `[[units]]` holds is told once, of the template.
///
/// Scenario: `shop/*` applies a template, open, whose layers are `api` and `ghost`, at line 20.
///
/// Expected behavior:
/// - the declarations hold `//shop/*/ghost` matching nothing, of `//shop/*`, at line 20, alone on its level.
#[test]
fn a_template_s_layer_that_no_unit_holds_is_told_of_the_template() {
    let units = rule(
        "units",
        1,
        vec![text("match", 2, "shop/*"), text("template", 3, "context")],
    );
    let layers = vec![texts("layers", 21, &["api", "ghost"]), set("open", 22)];
    let document = templated(declaring(vec![units]), ("context", 20), layers);

    let judged = judged(&asked((&FILES, &FILES), document)).unwrap();

    let found: Vec<(&str, u32, &Wrong)> = judged
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), found.place.line, &found.what))
        .collect();
    let ghost = Wrong::NoUnit(Of::Layer, Emptied::Level, "//shop/*/ghost".to_owned());
    assert_eq!(found, [("//shop/*", 20, &ghost)]);
}

/// An acyclic rule that a template gives is judged for each unit, by `<unit>/<id>`, on the files of that unit alone.
///
/// Scenario: `shop/*` applies a template, open, whose acyclic rule `apart`, at line 30, holds `.`; in `sales`, `a.py` and `b.py` import each other, at import; `billing`'s files import nothing.
///
/// Expected behavior:
/// - `sales/apart` is broken, and `billing/apart` kept, each declared at line 30.
#[test]
fn a_template_s_acyclic_rule_is_judged_for_each_unit_on_its_own_files() {
    let files: [(&str, &str); 6] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/a.py", "import shop.sales.b\n"),
        ("shop/sales/b.py", "import shop.sales.a\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/c.py", "x = 1\n"),
    ];
    let units = rule(
        "units",
        1,
        vec![text("match", 2, "shop/*"), text("template", 3, "context")],
    );
    let given = Table {
        line: 30,
        entries: vec![text("id", 31, "apart"), text("members", 32, ".")],
    };
    let template = vec![
        set("open", 21),
        Entry {
            key: "acyclic".to_owned(),
            line: 30,
            value: Value::List(vec![(30, Value::Table(given))]),
        },
    ];
    let document = templated(declaring(vec![units]), ("context", 20), template);

    let judged = judged(&asked((&files, &files), document)).unwrap();

    let given: Vec<(&str, Option<Verdict>, Option<u32>)> = judged
        .rules
        .iter()
        .filter(|rule| rule.id.ends_with("/apart"))
        .map(|rule| {
            (
                rule.id.as_str(),
                rule.verdict,
                rule.place.as_ref().map(|place| place.line),
            )
        })
        .collect();
    assert_eq!(
        given,
        [
            ("billing/apart", Some(Verdict::Kept), Some(30)),
            ("sales/apart", Some(Verdict::Broken), Some(30))
        ]
    );
}

/// A rule that a template gives, whose every instance has no member, its sets naming files that it does not judge, is told once, of the template, at the rule's line, and refuses the check; one that some instance has a member of is told nothing.
///
/// Scenario: `shop/*` applies a template, open, whose forbid `tested`, at line 30, is from `tests/test_*.py`, test files that a rule of source files does not judge, to `api.py`, and whose forbid `sourced`, at line 40, is from `extra.py`, which `sales` alone holds, so that `billing`'s instance has no member; each of `sales` and `billing` holds a test file under `tests`.
///
/// Expected behavior:
/// - the declarations hold one finding, that the rule `tested` has no member, of `//shop/*`, at line 30;
/// - the check refuses.
#[test]
fn a_template_s_rule_with_no_member_in_any_unit_is_told_once() {
    let files: [(&str, &str); 10] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/api.py", "x = 1\n"),
        ("shop/sales/domain.py", "from shop.sales import api\n"),
        ("shop/sales/extra.py", "x = 1\n"),
        (
            "shop/sales/tests/test_api.py",
            "from shop.sales import api\n",
        ),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/api.py", "x = 1\n"),
        ("shop/billing/domain.py", "x = 1\n"),
        ("shop/billing/tests/test_api.py", "x = 1\n"),
    ];
    let units = rule(
        "units",
        1,
        vec![text("match", 2, "shop/*"), text("template", 3, "context")],
    );
    let forbid = |line: u32, id: &str, from: &str| {
        let given = Table {
            line,
            entries: vec![
                text("id", line + 1, id),
                text("from", line + 2, from),
                text("to", line + 3, "api.py"),
            ],
        };
        (line, Value::Table(given))
    };
    let template = vec![
        set("open", 21),
        Entry {
            key: "forbid".to_owned(),
            line: 30,
            value: Value::List(vec![
                forbid(30, "tested", "tests/test_*.py"),
                forbid(40, "sourced", "extra.py"),
            ]),
        },
    ];
    let document = templated(declaring(vec![units]), ("context", 20), template);

    let judged = judged(&asked((&files, &files), document)).unwrap();

    let found: Vec<(&str, u32, &Wrong)> = judged
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), found.place.line, &found.what))
        .collect();
    let none = Wrong::Unmembered("tested".to_owned());
    assert_eq!(found, [("//shop/*", 30, &none)]);
    assert!(judged.refuses);
}

/// Returns a template's forbid at `line`, of the id `id`, from `from` to `..`, as an item of its array.
fn apart(line: u32, id: &str, from: &str) -> (u32, Value) {
    let given = Table {
        line,
        entries: vec![
            text("id", line + 1, id),
            text("from", line + 2, from),
            text("to", line + 3, ".."),
        ],
    };
    (line, Value::Table(given))
}

/// Returns the template at `line`, open, holding the forbids `forbids`.
fn holding(line: u32, forbids: Vec<(u32, Value)>) -> Value {
    Value::Table(Table {
        line,
        entries: vec![
            set("open", line + 1),
            Entry {
                key: "forbid".to_owned(),
                line: line + 2,
                value: Value::List(forbids),
            },
        ],
    })
}

/// Returns the findings of the declarations of `judged` that a rule of a template has no member: each code, line and rule.
fn unmembered(judged: &crate::check::Judged) -> Vec<(&str, u32, &Wrong)> {
    judged
        .declarations
        .iter()
        .filter(|found| matches!(found.what, Wrong::Unmembered(_)))
        .map(|found| (found.code.as_str(), found.place.line, &found.what))
        .collect()
}

/// A rule that a template gives has no member where every instance of it that is judged has none: the instances of units judged on no graph, which share a name, are not counted.
///
/// Scenario: `shop/sales`, and `shop/*` named `*`, each apply a template whose forbid `extra`, at line 30, is from `extra.py`, which `sales` alone holds; the two `sales` units share their name and are judged on no graph, and `billing` and `kernel` lack `extra.py`.
///
/// Expected behavior:
/// - the declarations hold that `extra` has no member, of `//shop/*, //shop/sales`, at line 30.
#[test]
fn a_template_s_rule_has_no_member_where_no_judged_instance_has_one() {
    let files: [(&str, &str); 7] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/extra.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/b.py", "x = 1\n"),
        ("shop/kernel/__init__.py", ""),
        ("shop/kernel/k.py", "x = 1\n"),
    ];
    let sales = rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/sales"),
            text("template", 3, "context"),
        ],
    );
    let every = rule(
        "units",
        10,
        vec![
            text("match", 11, "shop/*"),
            text("name", 12, "*"),
            text("template", 13, "context"),
        ],
    );
    let mut document = declaring(vec![sales, every]);
    document.entries.push(Entry {
        key: "templates".to_owned(),
        line: 19,
        value: Value::Table(Table {
            line: 19,
            entries: vec![Entry {
                key: "context".to_owned(),
                line: 20,
                value: holding(20, vec![apart(30, "extra", "extra.py")]),
            }],
        }),
    });

    let judged = judged(&asked((&files, &files), document)).unwrap();

    let none = Wrong::Unmembered("extra".to_owned());
    assert_eq!(unmembered(&judged), [("//shop/*, //shop/sales", 30, &none)]);
}

/// The rules that two templates give are told apart by their templates, though their ids are one and they stand on one line, as an inline table writes them.
///
/// Scenario: `shop/sales` applies the template `first`, whose forbid `tests-apart` is from `tests/test_*.py`, test files that a rule of source files does not judge; `shop/billing` applies `second`, whose forbid `tests-apart` is from `b.py`, which `billing` holds; both templates and both rules stand on line 30.
///
/// Expected behavior:
/// - the declarations hold that `tests-apart` has no member once, of `//shop/sales`, at line 30, and nothing of `second`'s.
#[test]
fn the_rules_of_two_templates_of_one_id_are_told_apart() {
    let files: [(&str, &str); 6] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/a.py", "x = 1\n"),
        ("shop/sales/tests/test_a.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/b.py", "x = 1\n"),
    ];
    let sales = rule(
        "units",
        1,
        vec![text("match", 2, "shop/sales"), text("template", 3, "first")],
    );
    let billing = rule(
        "units",
        10,
        vec![
            text("match", 11, "shop/billing"),
            text("template", 12, "second"),
        ],
    );
    let mut document = declaring(vec![sales, billing]);
    let template = |name: &str, from: &str| Entry {
        key: name.to_owned(),
        line: 30,
        value: holding(30, vec![apart(30, "tests-apart", from)]),
    };
    document.entries.push(Entry {
        key: "templates".to_owned(),
        line: 30,
        value: Value::Table(Table {
            line: 30,
            entries: vec![
                template("first", "tests/test_*.py"),
                template("second", "b.py"),
            ],
        }),
    });

    let judged = judged(&asked((&files, &files), document)).unwrap();

    let none = Wrong::Unmembered("tests-apart".to_owned());
    assert_eq!(unmembered(&judged), [("//shop/sales", 30, &none)]);
}
