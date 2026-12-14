// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's `universe`, the set of files that it names as the ones it judges: read beside `tests` and `direct`, and refused where it stands with `tests`, follows an edge or names a member.

use model::Model;

use crate::case::checked;
use crate::first::Held;

use super::given::{pages, planted};

/// A case whose forbid names its universe, on a graph where `a.py` reaches
/// `c.py` through `b.py`, outside the universe, and through the test file
/// `t.py`, inside it: with `b.py` judged, the chain would pass it, since
/// its path comes first.
const NAMED: &str = r#"# A universe that a rule names

```toml layer-1
[graphs.tree]
files = ["a.py", "b.py", "c.py", "t.py"]
tests = ["t.py"]
certain = [["a.py", "b.py"], ["b.py", "c.py"], ["a.py", "t.py"], ["t.py", "c.py"]]

[[rules]]
id = "a-reaches-no-c"
form = "forbid"
subject = ["a.py", "b.py"]
to = ["c.py"]
universe = { difference = [["a.py", "b.py", "c.py", "t.py"], ["b.py"]] }

[[judged]]
rule = "a-reaches-no-c"
on = "tree"
verdict = "broken"
breaches = [
  { member = "a.py", reached = "c.py", chain = ["a.py", "t.py", "c.py"], certainty = "certain" },
]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "a.py" = "import t\n" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 4
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// A rule's `universe` names the files that it judges, of either kind, in place of what `tests` says.
///
/// Scenario: on a graph where `a.py` reaches `c.py` through `b.py` and through the test file `t.py`, two routes of one length of which the one through `b.py` comes first, a case judges a forbid of `a.py` and `b.py` to `c.py` whose `universe` is the four files less `b.py`; it is checked on the model.
///
/// Expected behavior:
/// - the case holds, having compared one judgment: the forbid is broken by `a.py` alone, `b.py` being no member, and by the chain through the test file, `b.py` being no file of a route.
#[test]
fn a_rule_s_universe_names_the_files_that_it_judges_in_a_case() {
    let checked = checked("named.md", NAMED, &Model, &pages());

    assert_eq!(
        checked.map(|(held, _)| held),
        Ok(Held {
            judged: 1,
            selected: 0
        })
    );
}

/// A rule that gives `universe` and `tests` is refused at the line of its `tests`, whatever `tests` says.
///
/// Scenario: the planted case's forbid is given `universe = ["a.py"]` and then `tests = true` after its `to`; then the same with `tests = false`.
///
/// Expected behavior:
/// - each fails once, at the line of `tests`, 14, as a rule that says two of the three.
#[test]
fn a_rule_that_gives_a_universe_and_tests_is_refused_at_its_line() {
    let given = [true, false].map(|tests| {
        planted(
            "to = [\"c.py\"]",
            &format!("to = [\"c.py\"]\nuniverse = [\"a.py\"]\ntests = {tests}"),
        )
    });

    let failures = given.map(|given| checked("planted.md", &given, &Model, &pages()).map(|_| ()));

    let refused = Err(vec![
        "planted.md:14: A rule names its `universe` or says `tests`, and never both: the set of its `universe` says which test files it judges.".to_owned(),
    ]);
    assert_eq!(failures, [refused.clone(), refused]);
}

/// A rule's `universe` that follows an edge or names a member is refused at its line.
///
/// Scenario: the members are six sets, each given as the planted forbid's `universe` after its `to`: the reach of `a.py`, its dependents, its imports, its importers, `self`, and the union of `a.py` and `siblings(self)`.
///
/// Expected behavior:
/// - each fails once, at the line of `universe`, 13, as a set that follows an edge or names a member.
#[test]
fn a_rule_s_universe_that_follows_an_edge_or_names_a_member_is_refused_at_its_line() {
    let members = [
        "{ reach = [\"a.py\"] }",
        "{ dependents = [\"a.py\"] }",
        "{ imports = [\"a.py\"] }",
        "{ importers = [\"a.py\"] }",
        "\"self\"",
        "{ union = [[\"a.py\"], \"siblings(self)\"] }",
    ];

    let failures = members.map(|set| {
        let given = planted(
            "to = [\"c.py\"]",
            &format!("to = [\"c.py\"]\nuniverse = {set}"),
        );
        checked("planted.md", &given, &Model, &pages()).map(|_| ())
    });

    for (set, failure) in members.iter().zip(failures) {
        assert_eq!(
            failure,
            Err(vec![
                "planted.md:13: A `universe` follows no edge and names no member: its set holds paths, units, kinds, `units`, `files` and the operations on them alone.".to_owned()
            ]),
            "{set}"
        );
    }
}
