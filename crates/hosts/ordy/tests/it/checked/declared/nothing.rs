// SPDX-License-Identifier: MIT OR Apache-2.0
//! What of a declared rule matches nothing: each pattern that names no file and the rule that names none fail the check, each named in its canonical form, and a subject of no path, unit or kind never matches nothing.

use formats::Verdict;

use super::Room;
use crate::checked::recorded;

/// What of a declared rule matches nothing fails the check whatever the rule's mode, each such finding at the rule's line, and every rule is judged all the same (12.11 of `docs/spec/rules.md`).
///
/// Scenario: a change makes `shop/a.py` import `shop.b`. `ordy.toml` declares, all in `mode = "report"`, a rule at line 1 whose second set names `shop/gone.py`, which is not there, beside `shop/b.py`; and one at line 7 whose members are `shop/lost`, which is not there either, and which names the unit `shop`. Then the first rule alone is declared with no such path.
///
/// Expected behavior:
/// - the first check exits `4`; its findings of the declarations are one of the path `shop/gone.py` at line 1, and one each of the path `shop/lost`, of the unit `shop` and of the rule with no member at line 7, each `matches_nothing`, with a message that names it and a fix, and each refusing;
/// - each names its pattern in its canonical form, a path from the top with `//`, `//shop/gone.py` and `//shop/lost`, and `unit:shop`, and the rule's own names none;
/// - both its rules are judged, the first broken by the import;
/// - the second check exits `0` with no such finding.
#[test]
fn what_of_a_declared_rule_matches_nothing_fails_the_check_and_every_rule_is_judged() {
    let room = Room::changed(
        "declared-nothing",
        &[
            ("shop/__init__.py", ""),
            ("shop/a.py", "import shop.b\n"),
            ("shop/b.py", ""),
        ],
    )
    .unwrap();
    let first = |to: &str| {
        format!(
            "[[forbid]]\nid = \"first\"\nfrom = \"shop/a.py\"\nto = {to}\nmode = \"report\"\n\n"
        )
    };
    let lost = "[[acyclic]]\nid = \"second\"\nmembers = [\"shop/lost\", \"unit:shop\"]\nmode = \"report\"\n";

    let printed = room
        .under(&format!(
            "{}{lost}",
            first("[\"shop/b.py\", \"shop/gone.py\"]")
        ))
        .unwrap();
    let clean = room.under(&first("\"shop/b.py\"")).unwrap();

    assert_eq!(printed.status.code(), Some(4));
    let record = recorded(&printed).unwrap();
    let at: Vec<(&str, u64)> = record
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), found.declared.line))
        .collect();
    assert_eq!(
        at,
        [("first", 1), ("second", 7), ("second", 7), ("second", 7)]
    );
    for found in &record.declarations {
        assert_eq!(found.says, formats::MATCHES_NOTHING);
        assert!(found.refuses);
        assert_ne!(found.fix, "");
    }
    let nothing = [
        "`//shop/gone.py`",
        "`//shop/lost`",
        "`unit:shop`",
        "no member",
    ];
    let told = nothing.map(|words| {
        let told = record.declarations.iter();
        told.filter(|found| found.message.contains(words)).count()
    });
    assert_eq!(told, [1; 4], "{:?}", record.declarations);
    let mut named: Vec<Option<&str>> = record
        .declarations
        .iter()
        .map(|found| found.name.as_deref())
        .collect();
    named.sort_unstable();
    assert_eq!(
        named,
        [
            None,
            Some("//shop/gone.py"),
            Some("//shop/lost"),
            Some("unit:shop")
        ]
    );
    let verdicts: Vec<Verdict> = record
        .rules
        .items()
        .iter()
        .filter(|rule| rule.declared.is_some())
        .map(|rule| rule.verdict)
        .collect();
    assert_eq!(verdicts, [Verdict::Broken, Verdict::Kept]);
    assert_eq!(clean.status.code(), Some(0));
    assert_eq!(recorded(&clean).unwrap().declarations, []);
}

/// A rule whose subject holds `ext:` at a place of its own sign does not match nothing, whatever else it holds, and is judged; a pattern of it that matches nothing is still a finding, named in its canonical form (1.24 of `docs/spec/rules.md`, 12.11).
///
/// Scenario: `shop/clients/http.py` imports `httpx` and `shop.web`, and `tests/test_http.py` is a test file. `ordy.toml` declines both default rules and declares, one at a time, in `mode = "report"`, a forbid to `shop/web.py` from each of: `importers(ext:httpx)`; `dependents(ext:httpx)`; `importers(ext:httpx) except kind:test`; `importers(ext:httpx) except //tests`; and `importers(ext:httpx) union shop/gone/`, a path that is not there, written without `//` and with the `/` of a folder.
///
/// Expected behavior:
/// - the first four exit `0` with no finding of the declarations;
/// - the fifth exits `4` with one finding, of the path, named in its canonical form, `//shop/gone`, and none of the rule;
/// - each rule is judged and broken, by `shop/clients/http.py` loading `shop/web.py`.
#[test]
fn a_subject_with_ext_on_its_own_side_never_matches_nothing() {
    let room = Room::changed(
        "declared-external",
        &[
            ("shop/__init__.py", ""),
            ("shop/web.py", ""),
            ("shop/clients/__init__.py", ""),
            ("shop/clients/http.py", "import httpx\nimport shop.web\n"),
            ("tests/__init__.py", ""),
            ("tests/test_http.py", ""),
        ],
    )
    .unwrap();
    let declined = "decline = [\"ordy/no-cycle-at-import\", \"ordy/no-missing-import\"]\n";
    let rule = |from: &str| {
        format!(
            "{declined}[[forbid]]\nid = \"stated\"\nfrom = \"{from}\"\nto = \"shop/web.py\"\nmode = \"report\"\n"
        )
    };
    let subjects: [(&str, i32, &[&str]); 5] = [
        ("importers(ext:httpx)", 0, &[]),
        ("dependents(ext:httpx)", 0, &[]),
        ("importers(ext:httpx) except kind:test", 0, &[]),
        ("importers(ext:httpx) except //tests", 0, &[]),
        ("importers(ext:httpx) union shop/gone/", 4, &["//shop/gone"]),
    ];

    for (from, exit, named) in subjects {
        let printed = room.under(&rule(from)).unwrap();
        let record = recorded(&printed).unwrap();

        let names: Vec<Option<String>> = record
            .declarations
            .iter()
            .map(|found| found.name.clone())
            .collect();
        let verdicts: Vec<Verdict> = record
            .rules
            .items()
            .iter()
            .map(|rule| rule.verdict)
            .collect();
        let expected: Vec<Option<String>> =
            named.iter().map(|name| Some((*name).to_owned())).collect();
        assert_eq!(printed.status.code(), Some(exit), "{from}");
        assert_eq!(names, expected, "{from}");
        assert_eq!(verdicts, [Verdict::Broken], "{from}");
    }
}
