// SPDX-License-Identifier: MIT OR Apache-2.0
//! The freezing's own readings: what a module expression covers, the levels that a group of forbids forms, and what a `protected` contract allows of the root packages that it does not ask.

use std::collections::BTreeSet;

use super::names::covers;

/// A module expression covers each module that it names and each module below one, a `*` one part and a `**` one part or more.
///
/// Scenario: the expressions `shop.a`, `shop.*.b` and `shop.**.c` against modules at, below and beside what each names.
///
/// Expected behavior:
/// - each covers the modules that it names and those below them;
/// - none covers a module beside or above what it names.
#[test]
fn an_expression_covers_what_it_names_and_what_is_below() {
    let cases = [
        ("shop.a", "shop.a", true),
        ("shop.a", "shop.a.x", true),
        ("shop.a", "shop.ab", false),
        ("shop.a", "shop", false),
        ("shop.*.b", "shop.x.b", true),
        ("shop.*.b", "shop.x.b.y", true),
        ("shop.*.b", "shop.x.y.b", false),
        ("shop.**.c", "shop.x.c", true),
        ("shop.**.c", "shop.x.y.c", true),
        ("shop.**.c", "shop.c", false),
    ];

    let wrong: BTreeSet<(&str, &str)> = cases
        .iter()
        .filter(|(expression, module, held)| covers(expression, module) != *held)
        .map(|(expression, module, _)| (*expression, *module))
        .collect();

    assert_eq!(wrong, BTreeSet::new());
}

/// A `protected` contract allows each root package of the file that it does not ask, with the modules below it, and no other contract changes.
///
/// Scenario: in a file whose root packages are `app` and `lib`, a `protected` contract of `app.core` that asks `app` and allows `app.a`; the same written with `as_packages = False`; and a `forbidden` contract that asks `app`.
///
/// Expected behavior:
/// - the first allows `app.a` and `lib`; the second `app.a`, `lib` and `lib.**`;
/// - the `forbidden` contract keeps its options.
#[test]
fn a_protected_contract_allows_each_root_package_that_it_does_not_ask() {
    use super::frozen::{Contract, Kind, lines};
    use crate::ini::Text;

    let made = |kind: Kind, alone: bool| {
        let mut options = vec![
            ("protected_modules", lines(["app.core".to_owned()])),
            ("allowed_importers", lines(["app.a".to_owned()])),
        ];
        if alone {
            options.push(("as_packages", Text::One("False".to_owned())));
        }
        Contract {
            id: "guard".to_owned(),
            kind,
            options,
            ignores: Vec::new(),
            words: (None, None),
            rules: vec!["guard".to_owned()],
            units: Vec::new(),
            place: rules::Place {
                file: "ordy.toml".to_owned(),
                line: 1,
            },
            point: None,
            roots: BTreeSet::from(["app".to_owned()]),
            sources: false,
            external: BTreeSet::new(),
        }
    };
    let allowed = |contract: &Contract| -> Vec<String> {
        contract
            .options
            .iter()
            .filter(|(key, _)| *key == "allowed_importers")
            .flat_map(|(_, value)| match value {
                Text::Lines(items) => items.iter().map(|(_, item)| item.clone()).collect(),
                Text::One(_) => Vec::new(),
            })
            .collect()
    };
    let mut contracts = [
        made(Kind::Protected, false),
        made(Kind::Protected, true),
        made(Kind::Forbidden, false),
    ];
    let roots = BTreeSet::from(["app".to_owned(), "lib".to_owned()]);

    super::roots::allowed(&mut contracts, &roots);

    assert_eq!(
        contracts.iter().map(allowed).collect::<Vec<_>>(),
        [
            vec!["app.a", "lib"],
            vec!["app.a", "lib", "lib.**"],
            vec!["app.a"]
        ]
    );
}
