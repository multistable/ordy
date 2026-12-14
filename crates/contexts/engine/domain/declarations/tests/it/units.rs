// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `[[units]]` read, and resolved on a head's paths: its units and their names, the module units, the layers, the structural rules and the findings of the declarations (section 13 of `docs/spec/rules.md`, section 3 of `docs/spec/documents.md`).

use ordy_declarations::{Entry, Found, Says, Table, Value, read, resolve};
use rules::Form;

/// Returns the text `text` as a value.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the texts `texts` as an array, each on line `line`.
fn texts(line: u32, texts: &[&str]) -> Value {
    Value::List(texts.iter().map(|each| (line, text(each))).collect())
}

/// Returns the table at `line` that holds `keys`, each on the line after the last.
fn table(line: u32, keys: &[(&str, Value)]) -> Table {
    let entries = keys
        .iter()
        .zip(line + 1..)
        .map(|((key, value), line)| Entry {
            key: (*key).to_owned(),
            line,
            value: value.clone(),
        });
    Table {
        line,
        entries: entries.collect(),
    }
}

/// Returns the configuration whose top holds one `[[units]]` for each of `units`, in order, each at its line.
fn top(units: Vec<Table>) -> Table {
    let items = units
        .into_iter()
        .map(|unit| (unit.line, Value::Table(unit)));
    table(1, &[("units", Value::List(items.collect()))])
}

/// The paths of a head: two packages of `shop`, a module beside them, and a file outside.
const PATHS: [&str; 8] = [
    "shop/__init__.py",
    "shop/billing/domain/ledger.py",
    "shop/billing/extra/notes.py",
    "shop/sales/__init__.py",
    "shop/sales/api.py",
    "shop/sales/domain/__init__.py",
    "shop/sales/domain/order.py",
    "shop/util.py",
];

/// A `[[units]]` names a unit for each folder and module that its match names, by the parts that its `*` stand for; a package's `__init__.py` is its folder's; each layer is a unit of its own; and the unit makes the rules of its layers, and of what it reads and publishes.
///
/// Scenario: `shop/*` is matched with the layers `api` over `domain`, on a head of two packages, `billing` with no `api`, and the module `shop/util.py`.
///
/// Expected behavior:
/// - the units are `billing`, `billing/domain`, `sales`, `sales/api`, `sales/domain` and `util`, the last a module unit of one file; `sales` holds its `__init__.py`;
/// - the rules are `<unit>/reads` and `<unit>/publishes` for each of the three, and `sales/layers/domain` alone of the layers, since `billing` has no layer above its `domain`;
/// - no finding: `api` is a layer of one unit at least.
#[test]
fn a_match_names_its_units_and_their_layers_and_makes_their_rules() {
    let units = table(
        2,
        &[
            ("match", text("shop/*")),
            ("layers", texts(4, &["api", "domain"])),
        ],
    );
    let declarations = read(&top(vec![units]), "ordy.toml").unwrap();

    let made = resolve(&declarations, &PATHS);

    let names: Vec<(&str, Vec<&str>)> = made
        .units
        .iter()
        .map(|unit| {
            (
                unit.name.as_str(),
                unit.files.iter().map(|at| PATHS[*at]).collect(),
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            (
                "billing",
                vec![
                    "shop/billing/domain/ledger.py",
                    "shop/billing/extra/notes.py"
                ]
            ),
            ("billing/domain", vec!["shop/billing/domain/ledger.py"]),
            (
                "sales",
                vec![
                    "shop/sales/__init__.py",
                    "shop/sales/api.py",
                    "shop/sales/domain/__init__.py",
                    "shop/sales/domain/order.py",
                ]
            ),
            ("sales/api", vec!["shop/sales/api.py"]),
            (
                "sales/domain",
                vec![
                    "shop/sales/domain/__init__.py",
                    "shop/sales/domain/order.py"
                ]
            ),
            ("util", vec!["shop/util.py"]),
        ]
    );
    let ids: Vec<&str> = made
        .rules
        .iter()
        .map(|rule| rule.rule.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "billing/publishes",
            "billing/reads",
            "sales/layers/domain",
            "sales/publishes",
            "sales/reads",
            "util/publishes",
            "util/reads",
        ]
    );
    assert_eq!(made.found, []);
}

