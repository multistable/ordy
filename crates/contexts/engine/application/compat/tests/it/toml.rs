// SPDX-License-Identifier: MIT OR Apache-2.0
//! The contracts of a `pyproject.toml`'s table, read as those of the INI form are (2.6 and 2.8 of `docs/spec/compat.md`).

use std::collections::BTreeMap;

use graph::{Graph, Head};
use ordy_compat::{Given, InTurn, check_modules, options};
use ports::{Tool, Value};

use super::cases::{Listed, built};

/// Returns `texts` as a list of a tool's table.
fn list(texts: &[&str]) -> Value {
    Value::List(
        texts
            .iter()
            .map(|text| Value::Text((*text).to_owned()))
            .collect(),
    )
}

/// Returns a contract of a tool's table, from its keys and values.
fn table(entries: &[(&str, Value)]) -> Value {
    Value::Table(
        entries
            .iter()
            .map(|(key, value)| ((*key).to_owned(), value.clone()))
            .collect(),
    )
}

/// A `pyproject.toml`'s contracts are judged as the same contracts written in the INI form, each under its id or the slug of its name.
///
/// Scenario: a graph whose `shop.db` imports `shop.web`; a tool's table with `root_package` `shop`, `include_external_packages` the boolean `false`, and two contracts: `Layered shop`, with no id, `shop.web` above `shop.db`, and one with the id `no-db`, forbidding `shop.web` from `shop.db`; the same contracts written in the INI form, under `layered-shop` and `no-db`, with `include_external_packages = False`; and a table with no key.
///
/// Expected behavior:
/// - both read, and their reports are equal: `layered-shop` broken by the pair `shop.db` and `shop.web`, and `no-db` kept;
/// - a table with no key holds no options.
#[test]
fn a_pyproject_s_contracts_are_judged_as_the_same_contracts_in_the_ini_form() {
    let modules = Listed {
        modules: vec![
            "shop".to_owned(),
            "shop.web".to_owned(),
            "shop.db".to_owned(),
        ],
        externals: Vec::new(),
        imports: vec![("shop.db".to_owned(), "shop.web".to_owned())],
    };
    let snapshot = built(&modules);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let layered = table(&[
        ("name", Value::Text("Layered shop".to_owned())),
        ("type", Value::Text("layers".to_owned())),
        ("layers", list(&["shop.web", "shop.db"])),
    ]);
    let forbidden = table(&[
        ("id", Value::Text("no-db".to_owned())),
        ("name", Value::Text("No database".to_owned())),
        ("type", Value::Text("forbidden".to_owned())),
        ("source_modules", list(&["shop.web"])),
        ("forbidden_modules", list(&["shop.db"])),
    ]);
    let tool: Tool = BTreeMap::from([
        ("root_package".to_owned(), Value::Text("shop".to_owned())),
        (
            "include_external_packages".to_owned(),
            Value::Boolean(false),
        ),
        (
            "contracts".to_owned(),
            Value::List(vec![layered, forbidden]),
        ),
    ]);
    let ini = "[importlinter]\nroot_package = shop\ninclude_external_packages = False\n\n[importlinter:contract:layered-shop]\nname = Layered shop\ntype = layers\nlayers =\n    shop.web\n    shop.db\n\n[importlinter:contract:no-db]\nname = No database\ntype = forbidden\nsource_modules = shop.web\nforbidden_modules = shop.db\n";

    let from_toml = options(&Given::Toml(Some(tool))).unwrap().unwrap();
    let from_ini = options(&Given::Ini(ini.to_owned())).unwrap().unwrap();
    let toml_report = check_modules(&graph, &from_toml, &InTurn).unwrap();
    let ini_report = check_modules(&graph, &from_ini, &InTurn).unwrap();
    let empty = options(&Given::Toml(Some(Tool::new()))).unwrap();

    assert_eq!(toml_report, ini_report);
    let told: Vec<(&str, usize)> = toml_report
        .contracts
        .iter()
        .map(|contract| (contract.id.as_str(), contract.pairs.len()))
        .collect();
    assert_eq!(told, [("layered-shop", 1), ("no-db", 0)]);
    let pair = &toml_report.contracts[0].pairs[0];
    assert_eq!(
        (pair.importer.as_str(), pair.imported.as_str()),
        ("shop.db", "shop.web")
    );
    assert_eq!(empty, None);
}
