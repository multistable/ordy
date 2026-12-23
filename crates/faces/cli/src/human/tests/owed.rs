// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's owed breaches that no accept takes on, as a check's rendering lists them under the rule's counts: the first three that the record names, each its message, said to be possible where it is, and the first package's `__init__.py` that its chain goes through and that is no end of the breach, then how many more there are and how many of them the line lists.

use formats::{Outcome, Output};
use serde_json::{Map, Value, json};

use crate::render;

/// The page of the check, whose example result is rendered.
const PAGE: &str = include_str!("../../../../../../docs/spec/check.md");

/// The id of the forbid that a result owes breaches of, beside the page's two default rules.
const FORBID: &str = "shop/no-db";

/// Returns the result of the page's example of a check's result.
fn example() -> Value {
    let line = PAGE
        .lines()
        .find(|line| line.starts_with(r#"{"format_version":1,"ok":true,"command":"ordy check""#))
        .unwrap();
    serde_json::from_str::<Value>(line).unwrap()["result"].clone()
}

/// Returns a hop of a chain, from `file` to `imports`, at import and certain.
fn hop(file: &str, imports: &str) -> Value {
    json!({ "file": file, "line": 1, "imports": imports, "edge": "certain", "when": "at import", "mechanism": "import statement" })
}

/// Returns the owed breach of the rule `code` whose fingerprint is `ends`, said by `message`, its chain going through each of `files` in turn and, for a cycle, back to its first.
fn breach(code: &str, ends: [&str; 2], message: &str, files: &[&str]) -> Value {
    let chain: Vec<Value> = files.windows(2).map(|pair| hop(pair[0], pair[1])).collect();
    json!({
        "code": code, "mode": "hold", "verdict": "broken", "state": "owed",
        "message": message, "span": { "file": ends[0], "line": 1 },
        "chain": chain, "fingerprint": ends,
    })
}

/// Returns the owed breach of the cycle rule between `shop/a{at}.py` and `shop/b{at}.py`, its chain going through `shop/__init__.py` where `at` is 0.
fn cycle(at: u64) -> Value {
    let (from, to) = (format!("shop/a{at}.py"), format!("shop/b{at}.py"));
    let message = format!("{from} and {to} load each other at import.");
    let files: Vec<&str> = if at == 0 {
        vec![&from, "shop/__init__.py", &to, &from]
    } else {
        vec![&from, &to, &from]
    };
    breach("ordy/no-cycle-at-import", [&from, &to], &message, &files)
}

/// Returns the page's example result, its cycle rule owing `cycles` certain breaches, `accepted` of them accepted, and the forbid [`FORBID`] owing `forbids`, none accepted, possible those of `named` that are, the record naming `named` of them, in the order of their codes and fingerprints, as it is rendered.
fn owing(cycles: u64, accepted: u64, forbids: u64, named: &[Value]) -> String {
    let mut result = example();
    let rule = &mut result["rules"]["rules"][0];
    rule["owed"] = json!({ "certain": cycles, "possible": 0 });
    if accepted > 0 {
        rule["accepted"] = json!({ "certain": accepted, "possible": 0 });
    }
    let possible = named
        .iter()
        .filter(|found| found["verdict"] == "possibly_broken")
        .count() as u64;
    if forbids > 0 {
        let none = json!({ "certain": 0, "possible": 0 });
        let owed = json!({ "certain": forbids - possible, "possible": possible });
        let forbid = json!({ "id": FORBID, "mode": "hold", "verdict": "broken", "new": none, "owed": owed, "paid": none });
        result["rules"]["rules"]
            .as_array_mut()
            .unwrap()
            .push(forbid);
        result["rules"]["count"] = json!(3);
        result["rules"]["total"] = json!(3);
    }
    let owed = cycles + forbids;
    let count = named.len() as u64;
    result["owed"] =
        json!({ "count": count, "total": owed, "truncated": owed > count, "findings": named });
    result["unaccepted"] = json!({ "certain": owed - accepted - possible, "possible": possible });
    let outcome = Outcome::Result {
        args: Map::new(),
        result,
    };
    render(&Output::new("ordy check", outcome, Vec::new()))
}

/// A rule's owed breaches that no accept takes on are rendered under its counts, the first three that the record names, each its message and the package's `__init__.py` that its chain goes through, then how many more there are and how many of them the line lists; a rule whose owed breaches are each accepted gets no such line.
///
/// Scenario: the page's example result, its cycle rule owing six breaches, one accepted, of which the record names four, the first going through `shop/__init__.py`; then owing four, each named; five, three named; five, none named; one, not named; and two, both accepted.
///
/// Expected behavior:
/// - the first renders three `owed:` lines, the first ending `, through shop/__init__.py`, then `and 2 more; without --human 1 of them is listed`;
/// - the second ends its list with `and 1 more; without --human each is listed`;
/// - the third with `and 2 more, not shown here`;
/// - the fourth says `5 owed breaches, not shown here`, and the fifth `1 owed breach, not shown here`;
/// - the last renders no `owed:` line, and no line of more.
#[test]
fn a_rule_s_first_owed_breaches_are_rendered_and_how_many_more() {
    let named = |many: u64| (0..many).map(cycle).collect::<Vec<Value>>();
    let (some, each, three) = (
        owing(6, 1, 0, &named(4)),
        owing(4, 0, 0, &named(4)),
        owing(5, 0, 0, &named(3)),
    );
    let (none, one, accepted) = (
        owing(5, 0, 0, &[]),
        owing(1, 0, 0, &[]),
        owing(2, 2, 0, &[]),
    );

    let lines = "  ordy/no-cycle-at-import: 1 new, 6 owed (1 accepted), 0 paid
    owed: shop/a0.py and shop/b0.py load each other at import, through shop/__init__.py
    owed: shop/a1.py and shop/b1.py load each other at import
    owed: shop/a2.py and shop/b2.py load each other at import
    and 2 more; without --human 1 of them is listed
  ordy/no-missing-import:";
    assert!(some.contains(lines), "{some}");
    let last = "owed: shop/a2.py and shop/b2.py load each other at import\n";
    let all = format!("{last}    and 1 more; without --human each is listed\n");
    assert!(each.contains(&all), "{each}");
    let left = format!("{last}    and 2 more, not shown here\n");
    assert!(three.contains(&left), "{three}");
    let five =
        "  ordy/no-cycle-at-import: 1 new, 5 owed, 0 paid\n    5 owed breaches, not shown here\n";
    assert!(none.contains(five), "{none}");
    assert!(
        one.contains("1 owed, 0 paid\n    1 owed breach, not shown here\n"),
        "{one}"
    );
    assert!(
        !accepted.contains("    owed:") && !accepted.contains(" more"),
        "{accepted}"
    );
    let counts = "2 owed (2 accepted), 0 paid\n  ordy/no-missing-import:";
    assert!(accepted.contains(counts), "{accepted}");
}

/// A package's `__init__.py` that is an end of the breach is never the file that its line says the chain goes through, wherever the chain reaches it: the two members of a cycle, and the member and what it reaches of a forbid.
///
/// Scenario: the page's example result, its cycle rule owing two breaches, `a.py` and `b/__init__.py`, whose chain goes through `c/__init__.py`, and `pkg/__init__.py` and `pkg/sub/__init__.py`, whose chain goes from the first to the second and back through `pkg/sub/x.py`; and the forbid `shop/no-db` owing two, from `shop/__init__.py` to `db/__init__.py` through `lib/__init__.py`, and from `shop/cart.py` straight to `db/__init__.py`.
///
/// Expected behavior:
/// - the first cycle's line ends `, through c/__init__.py`, and the second's has no `through`;
/// - the first forbid's line ends `, through lib/__init__.py`, and the second's has no `through`.
#[test]
fn a_line_names_no_end_of_its_breach_as_the_package_that_its_chain_goes_through() {
    let code = "ordy/no-cycle-at-import";
    let named = [
        breach(
            code,
            ["a.py", "b/__init__.py"],
            "a.py and b/__init__.py load each other at import.",
            &["a.py", "c/__init__.py", "b/__init__.py", "a.py"],
        ),
        breach(
            code,
            ["pkg/__init__.py", "pkg/sub/__init__.py"],
            "pkg/__init__.py and pkg/sub/__init__.py load each other at import.",
            &[
                "pkg/__init__.py",
                "pkg/sub/__init__.py",
                "pkg/sub/x.py",
                "pkg/__init__.py",
            ],
        ),
        breach(
            FORBID,
            ["shop/__init__.py", "db/__init__.py"],
            "shop/__init__.py can load db/__init__.py.",
            &["shop/__init__.py", "lib/__init__.py", "db/__init__.py"],
        ),
        breach(
            FORBID,
            ["shop/cart.py", "db/__init__.py"],
            "shop/cart.py can load db/__init__.py.",
            &["shop/cart.py", "db/__init__.py"],
        ),
    ];

    let rendered = owing(2, 0, 2, &named);

    let cycles = "
    owed: a.py and b/__init__.py load each other at import, through c/__init__.py
    owed: pkg/__init__.py and pkg/sub/__init__.py load each other at import
";
    assert!(rendered.contains(cycles), "{rendered}");
    let forbids = "
    owed: shop/__init__.py can load db/__init__.py, through lib/__init__.py
    owed: shop/cart.py can load db/__init__.py
";
    assert!(rendered.contains(forbids), "{rendered}");
}

/// An owed breach that is only possible says so on its line, and a certain one does not.
///
/// Scenario: the page's example result and the forbid `shop/no-db` owing two: `shop/cart.py` to `db/__init__.py`, certain, and `shop/web.py` to `db/__init__.py`, possible.
///
/// Expected behavior:
/// - the first reads `owed: shop/cart.py can load db/__init__.py`;
/// - the second reads `owed, possible: shop/web.py can load db/__init__.py`.
#[test]
fn an_owed_breach_that_is_only_possible_says_so() {
    let owed = |file: &str| {
        let message = format!("{file} can load db/__init__.py.");
        breach(
            FORBID,
            [file, "db/__init__.py"],
            &message,
            &[file, "db/__init__.py"],
        )
    };
    let mut possible = owed("shop/web.py");
    possible["verdict"] = json!("possibly_broken");
    possible["chain"][0]["edge"] = json!("possible");

    let rendered = owing(0, 0, 2, &[owed("shop/cart.py"), possible]);

    let lines = "
    owed: shop/cart.py can load db/__init__.py
    owed, possible: shop/web.py can load db/__init__.py
";
    assert!(rendered.contains(lines), "{rendered}");
}