/// A unit's name is its match's `name` with each `*` given the part that the match's stands for; an exhaustive unit's child on no layer, a layer that no unit holds, and a name that two units have are findings of the declarations, and the rules of a unit of a name that another has are judged on no graph.
///
/// Scenario: on the same head, `shop/*` is named `team-*`, exhaustive, with the layers `domain` and `jobs`; a second `[[units]]` matches `shop/util.py`'s module by its path and names it `team-sales`, the name of a unit of the first.
///
/// Expected behavior:
/// - `team-billing`'s child `shop/billing/extra` and `team-sales`'s module `shop/sales/api` are not exhaustive, `jobs` matches nothing, at the first's line, and `team-sales` has the same name twice, at each's line;
/// - the rules of `team-sales`, its closures (its top layer has none), are refused, and no unit of that name is left.
#[test]
fn names_layers_and_exhaustive_units_are_found_wrong_where_they_are() {
    let first = table(
        2,
        &[
            ("match", text("shop/*")),
            ("name", text("team-*")),
            ("layers", texts(5, &["domain", "jobs"])),
            ("exhaustive", Value::Boolean(true)),
        ],
    );
    let second = table(
        8,
        &[
            ("match", text("shop/util")),
            ("name", text("team-sales")),
            ("open", Value::Boolean(true)),
        ],
    );
    let declarations = read(&top(vec![first, second]), "ordy.toml").unwrap();

    let made = resolve(&declarations, &PATHS);

    let found: Vec<(u32, &str, &Says)> = made
        .found
        .iter()
        .map(|Found { place, code, says }| (place.line, code.as_str(), says))
        .collect();
    let not_exhaustive = Says::NotExhaustive("shop/billing/extra".to_owned());
    let jobs = Says::MatchesNothing("jobs".to_owned());
    let api = Says::NotExhaustive("shop/sales/api".to_owned());
    assert_eq!(
        found,
        [
            (2, "shop/*", &jobs),
            (2, "team-billing", &not_exhaustive),
            (2, "team-sales", &api),
            (2, "team-sales", &Says::SameName),
            (8, "team-sales", &Says::SameName),
        ]
    );
    let refused: Vec<&str> = made
        .refused
        .iter()
        .map(|(rule, _)| rule.rule.id.as_str())
        .collect();
    assert_eq!(refused, ["team-sales/publishes", "team-sales/reads"]);
    assert!(made.units.iter().all(|unit| unit.name != "team-sales"));
}

/// Peers written as an array may not load each other, peers in a table's `open` may; and an exhaustive unit's child named by its `except` needs no layer.
///
/// Scenario: `app` has the layers `api`, the peers `orders` and `billing`, and `core`, and is exhaustive but for `tests`; `lib` has the open peers `a` and `b` over `c`, and is open.
///
/// Expected behavior:
/// - `app/layers/orders` forbids `billing` and `api`, and `app/layers/billing` `orders` and `api`; `lib/layers/a` forbids nothing, so makes no rule, and `lib/layers/c` forbids both;
/// - the one finding is `app`'s module `app/extra`, on no layer and not excepted; `app/tests` is excepted.
#[test]
fn peers_in_an_array_are_forbidden_each_other_and_an_excepted_child_needs_no_layer() {
    let paths = [
        "app/__init__.py",
        "app/api.py",
        "app/billing/pay.py",
        "app/core/base.py",
        "app/extra.py",
        "app/orders/order.py",
        "app/tests/test_order.py",
        "lib/a.py",
        "lib/b.py",
        "lib/c.py",
    ];
    let peers = texts(4, &["orders", "billing"]);
    let app = table(
        2,
        &[
            ("match", text("app")),
            (
                "layers",
                Value::List(vec![(4, text("api")), (4, peers), (4, text("core"))]),
            ),
            (
                "exhaustive",
                Value::Table(table(5, &[("except", texts(6, &["tests"]))])),
            ),
        ],
    );
    let open = Value::Table(table(9, &[("open", texts(10, &["a", "b"]))]));
    let lib = table(
        8,
        &[
            ("match", text("lib")),
            ("layers", Value::List(vec![(9, open), (9, text("c"))])),
            ("open", Value::Boolean(true)),
        ],
    );
    let declarations = read(&top(vec![app, lib]), "ordy.toml").unwrap();

    let made = resolve(&declarations, &paths);

    let forbidden: Vec<(&str, String)> = made
        .rules
        .iter()
        .filter(|rule| rule.rule.id.contains("/layers/"))
        .filter_map(|rule| {
            let Form::Forbid { to, .. } = &rule.rule.form else {
                return None;
            };
            Some((rule.rule.id.as_str(), to.to_string()))
        })
        .collect();
    assert_eq!(
        forbidden,
        [
            (
                "app/layers/billing",
                "unit:app/api union unit:app/orders".to_owned()
            ),
            (
                "app/layers/core",
                "unit:app/api union unit:app/orders union unit:app/billing".to_owned()
            ),
            (
                "app/layers/orders",
                "unit:app/api union unit:app/billing".to_owned()
            ),
            ("lib/layers/c", "unit:lib/a union unit:lib/b".to_owned()),
        ]
    );
    let found: Vec<(&str, &Says)> = made
        .found
        .iter()
        .map(|found| (found.code.as_str(), &found.says))
        .collect();
    assert_eq!(
        found,
        [("app", &Says::NotExhaustive("app/extra".to_owned()))]
    );
}

