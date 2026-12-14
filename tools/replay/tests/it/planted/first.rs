// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each fault of a first layer, planted in the planted case, is a failure at its line; and the case holds on the model alone.

use model::Model;

use super::given::{Crashing, Fewer, PLANTED, pages, planted};
use crate::case::checked;
use crate::first::Held;

/// The case at `planted.md`, checked on the model, as its failures.
fn failures(text: &str) -> Vec<String> {
    checked("planted.md", text, &Model, &pages())
        .err()
        .unwrap_or_default()
}

/// The planted case holds on the model, and compares one judgment and one set.
///
/// Scenario: the planted case, as written, is checked on the model.
///
/// Expected behavior:
/// - it holds, having compared one judgment and one set, and gives one line.
#[test]
fn the_planted_case_holds_on_the_model() {
    let checked = checked("planted.md", PLANTED, &Model, &pages()).unwrap();

    assert_eq!(
        (checked.0, checked.1.len()),
        (
            Held {
                judged: 1,
                selected: 1
            },
            1
        )
    );
}

/// A breach that differs from the model's by its proof is a failure at the breach's line.
///
/// Scenario: the planted breach's chain is given as `a.py` to `c.py` directly, a route that the graph does not hold.
///
/// Expected behavior:
/// - one failure, at line 19, that gives the breach expected and the model's breach of that identity.
#[test]
fn a_breach_that_differs_by_its_proof_is_a_failure_at_its_line() {
    let text = planted(
        r#"chain = ["a.py", "b.py", "c.py"]"#,
        r#"chain = ["a.py", "c.py"]"#,
    );

    assert_eq!(
        failures(&text),
        [
            r#"planted.md:19: The implementation gives no such breach: the case expects Breach { identity: Forbid { rule: "a-reaches-no-c", member: File("a.py"), reached: File("c.py") }, proof: Chain(["a.py", "c.py"]), certainty: Certain } None, and for its identity the implementation gives Some((Breach { identity: Forbid { rule: "a-reaches-no-c", member: File("a.py"), reached: File("c.py") }, proof: Chain(["a.py", "b.py", "c.py"]), certainty: Certain }, None))."#
        ]
    );
}

