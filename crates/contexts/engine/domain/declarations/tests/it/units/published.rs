// SPDX-License-Identifier: MIT OR Apache-2.0
//! An entry of a unit's `publishes` that is a table of `path` and `to`: the grant that it makes, and the refusals of its `to` (13.5, 13.12 of `docs/spec/rules.md`, section 5 of `docs/spec/documents.md`).

use ordy_declarations::{Value, read, resolve};
use rules::Form;

use super::{PATHS, table, text, texts, top};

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