/// The mechanisms that a `[[units]]` names for each kind of its structural rules are those that its rules of that kind follow, and every mechanism where it names none.
///
/// Scenario: `shop/*` with the layers `api` over `domain` names `import statement` for its layers and `parent package` for what its units read.
///
/// Expected behavior:
/// - `sales/layers/domain` follows `import statement` alone and `sales/reads` `parent package` alone;
/// - `sales/publishes` names none, and follows every mechanism.
#[test]
fn the_mechanisms_of_each_kind_of_structural_rule_are_those_that_its_units_name() {
    let mechanisms = Value::Table(table(
        5,
        &[
            ("layers", texts(6, &["import statement"])),
            ("reads", texts(7, &["parent package"])),
        ],
    ));
    let units = table(
        2,
        &[
            ("match", text("shop/*")),
            ("layers", texts(4, &["api", "domain"])),
            ("mechanisms", mechanisms),
        ],
    );
    let declarations = read(&top(vec![units]), "ordy.toml").unwrap();

    let made = resolve(&declarations, &PATHS);

    let followed = |id: &str| -> Vec<String> {
        let rule = made.rules.iter().find(|rule| rule.rule.id == id).unwrap();
        rule.rule.followed.labels().map(str::to_owned).collect()
    };
    assert_eq!(followed("sales/layers/domain"), ["import statement"]);
    assert_eq!(followed("sales/reads"), ["parent package"]);
    assert_eq!(followed("sales/publishes"), Vec::<String>::new());
}

/// A `[[units]]` whose match is no path, whose name has more `*` than its match, or whose layer is no path inside its unit is refused at its line, with what to write.
///
/// Scenario: one key at fault at a time, in a `[[units]]` of line 2; then a match with `**` that reads two paths up and three.
///
/// Expected behavior:
/// - each is refused at the line of its key, with the words of its fault;
/// - a key of its `when` that it does not hold is refused by its path, with the nearest;
/// - of `shop/**/api`, whose shallowest unit is `shop/api`, `**` standing for no part, `../..` is read and `../../..`, above the top, is refused.
#[test]
fn a_units_table_at_fault_is_refused_at_its_line() {
    let refused = |keys: &[(&str, Value)]| {
        read(&top(vec![table(2, keys)]), "ordy.toml")
            .map_or_else(|fault| fault.to_string(), |_| String::new())
    };

    let faults = [
        refused(&[("match", text("unit:shop"))]),
        refused(&[("match", text("shop/*")), ("name", text("*-*"))]),
        refused(&[
            ("match", text("shop/*")),
            ("layers", texts(4, &["../kernel"])),
        ]),
        refused(&[
            ("match", text("shop/*")),
            (
                "when",
                Value::Table(table(4, &[("layer", text("mentioned"))])),
            ),
        ]),
        refused(&[
            ("match", text("shop/**/api")),
            ("reads", texts(4, &["../..", "../../.."])),
        ]),
    ];

    assert_eq!(
        faults,
        [
            "Line 3: `match` holds `unit:shop`, which is no path. Write the folders or the modules of the units by their paths, with `*` for any part.",
            "Line 4: `name` holds `*-*`, which has more `*` than its match or an empty part. Write a `*` for each `*` of the match that the name takes, in their order.",
            "Line 4: `../kernel` is no path inside its unit. Write a path from the unit's folder, with no `//`, `..` or `*`.",
            "Line 5: No key of a unit's `when` is `units[1].when.layer`. The nearest is `units[1].when.layers`.",
            "Line 4: `units[1].reads` holds `../../..`, which is refused at its byte 0: a path climbs above the codebase's top. Write a path of the codebase, from its top with `//`.",
        ]
    );
}

