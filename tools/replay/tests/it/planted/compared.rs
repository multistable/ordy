// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a judgment and a set are compared by, each part planted in the planted case: every judgment and every set, the verdict where a base is named, a breach whole with its certainty, a judgment's list against its comparison's, the sign and the unit graph, and a path or a unit that names nothing.

use model::{Implementation, Model};

use super::given::{PLANTED, Unlisting, Unsigned, pages, planted};
use crate::case::checked;

/// The breach of the planted case, as a failure writes it.
const BREACH: &str = r#"Breach { identity: Forbid { rule: "a-reaches-no-c", member: File("a.py"), reached: File("c.py") }, proof: Chain(["a.py", "b.py", "c.py"]), certainty: Certain }"#;

/// The failures of the case `text` at `planted.md`, on `implementation`.
fn failures(text: &str, implementation: &dyn Implementation) -> Vec<String> {
    checked("planted.md", text, implementation, &pages())
        .err()
        .unwrap_or_default()
}

/// The planted case with its judgment compared against its own graph, its one breach owed.
fn compared() -> String {
    planted(
        "on = \"tree\"\nverdict",
        "on = \"tree\"\nagainst = \"tree\"\nverdict",
    )
    .replacen(
        r#"certainty = "certain" },"#,
        r#"certainty = "certain", state = "owed" },"#,
        1,
    )
}

/// Every judgment and every set of a case is compared, not the first alone.
///
/// Scenario: the planted case gains, after its set, a second judgment of its rule that expects it kept with no breach, on line 27, and a second set that expects the dependents of `c.py` to be `c.py` alone, on line 33; the first judgment and the first set are as written.
///
/// Expected behavior:
/// - three failures, each of the second judgment or the second set: its verdict at line 30, its unlisted breach at line 28, and the set at line 36.
#[test]
fn every_judgment_and_every_set_is_compared() {
    let text = planted(
        "files = [\"a.py\", \"b.py\", \"c.py\"]\n```",
        "files = [\"a.py\", \"b.py\", \"c.py\"]\n\n[[judged]]\nrule = \"a-reaches-no-c\"\non = \"tree\"\nverdict = \"kept\"\nbreaches = []\n\n[[selected]]\non = \"tree\"\nselector = { dependents = [\"c.py\"] }\nfiles = [\"c.py\"]\n```",
    );

    assert_eq!(
        failures(&text, &Model),
        [
            "planted.md:30: The verdict is Broken, where the case expects Kept.".to_owned(),
            format!("planted.md:28: The implementation gives a breach that the case does not list: {BREACH} None."),
            r#"planted.md:36: The selector names {"a.py", "b.py", "c.py"}, where the case expects {"c.py"}."#.to_owned(),
        ]
    );
}

/// A verdict that differs is a failure where a base is named too, and a breach is compared whole, its certainty included.
///
/// Scenario: the planted judgment, compared against its own graph with its breach owed, expects the verdict possibly broken; then the planted breach, as written, is given as possible.
///
/// Expected behavior:
/// - the compared judgment holds with the verdict broken, and fails at the verdict's line, 18, with possibly broken;
/// - the possible breach fails at its line, 19, giving the model's certain breach of its identity.
#[test]
fn a_verdict_where_a_base_is_named_and_a_breach_s_certainty_are_each_compared() {
    let possibly = compared().replacen("verdict = \"broken\"", "verdict = \"possibly broken\"", 1);
    let uncertain = planted(
        r#"certainty = "certain" },"#,
        r#"certainty = "possible" },"#,
    );

    assert_eq!(failures(&compared(), &Model), Vec::<String>::new());
    assert_eq!(
        failures(&possibly, &Model),
        ["planted.md:18: The verdict is Broken, where the case expects PossiblyBroken."]
    );
    assert_eq!(
        failures(&uncertain, &Model),
        [format!(
            r#"planted.md:19: The implementation gives no such breach: the case expects Breach {{ identity: Forbid {{ rule: "a-reaches-no-c", member: File("a.py"), reached: File("c.py") }}, proof: Chain(["a.py", "b.py", "c.py"]), certainty: Possible }} None, and for its identity the implementation gives Some(({BREACH}, None))."#
        )]
    );
}

/// An implementation whose judgment lists other breaches than its comparison gives fails where a base is named.
///
/// Scenario: the planted judgment, compared against its own graph, is checked on an implementation whose judgments list no breach and whose comparisons are the model's.
///
/// Expected behavior:
/// - one failure, at the judgment's line, 15, that gives the empty list and the comparison's one breach.
#[test]
fn a_judgment_that_lists_other_breaches_than_its_comparison_is_a_failure() {
    let found = failures(&compared(), &Unlisting);

    assert_eq!(
        found,
        [format!(
            "planted.md:15: The implementation's judgment lists [], and its comparison with the base gives [{BREACH}]: the two differ."
        )]
    );
}

/// A rule's sign and what the unit graph shows of it are compared where the case states them.
///
/// Scenario: the planted judgment states that its forbid holds on smaller graphs, on line 17, and that the unit graph of its graph, which has no unit, shows a breach and so nothing, on line 18; it is checked on the model, and on an implementation that answers every rule as holding on both and kept on the unit graph.
///
/// Expected behavior:
/// - on the model the case holds;
/// - on the other, a failure at line 17 for the sign and one at line 18 for the unit graph.
#[test]
fn a_rule_s_sign_and_the_unit_graph_s_answer_are_compared_where_stated() {
    let text = planted(
        "on = \"tree\"\nverdict",
        "on = \"tree\"\nholds = \"smaller\"\non_units = \"not shown\"\nverdict",
    );

    assert_eq!(failures(&text, &Model), Vec::<String>::new());
    assert_eq!(
        failures(&text, &Unsigned),
        [
            "planted.md:17: The rule holds OnBoth, where the case expects OnSmaller.",
            "planted.md:18: The unit graph shows Kept of the rule, where the case expects NotShown.",
        ]
    );
}

/// A path or a unit that no graph of the layer holds names nothing, and is a failure at its line.
///
/// Scenario: the planted rule's second set is made `d.py`, which the graph does not hold; then its subject is made the unit `app`, at the grain of units, which the graph does not have.
///
/// Expected behavior:
/// - the path fails at its line, 12;
/// - the unit fails at its line, 11.
#[test]
fn a_path_or_a_unit_that_names_nothing_is_a_failure() {
    let path = planted(r#"to = ["c.py"]"#, r#"to = ["d.py"]"#);
    let unit = planted("subject = [\"a.py\"]", "subject = { unit = \"app\" }");

    assert_eq!(
        failures(&path, &Model),
        ["planted.md:12: `d.py` is no file of any graph of the layer, so it names nothing."]
    );
    assert_eq!(
        failures(&unit, &Model),
        ["planted.md:11: `app` is no unit of any graph of the layer, so it names nothing."]
    );
    assert!(PLANTED.contains(r#"to = ["c.py"]"#));
}
