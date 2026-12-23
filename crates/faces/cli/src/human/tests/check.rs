// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a check in the native reading: the base and the configuration, the profile's lines, each new breach with its cause, each rule change, each rule's counts, and the exit's word.

use formats::{Outcome, Output};
use serde_json::{Map, Value, json};

use crate::render;

/// The page of the check, whose example result is rendered.
const PAGE: &str = include_str!("../../../../../../docs/spec/check.md");

/// Returns the result of the page's example of a check's result.
fn example() -> Value {
    let line = PAGE
        .lines()
        .find(|line| line.starts_with(r#"{"format_version":1,"ok":true,"command":"ordy check""#))
        .unwrap();
    serde_json::from_str::<Value>(line).unwrap()["result"].clone()
}

/// A check's record is rendered as a few lines, the exit's word last before the commands that may follow, and `--exit-zero` turns that word.
///
/// Scenario: the page's example result, a new cycle at import, is rendered with no argument, and again with `exit_zero`; and the result is rendered once more with its profile counting two cycles at import.
///
/// Expected behavior:
/// - the first is exactly the text below it: the base and its merge base, the profile's two lines, the breach with each hop of its cause marked and its fix, each rule's counts and the undecided imports, and `refused`;
/// - the second ends with `passed`;
/// - the third says `2 cycles at import`, each counted word in its plural.
#[test]
fn a_check_s_record_is_rendered_as_a_few_lines_and_its_exit_s_word() {
    let rendered = |args: Map<String, Value>, cycles: u64| {
        let mut result = example();
        result["profile"]["cycles"]["count"] = json!(cycles);
        let outcome = Outcome::Result { args, result };
        render(&Output::new("ordy check", outcome, Vec::new()))
    };
    let mut zero = Map::new();
    zero.insert("exit_zero".to_owned(), json!(true));

    let (plain, passed) = (rendered(Map::new(), 1), rendered(zero, 1));
    let two = rendered(Map::new(), 2);

    assert_eq!(
        plain,
        "\
checked the working tree over 5e1f9b2c0d4a against origin/main, the remote's default branch, at 9a0b1c2d3e4f, with no configuration
  3 source files, 0 test files; 1 cycle at import, the largest of 2; 0 statements writing 0 missing imports
  not read whole: 0 files not admitted, 0 files capped; 0 environments left out
BROKEN ordy/no-cycle-at-import: shop/vouchers.py and shop/wallet.py now load each other at import.
  shop/vouchers.py:1 imports shop/wallet.py (at import, import statement)  (added by the change)
  shop/wallet.py:1 imports shop/vouchers.py (at import, import statement)
  fix: Move what both files need into a module that imports neither, or import it where it is used.
  ordy/no-cycle-at-import: 1 new, 0 owed, 0 paid
  ordy/no-missing-import: 0 new, 0 owed, 0 paid
    0 missing imports left undecided: 0 installed, 0 caught, 0 looked up in a module, 0 into an extension module, 0 by a file with no module name
refused: a held rule has a new certain breach, or was not judged
"
    );
    assert!(passed.ends_with("passed\n"));
    assert!(
        two.contains("; 2 cycles at import, the largest of 2;"),
        "{two}"
    );
}

/// A new possible breach is rendered with its verdict, its chain and its fix, and the check passes: only a certain one, or a rule not judged, refuses the change (5.1 of `docs/spec/check.md`).
///
/// Scenario: the page's example result, its one new breach made possible, the second hop of its chain possible, and the cycle rule possibly broken with one new possible breach and no certain one, and the record saying that the run refuses nothing, is rendered with no argument.
///
/// Expected behavior:
/// - the breach stands as `POSSIBLY BROKEN`, with its message, its possible hop marked and its fix;
/// - the rule counts it as new;
/// - the exit's word is `passed`.
#[test]
fn a_new_possible_breach_is_rendered_whole_and_the_check_passes() {
    let mut result = example();
    result["refuses"] = json!(false);
    result["rules"]["rules"][0]["verdict"] = json!("possibly_broken");
    result["rules"]["rules"][0]["new"] = json!({ "certain": 0, "possible": 1 });
    result["findings"]["findings"][0]["verdict"] = json!("possibly_broken");
    result["findings"]["findings"][0]["chain"][1]["edge"] = json!("possible");
    let outcome = Outcome::Result {
        args: Map::new(),
        result,
    };

    let rendered = render(&Output::new("ordy check", outcome, Vec::new()));

    assert!(
        rendered.contains(
            "\
POSSIBLY BROKEN ordy/no-cycle-at-import: shop/vouchers.py and shop/wallet.py now load each other at import.
  shop/vouchers.py:1 imports shop/wallet.py (at import, import statement)  (added by the change)
  shop/wallet.py:1 imports shop/vouchers.py (at import, import statement, possible)
  fix: Move what both files need into a module that imports neither, or import it where it is used.
  ordy/no-cycle-at-import: 1 new, 0 owed, 0 paid
"
        ),
        "{rendered}"
    );
    assert!(rendered.ends_with("passed\n"), "{rendered}");
}

/// A hop whose edge keeps no line is rendered by its file alone, beside one that keeps its line.
///
/// Scenario: the page's example result, whose finding has a hop at `shop/vouchers.py:1` and one at `shop/wallet.py:1`, is rendered with the first hop's edge one of the mechanism `conftest` that keeps no line, its span with none either, and no argument.
///
/// Expected behavior:
/// - the first hop's line opens with `shop/vouchers.py imports`, with no `:` and no number after the file;
/// - the second's opens with `shop/wallet.py:1 imports`.
#[test]
fn a_hop_that_keeps_no_line_is_rendered_by_its_file_alone() {
    let mut result = example();
    let finding = &mut result["findings"]["findings"][0];
    finding["span"].as_object_mut().unwrap().remove("line");
    finding["chain"][0].as_object_mut().unwrap().remove("line");
    finding["chain"][0]["mechanism"] = json!("conftest");
    let outcome = Outcome::Result {
        args: Map::new(),
        result,
    };

    let rendered = render(&Output::new("ordy check", outcome, Vec::new()));

    assert!(
        rendered.contains(
            "
  shop/vouchers.py imports shop/wallet.py (at import, conftest)  (added by the change)
  shop/wallet.py:1 imports shop/vouchers.py (at import, import statement)
"
        ),
        "{rendered}"
    );
}

/// Returns `result`, the result of `ordy check`, as it is rendered.
fn rendered_check(result: Value) -> String {
    let outcome = Outcome::Result {
        args: Map::new(),
        result,
    };
    render(&Output::new("ordy check", outcome, Vec::new()))
}

/// A breach of a declared rule is rendered with where the rule is declared and why it holds, what of a declared rule matches nothing is rendered after the breaches, and the exit's word says why the check refuses the change.
///
/// Scenario: the page's example result, its rule declared at line 3 of `ordy.toml`, with a finding of the declarations at line 9, and the record saying that the run refuses the change, is rendered; then the same with its one breach possible, and its rule holding possible breaches; then with no new breach, so that the finding of the declarations alone refuses; and last with neither a breach nor a finding of the declarations, the record naming two of three rules.
///
/// Expected behavior:
/// - the breach's lines end with where its rule is declared, its why and its fix;
/// - the finding of the declarations stands with its word, its place, its message and its fix;
/// - the first says that a held rule has a new certain breach, the second that a rule that holds possible breaches has a new one, the third that a declared rule names what is not in the codebase, and the last that a rule that the record does not name refuses the change.
#[test]
fn a_declared_rule_is_rendered_with_its_place_and_the_exit_s_word_says_why() {
    let rendered = |certain: u64, possible: u64| {
        let mut result = example();
        let place = json!({ "file": "ordy.toml", "line": 3 });
        let verdict = match (certain, possible) {
            (0, 0) => "kept",
            (0, _) => "possibly_broken",
            (_, _) => "broken",
        };
        result["refuses"] = json!(true);
        let rule = &mut result["rules"]["rules"][0];
        rule["declared"] = place.clone();
        rule["possible"] = json!("hold");
        rule["verdict"] = json!(verdict);
        rule["new"] = json!({ "certain": certain, "possible": possible });
        let finding = &mut result["findings"]["findings"][0];
        finding["declared"] = place;
        finding["why"] = json!("Packages stand apart.");
        finding["verdict"] = json!(verdict);
        if verdict == "kept" {
            let none: [Value; 0] = [];
            result["findings"] =
                json!({ "count": 0, "total": 0, "truncated": false, "findings": none });
        }
        result["rules"]["rules"][1]["declared"] = json!({ "file": "ordy.toml", "line": 9 });
        result["declarations"] = json!({ "findings": [{
            "code": "ordy/no-missing-import",
            "says": "matches_nothing",
            "file": "ordy.toml",
            "line": 9,
            "message": "The path `gone` names no file.",
            "fix": "Take it out.",
            "refuses": true,
        }] });
        rendered_check(result)
    };

    let [certain, possible, neither] =
        [(1, 0), (0, 1), (0, 0)].map(|(one, two)| rendered(one, two));
    let unnamed = {
        let mut result = example();
        let none: [Value; 0] = [];
        result["refuses"] = json!(true);
        result["rules"]["total"] = json!(3);
        result["rules"]["truncated"] = json!(true);
        result["rules"]["rules"][0]["verdict"] = json!("kept");
        result["rules"]["rules"][0]["new"] = json!({ "certain": 0, "possible": 0 });
        result["findings"] =
            json!({ "count": 0, "total": 0, "truncated": false, "findings": none });
        rendered_check(result)
    };

    let place = "
  declared: ordy.toml:3
  why: Packages stand apart.
  fix: Move what both files need into a module that imports neither, or import it where it is used.
matches_nothing at ordy.toml:9
  The path `gone` names no file.
  fix: Take it out.
";
    assert!(certain.contains(place), "{certain}");
    assert!(
        certain.ends_with("refused: a held rule has a new certain breach, or was not judged\n"),
        "{certain}"
    );
    assert!(
        possible.ends_with("refused: a rule that holds possible breaches too has a new one\n"),
        "{possible}"
    );
    assert!(
        neither.ends_with("refused: a declared rule names what is not in the codebase\n"),
        "{neither}"
    );
    assert!(
        unnamed.ends_with("refused: a rule that the record does not name refuses the change\n"),
        "{unnamed}"
    );
}

/// The fix that the program says of a possible breach of a missing name at an ignored path.
const FIX: &str = "Commit the file that the name names, which the repository's ignore rules leave out of its history, or import a module that exists.";

/// A new possible breach of a missing name at an ignored path is rendered with the path and the rule that ignores it, before its fix, and the check passes.
///
/// Scenario: the page's example result, its one new breach made a possible breach of `ordy/no-missing-import` by `shop/__init__.py`'s one possible hop into `missing:shop.version`, whose file would stand at `shop/version.py`, which line 1 of `shop/.gitignore` ignores, with the program's fix for such a breach, and the record saying that the run refuses nothing, is rendered with no argument.
///
/// Expected behavior:
/// - the breach stands as `POSSIBLY BROKEN`, its hop possible, then `ignored: shop/version.py by shop/.gitignore:1`, then its fix;
/// - the exit's word is `passed`.
#[test]
fn a_possible_breach_at_an_ignored_path_names_the_path_and_the_rule() {
    let mut result = example();
    result["refuses"] = json!(false);
    result["rules"]["rules"][0]["verdict"] = json!("kept");
    result["rules"]["rules"][0]["new"] = json!({ "certain": 0, "possible": 0 });
    result["rules"]["rules"][1]["verdict"] = json!("possibly_broken");
    result["rules"]["rules"][1]["new"] = json!({ "certain": 0, "possible": 1 });
    let finding = &mut result["findings"]["findings"][0];
    finding["code"] = json!("ordy/no-missing-import");
    finding["verdict"] = json!("possibly_broken");
    finding["message"] =
        json!("shop/__init__.py imports shop.version, which names nothing in the codebase.");
    finding["chain"] = json!([{
        "file": "shop/__init__.py",
        "line": 1,
        "imports": "missing:shop.version",
        "edge": "possible",
        "when": "at import",
        "mechanism": "import statement"
    }]);
    finding["cause"] = json!([0]);
    finding["ignored_path"] =
        json!({ "path": "shop/version.py", "file": "shop/.gitignore", "line": 1 });
    finding["fix"] = json!(FIX);
    let outcome = Outcome::Result {
        args: Map::new(),
        result,
    };

    let rendered = render(&Output::new("ordy check", outcome, Vec::new()));

    let expected = format!(
        "\
POSSIBLY BROKEN ordy/no-missing-import: shop/__init__.py imports shop.version, which names nothing in the codebase.
  shop/__init__.py:1 imports missing:shop.version (at import, import statement, possible)  (added by the change)
  ignored: shop/version.py by shop/.gitignore:1
  fix: {FIX}
"
    );
    assert!(rendered.contains(&expected), "{rendered}");
    assert!(rendered.ends_with("passed\n"), "{rendered}");
}

/// The new breaches that a record counts and does not name are told in one line, how many and of which rules, after those that it names.
///
/// Scenario: the page's example result, whose one new breach is named, is rendered with its cycle rule counting 7140 new breaches; then with its missing rule counting 2 too, none named; and then with its rules counted 25, of which it names two, and 10 new breaches of the others.
///
/// Expected behavior:
/// - the first says, after the breach's fix and before the rules' counts, that there are 7139 more, of the cycle rule;
/// - the second says 7141, with each rule's own;
/// - the third says 7151, the last 10 of rules not named;
/// - the result with every breach named, as the page gives it, says nothing of more.
#[test]
fn the_breaches_that_a_record_does_not_name_are_told_by_how_many_and_of_which_rules() {
    let rendered = |cycles: u64, missing: u64, others: u64| {
        let mut result = example();
        let rules = &mut result["rules"];
        rules["rules"][0]["new"] = json!({ "certain": cycles, "possible": 0 });
        if missing > 0 {
            rules["rules"][1]["verdict"] = json!("broken");
            rules["rules"][1]["new"] = json!({ "certain": missing, "possible": 0 });
        }
        if others > 0 {
            rules["total"] = json!(25);
            rules["truncated"] = json!(true);
        }
        let total = cycles + missing + others;
        result["findings"]["total"] = json!(total);
        result["findings"]["truncated"] = json!(total > 1);
        let args = Map::new();
        let outcome = Outcome::Result { args, result };
        render(&Output::new("ordy check", outcome, Vec::new()))
    };

    let (one, two, more) = (
        rendered(7140, 0, 0),
        rendered(7140, 2, 0),
        rendered(7140, 2, 10),
    );

    let between = "or import it where it is used.
and 7139 more new breaches, counted and not named: 7139 of ordy/no-cycle-at-import
  ordy/no-cycle-at-import: 7140 new, 0 owed, 0 paid
";
    assert!(one.contains(between), "{one}");
    let each = "7139 of ordy/no-cycle-at-import, 2 of ordy/no-missing-import";
    let both = format!("and 7141 more new breaches, counted and not named: {each}\n");
    assert!(two.contains(&both), "{two}");
    let rest = format!(
        "and 7151 more new breaches, counted and not named: {each}, 10 of rules not named here\n"
    );
    assert!(more.contains(&rest), "{more}");
    assert!(!rendered(1, 0, 0).contains("counted and not named"));
}

/// A rule's accepted breaches are rendered among its owed, and the imports that its exceptions mask.
///
/// Scenario: the page's example result, its cycle rule owing three breaches, two of them accepted, none named, and so one that no accept takes on, and its exceptions masking five imports, is rendered.
///
/// Expected behavior:
/// - the rule's line says `3 owed (2 accepted)`, the line below it that the one that no accept takes on is counted and not named, and the next `5 imports masked by its exceptions`.
#[test]
fn a_rule_s_accepted_breaches_and_masked_imports_are_rendered_by_its_counts() {
    let mut result = example();
    let rule = &mut result["rules"]["rules"][0];
    rule["owed"] = json!({ "certain": 3, "possible": 0 });
    rule["accepted"] = json!({ "certain": 2, "possible": 0 });
    rule["masked"] = json!(5);
    result["owed"]["total"] = json!(3);
    result["owed"]["truncated"] = json!(true);
    result["unaccepted"] = json!({ "certain": 1, "possible": 0 });

    let rendered = rendered_check(result);

    let lines = "  ordy/no-cycle-at-import: 1 new, 3 owed (2 accepted), 0 paid
    1 owed that no accept takes on, counted and not named
    5 imports masked by its exceptions
";
    assert!(rendered.contains(lines), "{rendered}");
}

/// Each rule change that a record names is rendered after the findings of the declarations, its word, its place and its message, `removed` said to stand on the base; how many more are counted is said; and a record whose base did not read says so; none refuses the change.
///
/// Scenario: the page's example result, the record saying that the run refuses nothing, with `rule_changes` naming two of three rule changes, a `removed` at line 6 and a `changed` at line 3, is rendered; then the same with `rule_changes` `unread` and none.
///
/// Expected behavior:
/// - the first holds each change's two lines, then `and 1 more rule change, counted and not named`, and ends with `passed`;
/// - the second holds the line that says that a rule file of the base does not read, and ends with `passed`.
#[test]
fn each_rule_change_is_rendered_with_its_place_and_an_unread_base_is_said() {
    let rendered = |changes: Value| {
        let mut result = example();
        result["refuses"] = json!(false);
        result["rule_changes"] = changes;
        rendered_check(result)
    };
    let change = |says: &str, line: u64, message: &str| json!({ "says": says, "code": "shop/no-http", "file": "ordy.toml", "line": line, "message": message });

    let listed = rendered(json!({
        "count": 2, "total": 3, "truncated": true,
        "changes": [
            change("removed", 6, "The base declares the rule `shop/no-http` here, and the head does not."),
            change("changed", 3, "The `mode` of the rule `shop/no-http` differs from the base's."),
        ],
    }));
    let none: [Value; 0] = [];
    let unread = rendered(json!({
        "unread": true, "count": 0, "total": 0, "truncated": false, "changes": none,
    }));

    let lines = "
removed at ordy.toml:6 on the base
  The base declares the rule `shop/no-http` here, and the head does not.
changed at ordy.toml:3
  The `mode` of the rule `shop/no-http` differs from the base's.
and 1 more rule change, counted and not named
";
    assert!(listed.contains(lines), "{listed}");
    assert!(listed.ends_with("passed\n"), "{listed}");
    assert!(
        unread.contains("\nrule changes not listed: a rule file of the base does not read\n"),
        "{unread}"
    );
    assert!(unread.ends_with("passed\n"), "{unread}");
}

/// Returns the page's example result, its cycle rule owing `owed` certain breaches, `accepted` of them accepted, and the record naming the first `named` of those that no accept takes on, the first one's chain going through `shop/__init__.py`, as it is rendered.
fn owing(owed: u64, accepted: u64, named: u64) -> String {
    let mut result = example();
    let rule = &mut result["rules"]["rules"][0];
    rule["owed"] = json!({ "certain": owed, "possible": 0 });
    if accepted > 0 {
        rule["accepted"] = json!({ "certain": accepted, "possible": 0 });
    }
    let mut findings = Vec::new();
    for at in 0..named {
        let mut finding = result["findings"]["findings"][0].clone();
        finding.as_object_mut().unwrap().remove("cause");
        finding["state"] = json!("owed");
        let (from, to) = (format!("shop/a{at}.py"), format!("shop/b{at}.py"));
        finding["message"] = json!(format!("{from} and {to} load each other at import."));
        finding["fingerprint"] = json!([from, to]);
        finding["span"] = json!({ "file": from, "line": 1 });
        let hop = |file: &str, imports: &str, mechanism: &str| json!({ "file": file, "line": 1, "imports": imports, "edge": "certain", "when": "at import", "mechanism": mechanism });
        finding["chain"] = if at == 0 {
            json!([
                hop(&from, "shop/__init__.py", "parent package"),
                hop("shop/__init__.py", &to, "import statement"),
                hop(&to, &from, "import statement")
            ])
        } else {
            json!([
                hop(&from, &to, "import statement"),
                hop(&to, &from, "import statement")
            ])
        };
        findings.push(finding);
    }
    result["owed"] =
        json!({ "count": named, "total": owed, "truncated": owed > named, "findings": findings });
    result["unaccepted"] = json!({ "certain": owed - accepted, "possible": 0 });
    rendered_check(result)
}

/// A rule's owed breaches that no accept takes on are rendered under its counts, the first three that the record names, each its message and the package's `__init__.py` that its chain goes through, then how many more there are and how many of them the line names; a rule whose owed breaches are each accepted gets no such line.
///
/// Scenario: the page's example result, its cycle rule owing six breaches, one accepted, of which the record names four, the first going through `shop/__init__.py` by its parent package; then owing four, each named; then five, none named; then two, both accepted.
///
/// Expected behavior:
/// - the first renders three `owed:` lines, the first ending `, through shop/__init__.py (parent package)`, then `and 2 more owed, of which the JSON line lists 1`;
/// - the second ends its list with `and 1 more owed, which the JSON line lists`;
/// - the third says `5 owed that no accept takes on, counted and not named`;
/// - the fourth renders no `owed:` line, and nothing owed more.
#[test]
fn a_rule_s_first_owed_breaches_are_rendered_and_how_many_more() {
    let (some, each, none, accepted) = (
        owing(6, 1, 4),
        owing(4, 0, 4),
        owing(5, 0, 0),
        owing(2, 2, 0),
    );

    let lines = "  ordy/no-cycle-at-import: 1 new, 6 owed (1 accepted), 0 paid
    owed: shop/a0.py and shop/b0.py load each other at import, through shop/__init__.py (parent package)
    owed: shop/a1.py and shop/b1.py load each other at import
    owed: shop/a2.py and shop/b2.py load each other at import
    and 2 more owed, of which the JSON line lists 1
  ordy/no-missing-import:";
    assert!(some.contains(lines), "{some}");
    let all = "owed: shop/a2.py and shop/b2.py load each other at import\n    and 1 more owed, which the JSON line lists\n";
    assert!(each.contains(all), "{each}");
    let counted = "  ordy/no-cycle-at-import: 1 new, 5 owed, 0 paid\n    5 owed that no accept takes on, counted and not named\n";
    assert!(none.contains(counted), "{none}");
    assert!(
        !accepted.contains("    owed:") && !accepted.contains("more owed"),
        "{accepted}"
    );
    assert!(
        accepted.contains("2 owed (2 accepted), 0 paid\n  ordy/no-missing-import:"),
        "{accepted}"
    );
}
