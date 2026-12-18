// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the units of one match cost to make where it makes many: their names are held once, and lent to each unit's rules (13.7 of `docs/spec/rules.md`).

use ordy_declarations::{Value, read, resolve};

use super::{table, text, texts, top};

/// How many units the match makes.
const UNITS: usize = 16_000;

/// The names of a match's units, which the rules of `levels` ask for each unit, are held once, so that making many units costs what they are and not a copy of every name for each.
///
/// Scenario: `shop/*`, open, matches 16,000 modules, `m00000.py` to `m15999.py`, with `m00001` on a level above `m00000`. Making them with a copy of the names for each unit would copy 256 million names, which the test's four seconds do not allow.
///
/// Expected behavior:
/// - the match makes 16,000 units;
/// - the one rule is `m00000/levels`, of the unit on the lower level, and nothing is found.
#[test]
fn the_names_of_the_many_units_of_one_match_are_held_once() {
    let paths: Vec<String> = (0..UNITS).map(|at| format!("shop/m{at:05}.py")).collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let document = top(vec![table(
        2,
        &[
            ("match", text("shop/*")),
            ("open", Value::Boolean(true)),
            ("levels", texts(5, &["m00001", "m00000"])),
        ],
    )]);

    let made = resolve(&read(&document, "ordy.toml").unwrap(), &paths);

    let rules: Vec<&str> = made
        .rules
        .iter()
        .map(|declared| declared.rule.id.as_str())
        .collect();
    assert_eq!(made.units.len(), UNITS);
    assert_eq!(rules, ["m00000/levels"]);
    assert_eq!(made.found, []);
}
