// SPDX-License-Identifier: MIT OR Apache-2.0
//! The freezing's own readings: what a module expression covers, and the levels that a group of forbids forms.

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