/// An entry of `publishes` that is a table of `path` and `to` is read as a grant of its path to its `to` alone, and one whose `to` names a file, or lacks, is refused at its line.
///
/// Scenario: `shop/*` publishes `domain` to `../billing`, on the head of `PATHS`; then one entry's `to` is `../util.py`, a set of no units, or missing, and another entry holds a key that it does not hold.
///
/// Expected behavior:
/// - read, `sales/publishes` grants the files of `sales/domain` to those of `billing`, and the entry's grants are, for `billing` and `sales`, which hold a `domain`, its `to`'s source files outside the unit to its `path`; `util` holds none, and has none;
/// - a `to` of a module's file, and a `to` of `kind:source`, are refused at the line of the `to`, with what to write;
/// - an entry without `to` is refused for it, and a key that it does not hold by its path, with the nearest.
#[test]
fn an_entry_of_publishes_with_a_to_is_a_grant_and_a_to_of_a_file_is_refused() {
    let entry = |to: Option<Value>, line: u32| {
        let mut keys = vec![("path", text("domain"))];
        keys.extend(to.map(|to| ("to", to)));
        Value::Table(table(line, &keys))
    };
    let units = |value: Value| {
        top(vec![table(
            2,
            &[
                ("match", text("shop/*")),
                ("publishes", Value::List(vec![(4, value)])),
            ],
        )])
    };

    let declarations = read(
        &units(entry(Some(texts(6, &["../billing"])), 4)),
        "ordy.toml",
    )
    .unwrap();
    let made = resolve(&declarations, &PATHS);
    let refused = |value: Value| {
        read(&units(value), "ordy.toml").map_or_else(|fault| fault.to_string(), |_| String::new())
    };
    let faults = [
        refused(entry(Some(text("../util.py")), 4)),
        refused(entry(Some(text("kind:source")), 4)),
        refused(entry(None, 4)),
        refused(Value::Table(table(
            4,
            &[
                ("path", text("domain")),
                ("to", text("..")),
                ("tos", text("..")),
            ],
        ))),
    ];

    let publishes = made
        .rules
        .iter()
        .find(|rule| rule.rule.id == "sales/publishes")
        .unwrap();
    let Form::Forbid { granted, .. } = &publishes.rule.form else {
        panic!("{publishes:?}");
    };
    let granted: Vec<(String, String)> = granted
        .iter()
        .map(|grant| (grant.path.to_string(), grant.to.to_string()))
        .collect();
    assert_eq!(
        granted,
        [(
            "//shop/sales/domain".to_owned(),
            "//shop/billing".to_owned()
        )]
    );
    let grants: Vec<(&str, String, String)> = made
        .grants
        .iter()
        .map(|grant| {
            (
                grant.unit.as_str(),
                grant.from.to_string(),
                grant.to.to_string(),
            )
        })
        .collect();
    assert_eq!(grants.len(), 2, "{grants:?}");
    assert_eq!(
        grants[1],
        (
            "sales",
            "(//shop/billing except unit:sales) intersect kind:source".to_owned(),
            "//shop/sales/domain".to_owned()
        )
    );
    assert_eq!(
        faults,
        [
            "Line 6: `to` holds `../util.py`, which names no unit and no folder. Write a folder's path or `unit:` and a name, never a file's path.",
            "Line 6: `to` holds `kind:source`, which names no unit and no folder. Write a folder's path or `unit:` and a name, never a file's path.",
            "Line 4: an entry of a unit's `publishes` states no `to`, which it must hold.",
            "Line 7: No key of an entry of a unit's `publishes` is `units[1].publishes.tos`. The nearest is `units[1].publishes.to`.",
        ]
    );
}
