// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each table of a case read closed, and each rule and set that names a member where none is in hand, planted in the planted case.

use model::Model;

use super::given::{pages, planted};
use crate::case::checked;

/// Each key that no reader takes, planted in one table of the planted case:
/// the text that it follows, the key's line, and the line of the failure.
const UNKNOWN: [(&str, &str, usize); 8] = [
    ("```toml layer-1", "mode = \"hold\"", 4),
    (
        "certain = [[\"a.py\", \"b.py\"], [\"b.py\", \"c.py\"]]",
        "when = \"at-import\"",
        7,
    ),
    (
        "rule = \"a-reaches-no-c\"\non = \"tree\"",
        "mode = \"hold\"",
        17,
    ),
    (
        "on = \"tree\"\nselector = { reach = [\"a.py\"] }",
        "within = \"tree\"",
        25,
    ),
    ("waits_for = [\"graph.md 2.6\"]", "mode = \"hold\"", 30),
    ("answer = \"a sketch\"", "shell = \"bash\"", 37),
    ("certainty = \"certain\"", ", line = 7", 19),
    ("subject = [\"a.py\"]", "grain = \"units\"", 12),
];

/// Each table of a case is read closed: a key that no reader takes is a failure at its line.
///
/// Scenario: the members are the plants of `UNKNOWN`, in this file: a key added to the first layer's top table, to a graph, to a judgment, to a set, to the second layer's top table and to a command, each on a line of its own after the text it names; a key added inside a breach, after its certainty; and `grain` added to a rule, whose grain its subject's sort gives.
///
/// Expected behavior:
/// - each plant gives one failure, at its line, which names the key as no key of its table.
#[test]
fn each_table_of_a_case_is_read_closed() {
    for (after, key, line) in UNKNOWN {
        let planted = if key.starts_with(',') {
            planted(after, &format!("{after}{key}"))
        } else {
            planted(after, &format!("{after}\n{key}"))
        };
        let name = key.trim_start_matches(", ").split_once(' ').unwrap().0;

        let found = checked("planted.md", &planted, &Model, &pages())
            .err()
            .unwrap_or_default();

        assert_eq!(
            found,
            [format!(
                "planted.md:{line}: `{name}` is no key of this table."
            )],
            "{key}"
        );
    }
}

/// A rule or a set that names the member in hand where none is is a failure, never a pass.
///
/// Scenario: the planted rule's subject is made `self`; then the planted set's selector is made the reach of `self`.
///
/// Expected behavior:
/// - the rule fails at its judgment's line, 15, as judged on no graph;
/// - the set fails at its files' line, 25, as naming no set.
#[test]
fn a_rule_or_a_set_that_names_no_member_in_hand_is_a_failure() {
    let rule = planted(r#"subject = ["a.py"]"#, r#"subject = "self""#);
    let set = planted(
        r#"selector = { reach = ["a.py"] }"#,
        r#"selector = { reach = "self" }"#,
    );

    let failed = |text: &str| {
        checked("planted.md", text, &Model, &pages())
            .err()
            .unwrap_or_default()
    };

    assert_eq!(
        failed(&rule),
        [
            "planted.md:15: The implementation judged no graph: the rule holds `self` or `siblings(self)` where no member is in hand."
        ]
    );
    assert_eq!(
        failed(&set),
        [
            "planted.md:25: The implementation names no set: the selector holds `self` or `siblings(self)` where no member is in hand."
        ]
    );
}