/// A breach whose state against the base differs from the model's is a failure at its line, and one whose state agrees holds.
///
/// Scenario: the planted judgment is compared against its own graph, so that the model gives its one breach as owed; its breach is given the state `new`, and then the state `owed`.
///
/// Expected behavior:
/// - with `new`, one failure, at the breach's line, 20, that gives both states;
/// - with `owed`, the case holds, having compared one judgment and one set.
#[test]
fn a_breach_whose_state_differs_is_a_failure_at_its_line() {
    let compared = planted(
        "on = \"tree\"\nverdict",
        "on = \"tree\"\nagainst = \"tree\"\nverdict",
    );
    let stated = |state: &str| {
        compared.replacen(
            r#"certainty = "certain" },"#,
            &format!(r#"certainty = "certain", state = "{state}" }},"#),
            1,
        )
    };

    assert_eq!(
        failures(&stated("new")),
        [
            r#"planted.md:20: The implementation gives no such breach: the case expects Breach { identity: Forbid { rule: "a-reaches-no-c", member: File("a.py"), reached: File("c.py") }, proof: Chain(["a.py", "b.py", "c.py"]), certainty: Certain } Some(New), and for its identity the implementation gives Some((Breach { identity: Forbid { rule: "a-reaches-no-c", member: File("a.py"), reached: File("c.py") }, proof: Chain(["a.py", "b.py", "c.py"]), certainty: Certain }, Some(Owed)))."#
        ]
    );
    assert_eq!(
        checked("planted.md", &stated("owed"), &Model, &pages()).map(|checked| checked.0),
        Ok(Held {
            judged: 1,
            selected: 1
        })
    );
}

/// A breach that the case does not list, and a verdict that differs, are each a failure.
///
/// Scenario: the planted judgment expects the verdict kept and no breach, where the model finds the rule broken by one breach.
///
/// Expected behavior:
/// - a failure at the verdict's line, 17, that gives both verdicts;
/// - a failure at the judgment's line, 15, that gives the breach not listed.
#[test]
fn a_breach_not_listed_and_a_verdict_that_differs_are_each_a_failure() {
    let text = planted(r#"verdict = "broken""#, r#"verdict = "kept""#).replacen(
        r#"  { member = "a.py", reached = "c.py", chain = ["a.py", "b.py", "c.py"], certainty = "certain" },"#,
        "",
        1,
    );

    assert_eq!(
        failures(&text),
        [
            "planted.md:17: The verdict is Broken, where the case expects Kept.",
            r#"planted.md:15: The implementation gives a breach that the case does not list: Breach { identity: Forbid { rule: "a-reaches-no-c", member: File("a.py"), reached: File("c.py") }, proof: Chain(["a.py", "b.py", "c.py"]), certainty: Certain } None."#,
        ]
    );
}

/// A set that differs from the one the selector names is a failure at its line.
///
/// Scenario: the planted set expects the reach of `a.py` to be `a.py` and `b.py` alone.
///
/// Expected behavior:
/// - one failure, at line 25, that gives both sets.
#[test]
fn a_set_that_differs_is_a_failure_at_its_line() {
    let text = planted(
        r#"files = ["a.py", "b.py", "c.py"]
```"#,
        r#"files = ["a.py", "b.py"]
```"#,
    );

    assert_eq!(
        failures(&text),
        [
            r#"planted.md:25: The selector names {"a.py", "b.py", "c.py"}, where the case expects {"a.py", "b.py"}."#
        ]
    );
}

/// An implementation that answers less than the model fails the case that the model passes.
///
/// Scenario: the planted case, as written, is checked on an implementation that drops the last breach of each judgment and the last file of each set.
///
/// Expected behavior:
/// - a failure at the breach's line, 19, that gives no breach of its identity;
/// - a failure at the set's line, 25, that gives the two files named.
#[test]
fn an_implementation_that_answers_less_fails_the_case() {
    let found = checked("planted.md", PLANTED, &Fewer, &pages())
        .err()
        .unwrap();

    assert_eq!(
        found,
        [
            r#"planted.md:19: The implementation gives no such breach: the case expects Breach { identity: Forbid { rule: "a-reaches-no-c", member: File("a.py"), reached: File("c.py") }, proof: Chain(["a.py", "b.py", "c.py"]), certainty: Certain } None, and for its identity the implementation gives None."#,
            r#"planted.md:25: The selector names {"a.py", "b.py"}, where the case expects {"a.py", "b.py", "c.py"}."#,
        ]
    );
}

/// An implementation that crashes is a failure of the case, never a pass.
///
/// Scenario: the planted case is checked on an implementation that panics as it judges a rule and as it names a set.
///
/// Expected behavior:
/// - a failure at the judgment's line, 15, that says the implementation crashed as it judged;
/// - a failure at the set's line, 25, that says it crashed as it named the set.
#[test]
fn an_implementation_that_crashes_is_a_failure() {
    let found = checked("planted.md", PLANTED, &Crashing, &pages())
        .err()
        .unwrap();

    assert_eq!(
        found,
        [
            "planted.md:15: The implementation crashed while it judged this rule.",
            "planted.md:25: The implementation crashed while it named this set.",
        ]
    );
}

/// A case that holds nothing, or no first layer, or a first layer twice, is a failure.
///
/// Scenario: an empty case, the planted case with its first block's info string made `toml`, and the planted case with a second block of the first layer at its end, are each checked.
///
/// Expected behavior:
/// - the empty case fails at line 1 as holding nothing;
/// - the case with no first layer fails at line 1 as holding no block of it;
/// - the case with two fails at the second block's fence, line 41.
#[test]
fn a_case_with_nothing_or_no_first_layer_or_two_is_a_failure() {
    let none = planted("```toml layer-1", "```toml");
    let twice = format!("{PLANTED}\n```toml layer-1\n```\n");

    assert_eq!(failures(""), ["planted.md:1: The case holds nothing."]);
    assert_eq!(
        failures(&none),
        ["planted.md:1: The case holds no block of its first layer, `toml layer-1`."]
    );
    assert_eq!(
        failures(&twice),
        ["planted.md:41: The case holds a second block of its first layer, `toml layer-1`."]
    );
}

/// A first layer that cannot be read, or that expects nothing, or that judges a rule nowhere, is a failure at its line.
///
/// Scenario: the planted case is given a list of files left open; a key `avoiding` that no reader takes, after its rule's `to`; a rule's form that is none of the three; no judgment and no set; and a second rule, before the judgment, that no judgment names.
///
/// Expected behavior:
/// - the list left open fails at the line where the parser stops, 6, with the parser's message;
/// - the unknown key fails at its line, 13;
/// - the form that is none fails at its line, 10, naming the three;
/// - the layer that expects nothing fails at its first line, 4;
/// - the rule judged nowhere fails at its id's line, 15.
#[test]
fn a_first_layer_unread_or_expecting_nothing_or_judging_a_rule_nowhere_is_a_failure() {
    let broken = planted(
        "files = [\"a.py\", \"b.py\", \"c.py\"]\ncertain",
        "files = [\"a.py\", \ncertain",
    );
    let unknown = planted("to = [\"c.py\"]", "to = [\"c.py\"]\navoiding = [\"b.py\"]");
    let none = planted("form = \"forbid\"", "form = \"forbids\"");
    let (head, tail) = PLANTED.split_once("[[judged]]").unwrap();
    let expects_nothing = format!("{head}```\n{}", tail.split_once("```\n").unwrap().1);
    let nowhere = planted(
        "[[judged]]",
        "[[rules]]\nid = \"also\"\nform = \"acyclic\"\nsubject = [\"a.py\"]\n\n[[judged]]",
    );

    assert!(
        failures(&broken)[0].starts_with("planted.md:6: The block is no TOML that can be read: "),
        "{:?}",
        failures(&broken)
    );
    assert_eq!(
        failures(&unknown),
        ["planted.md:13: `avoiding` is no key of this table."]
    );
    assert_eq!(
        failures(&none),
        ["planted.md:10: `forbids` is none of `forbid`, `acyclic`, `bound`."]
    );
    assert_eq!(
        failures(&expects_nothing),
        ["planted.md:4: The first layer expects nothing: it holds no `judged` and no `selected`."]
    );
    assert_eq!(
        failures(&nowhere),
        ["planted.md:15: The rule `also` is judged nowhere: each rule of a case is judged."]
    );
}

/// An edge's hop word, a rule's point and a reach's point that are none of their words are each a failure at their line, and a reach's table takes no other key.
///
/// Scenario: the planted case's first edge is given the hop word `early`; its rule is given the point `eventually` after its `to`; its set's reach is given the point `never`; and then the key `avoiding` beside the reach.
///
/// Expected behavior:
/// - the hop word fails at the graph's line, 6, naming the three hop words;
/// - the rule's point fails at its line, 13, naming the three points;
/// - the reach's point fails at the set's selector's line, 24, naming the three points;
/// - the key beside the reach fails at the set's selector's line, 24, as no key of its table.
#[test]
fn a_hop_word_or_a_point_that_is_none_of_its_words_is_a_failure_at_its_line() {
    let when = planted(
        "certain = [[\"a.py\", \"b.py\"]",
        "certain = [[\"a.py\", \"b.py\", \"early\"]",
    );
    let point = planted("to = [\"c.py\"]", "to = [\"c.py\"]\nwhen = \"eventually\"");
    let own = planted(
        "selector = { reach = [\"a.py\"] }",
        "selector = { reach = [\"a.py\"], when = \"never\" }",
    );
    let beside = planted(
        "selector = { reach = [\"a.py\"] }",
        "selector = { reach = [\"a.py\"], avoiding = [\"b.py\"] }",
    );

    assert_eq!(
        failures(&when),
        ["planted.md:6: `early` is none of `at import`, `later`, `for types only`."]
    );
    assert_eq!(
        failures(&point),
        ["planted.md:13: `eventually` is none of `at-import`, `loaded`, `mentioned`."]
    );
    assert_eq!(
        failures(&own),
        ["planted.md:24: `never` is none of `at-import`, `loaded`, `mentioned`."]
    );
    assert_eq!(
        failures(&beside),
        ["planted.md:24: `avoiding` is no key of this table."]
    );
}

/// A kind that is none of the two, a test file that is no file of the graph, `direct` on a rule that is no forbid, and a `direct` that is no truth are each a failure at their line.
///
/// Scenario: the planted case's set is given the selector `kind:fixture`; its graph is given the test file `d.py`, which it lacks; its rule is made acyclic and given `direct = true` in place of its `to`; and its forbid is given `direct = "yes"` after its `to`.
///
/// Expected behavior:
/// - the kind fails at the set's selector's line, 24, naming the two kinds;
/// - the test file fails at the graph's files, line 5, as making no graph, and names `d.py`;
/// - `direct` on the acyclic rule fails at its line, 12, as a key of a forbid alone;
/// - `direct = "yes"` fails at its line, 13, as neither `true` nor `false`.
#[test]
fn a_kind_a_test_file_or_a_direct_that_cannot_be_read_is_a_failure_at_its_line() {
    let kind = planted(
        "selector = { reach = [\"a.py\"] }",
        "selector = { kind = \"fixture\" }",
    );
    let stray = planted(
        "certain = [[\"a.py\", \"b.py\"]",
        "tests = [\"d.py\"]\ncertain = [[\"a.py\", \"b.py\"]",
    );
    let acyclic = planted("form = \"forbid\"", "form = \"acyclic\"").replacen(
        "to = [\"c.py\"]",
        "direct = true",
        1,
    );
    let untrue = planted("to = [\"c.py\"]", "to = [\"c.py\"]\ndirect = \"yes\"");

    assert_eq!(
        failures(&kind),
        ["planted.md:24: `fixture` is none of `source`, `test`."]
    );
    assert_eq!(
        failures(&stray),
        ["planted.md:5: The files, test files, edges and units make no graph: Test(\"d.py\")."]
    );
    assert_eq!(
        failures(&acyclic),
        [
            "planted.md:12: `direct` is a key of a forbid alone: an acyclic rule and a bound judge what their members reach."
        ]
    );
    assert_eq!(
        failures(&untrue),
        ["planted.md:13: The value is neither `true` nor `false`."]
    );
}

/// A list of mechanisms of no label is refused at its line, in a rule and in a reach's table alike.
///
/// Scenario: the planted case's rule is given `mechanisms = []` after its `to`; then its set's reach is given `mechanisms = []`.
///
/// Expected behavior:
/// - the rule's list fails at its line, 13, saying that a table names none by leaving the key out;
/// - the reach's list fails at the set's selector's line, 24, with the same sentence.
#[test]
fn a_list_of_mechanisms_of_no_label_is_refused_at_its_line() {
    let rule = planted("to = [\"c.py\"]", "to = [\"c.py\"]\nmechanisms = []");
    let own = planted(
        "selector = { reach = [\"a.py\"] }",
        "selector = { reach = [\"a.py\"], mechanisms = [] }",
    );
    let said = "A list of mechanisms names a label at least: a table names none by leaving `mechanisms` out.";

    assert_eq!(failures(&rule), [format!("planted.md:13: {said}")]);
    assert_eq!(failures(&own), [format!("planted.md:24: {said}")]);
}

/// A case whose bound counts a reach given mechanisms and no point of its own, in a rule up to `at-import`: the reach follows the rule's point.
const OWN_MECHANISMS: &str = r#"# A reach given mechanisms alone

```toml layer-1
[graphs.tree]
files = ["a.py", "b.py", "c.py"]
certain = [["a.py", "b.py"], ["b.py", "c.py", "later"]]

[[rules]]
id = "a-starts-light"
form = "bound"
count = { reach = ["a.py"], mechanisms = ["import statement"] }
at_most = 1
when = "at-import"

[[judged]]
rule = "a-starts-light"
side = "upper"
on = "tree"
verdict = "broken"
breaches = [
  { count = 2, counted = ["a.py", "b.py"], certainty = "certain" },
]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "a.py" = "import b\n" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 4
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// A reach given mechanisms and no point of its own follows the edges up to the rule's point.
///
/// Scenario: a case's bound, up to `at-import`, counts the reach of `a.py` given the import statement and no point, on a graph where `a.py` loads `b.py` at import and `b.py` loads `c.py` later; it is checked on the model.
///
/// Expected behavior:
/// - the case holds, having compared one judgment: the reach counts `a.py` and `b.py`, and not `c.py`, which loads later.
#[test]
fn a_reach_given_mechanisms_and_no_point_follows_the_rule_s_point() {
    let checked = checked("own.md", OWN_MECHANISMS, &Model, &pages());

    assert_eq!(
        checked.map(|(held, _)| held),
        Ok(Held {
            judged: 1,
            selected: 0
        })
    );
}
