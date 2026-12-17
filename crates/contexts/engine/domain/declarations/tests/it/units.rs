// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `[[units]]` read, and resolved on a head's paths: its units and their names, the module units, the layers, the structural rules and the findings of the declarations, what many units of one match cost to make, and what their grants cost to weigh (section 13 of `docs/spec/rules.md`, section 3 of `docs/spec/documents.md`).

use ordy_declarations::{Entry, Found, Of, Says, Table, Value, read, resolve};
use rules::Form;

mod many;
mod named;
mod published;
mod weighed;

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
/// - each finding is about the table, by its match from the top with `//`, since no rule is its subject: `jobs` matches nothing, `team-billing`'s child `//shop/billing/extra` and `team-sales`'s module `//shop/sales/api.py`, by its file, are not exhaustive, and `unit:team-sales` has the same name twice, at each table's line;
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
        .map(
            |Found {
                 place, code, says, ..
             }| (place.line, code.as_str(), says),
        )
        .collect();
    let not_exhaustive = Says::NotExhaustive("//shop/billing/extra".to_owned());
    let jobs = Says::MatchesNothing(Of::Layer, "//shop/*/jobs".to_owned());
    let api = Says::NotExhaustive("//shop/sales/api.py".to_owned());
    let same = Says::SameName("unit:team-sales".to_owned());
    assert_eq!(
        found,
        [
            (2, "//shop/*", &jobs),
            (2, "//shop/*", &not_exhaustive),
            (2, "//shop/*", &api),
            (2, "//shop/*", &same),
            (8, "//shop/util", &same),
        ]
    );
    let refused: Vec<&str> = made
        .refused
        .iter()
        .map(|refused| refused.declaration.rule.id.as_str())
        .collect();
    assert_eq!(refused, ["team-sales/publishes", "team-sales/reads"]);
    assert!(made.units.iter().all(|unit| unit.name != "team-sales"));
}

/// What a finding of a `[[units]]` echoes is written in its canonical form, from the top with `//`: a match as it is, a text read from each unit's folder from the match's path, each part with a `*` standing for one part, and a level's name as a unit (2.4 of `docs/spec/record.md`).
///
/// Scenario: on the head of `PATHS`, `shop/*` has the layer `jobs`, reads `../kernel` and `ghost`, and stands on the levels `sales` and `ghost`; a second `[[units]]` matches `nowhere/*`, written from the top with `//`.
///
/// Expected behavior:
/// - in the order of their places, then of their keys and patterns: the layer `//shop/*/jobs`, the level `unit:ghost`, the reads `//shop/*/ghost` and `//shop/kernel`, which climbs above the part that `*` stands for, and the match that names nothing, `//nowhere/*`.
#[test]
fn what_a_units_finding_echoes_is_written_from_the_top() {
    let shop = table(
        2,
        &[
            ("match", text("shop/*")),
            ("layers", texts(4, &["jobs"])),
            ("reads", texts(5, &["../kernel", "ghost"])),
            ("levels", texts(6, &["sales", "ghost"])),
        ],
    );
    let nowhere = table(
        9,
        &[
            ("match", text("//nowhere/*")),
            ("open", Value::Boolean(true)),
        ],
    );
    let declarations = read(&top(vec![shop, nowhere]), "ordy.toml").unwrap();

    let made = resolve(&declarations, &PATHS);

    let echoed: Vec<&str> = made
        .found
        .iter()
        .filter_map(|found| match &found.says {
            Says::MatchesNothing(_, pattern) => Some(pattern.as_str()),
            Says::NotExhaustive(_)
            | Says::SameName(_)
            | Says::Unused { .. }
            | Says::Overridden { .. }
            | Says::NotAUnit(_)
            | Says::Outside(..)
            | Says::OverLimit(_) => None,
        })
        .collect();
    assert_eq!(
        echoed,
        [
            "//shop/*/jobs",
            "unit:ghost",
            "//shop/*/ghost",
            "//shop/kernel",
            "//nowhere/*",
        ]
    );
}

/// Peers written as an array may not load each other, peers in a table's `open` may; and an exhaustive unit's child named by its `except` needs no layer.
///
/// Scenario: `app` has the layers `api`, the peers `orders` and `billing`, and `core`, and is exhaustive but for `tests`; `lib` has the open peers `a` and `b` over `c`, and is open.
///
/// Expected behavior:
/// - `app/layers/orders` forbids `billing` and `api`, and `app/layers/billing` `orders` and `api`; `lib/layers/a` forbids nothing, so makes no rule, and `lib/layers/c` forbids both;
/// - the one finding is `app`'s module `//app/extra.py`, echoed by its file, on no layer and not excepted, about the table `//app`; `app/tests` is excepted.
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
        [("//app", &Says::NotExhaustive("//app/extra.py".to_owned()))]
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

/// A unit's layer is resolved within the unit alone: a unit that lacks it makes no rule of it, though another declaration makes a unit of that layer's name.
///
/// Scenario: on the head of `PATHS`, `shop/*` has the layers `domain` over `jobs`, which no unit holds; a second `[[units]]` matches `shop/billing/extra` and names it `sales/jobs`, the name that `sales`'s layer would have.
///
/// Expected behavior:
/// - no rule `sales/layers/jobs` or `billing/layers/jobs` is made, and `jobs` matches nothing in `shop/*`.
#[test]
fn a_layer_that_a_unit_lacks_is_resolved_within_the_unit_alone() {
    let shop = table(
        2,
        &[
            ("match", text("shop/*")),
            ("layers", texts(4, &["domain", "jobs"])),
            ("open", Value::Boolean(true)),
        ],
    );
    let other = table(
        7,
        &[
            ("match", text("shop/billing/extra")),
            ("name", text("sales/jobs")),
            ("open", Value::Boolean(true)),
        ],
    );
    let declarations = read(&top(vec![shop, other]), "ordy.toml").unwrap();

    let made = resolve(&declarations, &PATHS);

    let layered: Vec<&str> = made
        .rules
        .iter()
        .map(|rule| rule.rule.id.as_str())
        .filter(|id| id.contains("/layers/"))
        .collect();
    assert_eq!(layered, Vec::<&str>::new());
    let jobs = Says::MatchesNothing(Of::Layer, "//shop/*/jobs".to_owned());
    assert!(
        made.found.iter().any(|found| found.says == jobs),
        "{:?}",
        made.found
    );
}
