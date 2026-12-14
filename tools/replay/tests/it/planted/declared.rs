// SPDX-License-Identifier: MIT OR Apache-2.0
//! What of a rule's declaration matches nothing, in a case: each judgment held to what the reference model finds on the graph judged, whatever its base lacks, and a statement of it that differs, or that states nothing, refused at its line.

use model::Model;

use crate::case::checked;

use super::given::pages;

/// A case whose head adds a file to its base, `b.py`, and removes one,
/// `gone.py`: one rule names the new file, and one names the file that is
/// gone, beside one that stays. The
/// first rule's judgment starts on line 24, the second's on line 33, and
/// its `matches_nothing` stands on line 38.
const DECLARED: &str = r#"# What of a declaration matches nothing

```toml layer-1
[graphs.base]
files = ["a.py", "c.py", "gone.py"]

[graphs.head]
files = ["a.py", "b.py", "c.py"]
certain = [["b.py", "c.py"]]

[[rules]]
id = "the-new-file-loads-no-c"
form = "forbid"
subject = ["b.py"]
to = ["c.py"]

[[rules]]
id = "a-loads-neither"
form = "forbid"
subject = ["a.py"]
to = ["c.py", "gone.py"]

[[judged]]
rule = "the-new-file-loads-no-c"
on = "head"
against = "base"
verdict = "broken"
breaches = [
  { member = "b.py", reached = "c.py", chain = ["b.py", "c.py"], certainty = "certain", state = "new" },
]

[[judged]]
rule = "a-loads-neither"
on = "head"
against = "base"
verdict = "kept"
breaches = []
matches_nothing = { paths = ["gone.py"] }
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "a.py" = "" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 4
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// Returns what checking `DECLARED` on the model gives, with `from` replaced by `to`, once: what the case compared, or its failures.
fn declared(from: &str, to: &str) -> Result<(usize, usize), Vec<String>> {
    assert!(DECLARED.contains(from), "the case holds {from:?}");
    let case = DECLARED.replacen(from, to, 1);
    checked("declared.md", &case, &Model, &pages()).map(|(held, _)| (held.judged, held.selected))
}

/// A case states what of a rule's declaration matches nothing on the graph judged, and nothing where its base alone lacks a file that the rule names.
///
/// Scenario: a case's head adds `b.py` to its base and removes `gone.py`. Its first rule, a forbid of `b.py` to `c.py`, is judged on the head against the base and states nothing that matches nothing; its second, a forbid of `a.py` to `c.py` and to `gone.py`, which the base alone has, states that the path `gone.py` matches nothing. The case is checked on the model; and again with its first rule judged on the base alone, as kept, with no breach.
///
/// Expected behavior:
/// - the case holds, having compared two judgments and no set: the first rule matches nothing on its base, which is not raised, and its one breach is new; and the second rule's path matches nothing on the head, though its base has the file;
/// - judged on the base alone, the first rule fails at its judgment's line, 26: on that graph its path `b.py` and the rule itself match nothing, where the case states none.
#[test]
fn a_case_states_what_matches_nothing_on_the_graph_judged_and_not_on_its_base() {
    let on_the_base = "on = \"head\"\nagainst = \"base\"\nverdict = \"broken\"\nbreaches = [\n  { member = \"b.py\", reached = \"c.py\", chain = [\"b.py\", \"c.py\"], certainty = \"certain\", state = \"new\" },\n]";

    let held = declared("gone.py", "gone.py");
    let alone = declared(
        on_the_base,
        "on = \"base\"\nverdict = \"kept\"\nbreaches = []",
    );

    assert_eq!(held, Ok((2, 0)));
    assert_eq!(
        alone,
        Err(vec![
            "declared.md:24: Of the rule's declaration {Path(\"b.py\"), Rule} matches nothing on the graph, where the case states {}.".to_owned()
        ])
    );
}

/// A judgment that states other than what matches nothing, or whose `matches_nothing` states nothing, is refused at its line.
///
/// Scenario: the members are six changes of the case's second judgment, one at a time: its `matches_nothing` left out; given the path `c.py` too, which the head has; given `rule = true` too, though the rule's subject names `a.py`; given as an empty table; given `rule = false`; and given a key that it does not take, `files`.
///
/// Expected behavior:
/// - with the key left out, the judgment fails at its own line, 33, naming the path that matches nothing and the nothing that the case states;
/// - with one path more, and with the rule, it fails at the key's line, 38, naming what the model finds and what the case states;
/// - the empty table fails at line 38 as stating none, `rule = false` as no word that the key takes, and `files` as a key that no reader takes.
#[test]
fn a_judgment_that_states_other_than_what_matches_nothing_is_refused_at_its_line() {
    let stated = "matches_nothing = { paths = [\"gone.py\"] }";
    let found = "Of the rule's declaration {Path(\"gone.py\")} matches nothing on the graph, where the case states";
    let members = [
        (format!("{stated}\n"), String::new(), format!("declared.md:33: {found} {{}}.")),
        (
            stated.to_owned(),
            "matches_nothing = { paths = [\"c.py\", \"gone.py\"] }".to_owned(),
            format!("declared.md:38: {found} {{Path(\"c.py\"), Path(\"gone.py\")}}."),
        ),
        (
            stated.to_owned(),
            "matches_nothing = { paths = [\"gone.py\"], rule = true }".to_owned(),
            format!("declared.md:38: {found} {{Path(\"gone.py\"), Rule}}."),
        ),
        (
            stated.to_owned(),
            "matches_nothing = {}".to_owned(),
            "declared.md:38: A `matches_nothing` states a path, a unit or the rule, and this one states none.".to_owned(),
        ),
        (
            stated.to_owned(),
            "matches_nothing = { paths = [\"gone.py\"], rule = false }".to_owned(),
            "declared.md:38: `rule` is `true`, where the rule itself matches nothing, or is not given.".to_owned(),
        ),
    ];

    let failures = members.each_ref().map(|(from, to, _)| declared(from, to));
    let stray = declared(stated, "matches_nothing = { files = [\"gone.py\"] }");

    for ((_, to, expected), failure) in members.iter().zip(failures) {
        assert_eq!(failure, Err(vec![expected.clone()]), "{to}");
    }
    assert_eq!(
        stray,
        Err(vec![
            "declared.md:38: `files` is no key of this table.".to_owned()
        ])
    );
}
