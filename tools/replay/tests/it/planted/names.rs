// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case's imports and importers, each given a point of its own or following its rule's, and refused mechanisms; and the keys of a rule said `false`, a bound's universe on its two sides, and a `tests` that is no truth.

use model::Model;

use crate::case::checked;
use crate::first::Held;

use super::given::{pages, planted};

/// A case whose sets ask imports up to their own point and importers given
/// none, and whose bound counts imports given none, in a rule up to
/// `at-import`.
const NAMES: &str = r#"# Imports up to a point

```toml layer-1
[graphs.tree]
files = ["a.py", "b.py", "c.py"]
certain = [["a.py", "b.py", "later"], ["a.py", "c.py"]]

[[rules]]
id = "a-names-nothing-at-import"
form = "bound"
count = { imports = ["a.py"] }
at_most = 0
when = "at-import"

[[judged]]
rule = "a-names-nothing-at-import"
side = "upper"
on = "tree"
verdict = "broken"
breaches = [
  { count = 1, counted = ["c.py"], certainty = "certain" },
]

[[selected]]
on = "tree"
selector = { imports = ["a.py"], when = "at-import" }
files = ["c.py"]

[[selected]]
on = "tree"
selector = { importers = ["b.py"] }
files = ["a.py"]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "a.py" = "import c\n" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 4
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// Imports given a point of their own follow it, imports given none follow their rule's point, and importers asked outside a rule follow every edge.
///
/// Scenario: on a graph where `a.py` names `b.py` later and `c.py` at import, a case asks the imports of `a.py` up to `at-import`, the importers of `b.py` given no point, and judges a bound, up to `at-import`, of at most no file on the imports of `a.py` given no point; it is checked on the model.
///
/// Expected behavior:
/// - the case holds, having compared one judgment and two sets: the imports up to `at-import` are `c.py`, the importers of `b.py` are `a.py`, and the bound counts `c.py` alone.
#[test]
fn imports_follow_their_own_point_or_their_rule_s_in_a_case() {
    let checked = checked("names.md", NAMES, &Model, &pages());

    assert_eq!(
        checked.map(|(held, _)| held),
        Ok(Held {
            judged: 1,
            selected: 2
        })
    );
}

/// Imports given mechanisms are refused at their line, since a name is by an import statement alone.
///
/// Scenario: the planted case's set is given the imports of `a.py` with the mechanisms `import statement`.
///
/// Expected behavior:
/// - it fails once, at the set's selector's line, 24, as no key of its table.
#[test]
fn imports_given_mechanisms_are_refused_at_their_line() {
    let given = planted(
        "selector = { reach = [\"a.py\"] }",
        "selector = { imports = [\"a.py\"], mechanisms = [\"import statement\"] }",
    );

    let failures = checked("planted.md", &given, &Model, &pages()).map(|_| ());

    assert_eq!(
        failures,
        Err(vec![
            "planted.md:24: `mechanisms` is no key of this table.".to_owned()
        ])
    );
}

/// A case whose rules say `direct = false` and `tests = false`, and whose
/// bound of two sides judges the tests too, on a graph where `a.py` reaches
/// `b.py` through the test file `t.py`.
const KEYS: &str = r#"# Keys said false, and a bound of two sides

```toml layer-1
[graphs.tree]
files = ["a.py", "b.py", "t.py"]
tests = ["t.py"]
certain = [["a.py", "t.py"], ["t.py", "b.py"]]

[[rules]]
id = "a-reaches-no-b"
form = "forbid"
subject = ["a.py"]
to = ["b.py"]
tests = false

[[rules]]
id = "a-loads-no-b"
form = "forbid"
subject = ["a.py"]
to = ["b.py"]
direct = false
tests = true

[[rules]]
id = "a-reaches-three"
form = "bound"
subject = ["a.py"]
count = { reach = "self" }
at_least = 3
at_most = 2
tests = true

[[judged]]
rule = "a-reaches-no-b"
on = "tree"
verdict = "kept"
breaches = []

[[judged]]
rule = "a-loads-no-b"
on = "tree"
verdict = "broken"
breaches = [
  { member = "a.py", reached = "b.py", chain = ["a.py", "t.py", "b.py"], certainty = "certain" },
]

[[judged]]
rule = "a-reaches-three"
side = "lower"
on = "tree"
verdict = "kept"
breaches = []

[[judged]]
rule = "a-reaches-three"
side = "upper"
on = "tree"
verdict = "broken"
breaches = [
  { member = "a.py", count = 3, counted = ["a.py", "b.py", "t.py"], certainty = "certain" },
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

/// A rule that says `tests = false` judges the source files alone, one that says `direct = false` judges what its members reach, and each side of a bound of two sides takes the bound's universe.
///
/// Scenario: on a graph where `a.py` loads the test file `t.py` and `t.py` loads `b.py`, a case judges a forbid of `a.py` to `b.py` saying `tests = false`; the same forbid saying `direct = false` and judging the tests too; and a bound of `a.py` on its reach, at least three and at most two files, judging the tests too; it is checked on the model.
///
/// Expected behavior:
/// - the case holds, having compared four judgments: the forbid that says `tests = false` is kept, the route passing a test file; the one that says `direct = false` is broken by the chain through `t.py`; the bound's lower side is kept and its upper side broken, each counting `t.py`.
#[test]
fn keys_said_false_read_as_left_out_and_a_bound_s_two_sides_take_its_universe() {
    let checked = checked("keys.md", KEYS, &Model, &pages());

    assert_eq!(
        checked.map(|(held, _)| held),
        Ok(Held {
            judged: 4,
            selected: 0
        })
    );
}

/// A rule's `tests` that is no truth is refused at its line.
///
/// Scenario: the planted case's forbid is given `tests = "yes"` after its `to`.
///
/// Expected behavior:
/// - it fails once, at that line, 13, as neither `true` nor `false`.
#[test]
fn a_rule_s_tests_that_is_no_truth_is_refused_at_its_line() {
    let given = planted("to = [\"c.py\"]", "to = [\"c.py\"]\ntests = \"yes\"");

    let failures = checked("planted.md", &given, &Model, &pages()).map(|_| ());

    assert_eq!(
        failures,
        Err(vec![
            "planted.md:13: The value is neither `true` nor `false`.".to_owned()
        ])
    );
}

/// A table of a selector that holds one operator and a key beside it is refused at its line, the key never read as nothing.
///
/// Scenario: the planted case's set is given the selector `kind:test` with the point `loaded` beside it, a key that a kind does not take.
///
/// Expected behavior:
/// - it fails once, at the set's selector's line, 24, saying what a table of a selector holds.
#[test]
fn a_table_of_one_operator_and_a_key_beside_it_is_refused_at_its_line() {
    let given = planted(
        "selector = { reach = [\"a.py\"] }",
        "selector = { kind = \"test\", when = \"loaded\" }",
    );

    let failures = checked("planted.md", &given, &Model, &pages()).map(|_| ());

    assert_eq!(
        failures,
        Err(vec!["planted.md:24: A table of a selector holds one operator, and nothing else but the point and the mechanisms of a reach or of dependents, and the point of imports or of importers.".to_owned()])
    );
}
