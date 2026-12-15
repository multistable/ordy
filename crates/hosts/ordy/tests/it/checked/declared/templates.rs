// SPDX-License-Identifier: MIT OR Apache-2.0
//! A template of the root file, read by the program: the rules that it gives each unit, each named by its unit and declared at its table's line, what of it names nothing told once at its own lines, in a record that the program's own reader takes; and a `[[units]]` that states a key of its template refused (section 14 of `docs/spec/rules.md`, sections 3 and 5 of `docs/spec/documents.md`).

use formats::Verdict;

use super::Room;
use crate::checked::recorded;

/// The tree: `sales`, whose domain names its api, and `billing`, whose domain names nothing.
const TREE: [(&str, &str); 7] = [
    ("shop/__init__.py", ""),
    ("shop/sales/__init__.py", ""),
    ("shop/sales/api.py", ""),
    ("shop/sales/domain.py", "from shop.sales import api\n"),
    ("shop/billing/__init__.py", ""),
    ("shop/billing/api.py", ""),
    ("shop/billing/domain.py", ""),
];

/// A root file whose template `context`, named on line 5, reads `..`, has the layers `api` and `ghost`, gives `api.py` to `../billing` alone on line 8, and at line 10 a forbid of `domain.py` to `api.py`, applied by `shop/*`.
const CONFIGURATION: &str = "\
[[units]]
match = \"shop/*\"
template = \"context\"

[templates.context]
reads = [\"..\"]
layers = [\"api\", \"ghost\"]
publishes = [{ path = \"api.py\", to = [\"../billing\"] }]

[[templates.context.forbid]]
id = \"domain-names-no-api\"
from = \"domain.py\"
to = \"api.py\"
direct = true
";

/// A template's rule is judged for each unit, by `<unit>/<id>`, declared at the line of its table's header; its layer that no unit holds, and its entry that no unit uses, are each told once, of the matches of the `[[units]]` that apply it, at the template's line and the entry's; and the record is read back by the program's own reader.
///
/// Scenario: a repository of `TREE` declares `CONFIGURATION`, and the check is asked as a record.
///
/// Expected behavior:
/// - `sales/domain-names-no-api` is broken and `billing/domain-names-no-api` kept, each declared at `ordy.toml` line 10;
/// - the findings of the declarations are `matches_nothing` of `//shop/*` naming `//shop/*/ghost` at line 5, and `unused` of `//shop/*` naming `//shop/*/api.py` at line 8, once each.
#[test]
fn a_template_s_rules_and_findings_are_read_back_from_the_record() {
    let room = Room::changed("declared-templates", &TREE).unwrap();

    let printed = room.under(CONFIGURATION).unwrap();

    let record = recorded(&printed).unwrap();
    let given: Vec<(&str, Verdict, Option<u64>)> = record
        .rules
        .items()
        .iter()
        .filter(|rule| rule.id.ends_with("/domain-names-no-api"))
        .map(|rule| {
            (
                rule.id.as_str(),
                rule.verdict,
                rule.declared.as_ref().map(|at| at.line),
            )
        })
        .collect();
    assert_eq!(
        given,
        [
            ("billing/domain-names-no-api", Verdict::Kept, Some(10)),
            ("sales/domain-names-no-api", Verdict::Broken, Some(10))
        ]
    );
    let mut found: Vec<(&str, &str, Option<&str>, u64)> = record
        .declarations
        .iter()
        .map(|found| {
            (
                found.says.as_str(),
                found.code.as_str(),
                found.name.as_deref(),
                found.declared.line,
            )
        })
        .collect();
    found.sort_unstable();
    assert_eq!(
        found,
        [
            ("matches_nothing", "//shop/*", Some("//shop/*/ghost"), 5),
            ("unused", "//shop/*", Some("//shop/*/api.py"), 8),
        ]
    );
}

/// A key that a `[[units]]` states beside its template's is refused, by its path, at its line.
///
/// Scenario: `shop/*` states `layers = ["api.py"]`, on line 3, and applies `context`, whose `layers` are `["domain.py"]`.
///
/// Expected behavior:
/// - the check exits `6`, refused `invalid_configuration` at `ordy.toml` line 3, its words naming `units[1].layers` and the template.
#[test]
fn a_key_that_a_units_states_beside_its_template_s_is_refused() {
    let room = Room::changed("declared-templates-twice", &TREE).unwrap();
    let configuration = "[[units]]\nmatch = \"shop/*\"\nlayers = [\"api.py\"]\ntemplate = \"context\"\n\n[templates.context]\nlayers = [\"domain.py\"]\n";

    let printed = room.under(configuration).unwrap();

    let line = String::from_utf8_lossy(&printed.stdout);
    assert_eq!(printed.status.code(), Some(6), "{line}");
    assert!(line.contains("\"invalid_configuration\""), "{line}");
    assert!(line.contains("\"line\":\"3\""), "{line}");
    assert!(
        line.contains("`units[1].layers` is stated by the template `context` too"),
        "{line}"
    );
}

/// What a finding of a template's rule says, read back from the record: a rule whose one text of `from` names nothing is told to take the key out, and the rule; and a rule with no member in any unit says so, of the template's units.
///
/// Scenario: `shop/*` applies a template, open, whose forbid `lone`, at line 8, is from `ghost` alone, which no unit holds, and whose forbid `tested`, at line 13, is from `tests/test_*.py`, test files that a rule of source files does not judge.
///
/// Expected behavior:
/// - `//shop/*/ghost` matches nothing, of `//shop/*`, at line 8, with the fix that takes its key out, and the rule where the key is its `from`, `to` or `members`;
/// - `tested` and `lone` have no member, each told once at its line, with no name, in the words of a template's rule.
#[test]
fn a_template_s_rule_s_findings_say_what_to_write() {
    let tree = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/api.py", ""),
        ("shop/sales/tests/test_api.py", ""),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/api.py", ""),
    ];
    let room = Room::changed("declared-templates-words", &tree).unwrap();
    let configuration = "[[units]]\nmatch = \"shop/*\"\ntemplate = \"context\"\n\n[templates.context]\nopen = true\n\n[[templates.context.forbid]]\nid = \"lone\"\nfrom = \"ghost\"\nto = \"api.py\"\n\n[[templates.context.forbid]]\nid = \"tested\"\nfrom = \"tests/test_*.py\"\nto = \"api.py\"\n";

    let printed = room.under(configuration).unwrap();

    let record = recorded(&printed).unwrap();
    let mut found: Vec<(Option<&str>, u64, &str, &str)> = record
        .declarations
        .iter()
        .map(|found| {
            (
                found.name.as_deref(),
                found.declared.line,
                found.message.as_str(),
                found.fix.as_str(),
            )
        })
        .collect();
    found.sort_unstable();
    let none = |id: &str| {
        format!(
            "The rule `{id}` that a template gives the units of `//shop/*` has no member in any of them: its first set names no file that it judges."
        )
    };
    let judges = "Name files that the rule judges: source files alone, unless it states `tests = true` or a `universe`.";
    let (lone, tested) = (none("lone"), none("tested"));
    assert_eq!(
        found,
        [
            (None, 8, lone.as_str(), judges),
            (None, 13, tested.as_str(), judges),
            (
                Some("//shop/*/ghost"),
                8,
                "`//shop/*/ghost`, of a rule that a template gives the units of `//shop/*`, names nothing in any of them.",
                "Name a file or a folder that a unit of the template holds, by its path from the unit, or a unit that a `[[units]]` declares, or take its key out, since it is the key's one text, and the rule too where that key is its `from`, `to` or `members`."
            ),
        ]
    );
}
