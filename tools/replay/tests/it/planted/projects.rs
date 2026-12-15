// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph given as its codebase is written, by its projects: each file's statements read by the reference model on the orders of the roots that are allowed for them, and a list of projects that cannot be read refused at its line.

use model::Model;

use crate::case::checked;
use crate::first::Held;

use super::given::pages;

/// A case whose graph is given by its projects: `a` and `b` each hold
/// `utils.py`, and `a` and `c` each hold a `main.py` that imports `utils`.
/// Its list of projects stands on lines 6 to 10, each project on a line of
/// its own.
const PROJECTS: &str = r#"# A graph given by its projects

```toml layer-1
[graphs.tree]
files = ["a/main.py", "a/utils.py", "b/utils.py", "c/main.py"]
projects = [
  { folder = "a", roots = ["a"] },
  { folder = "b", roots = ["b"] },
  { folder = "c", roots = ["c"] },
]
written = [
  { in = "a/main.py", import = "utils" },
  { in = "c/main.py", import = "utils" },
]

[[rules]]
id = "a-reaches-no-other-utils"
form = "forbid"
subject = ["a/main.py"]
to = ["b/utils.py"]

[[rules]]
id = "c-reaches-no-utils"
form = "forbid"
subject = ["c/main.py"]
to = ["a/utils.py", "b/utils.py"]

[[judged]]
rule = "a-reaches-no-other-utils"
on = "tree"
verdict = "kept"
breaches = []

[[judged]]
rule = "c-reaches-no-utils"
on = "tree"
verdict = "possibly broken"
breaches = [
  { member = "c/main.py", reached = "a/utils.py", chain = ["c/main.py", "a/utils.py"], certainty = "possible" },
  { member = "c/main.py", reached = "b/utils.py", chain = ["c/main.py", "b/utils.py"], certainty = "possible" },
]

[[selected]]
on = "tree"
selector = { imports = ["a/main.py"] }
files = ["a/utils.py"]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "a/main.py" = "import utils\n" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 4
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// The case `PROJECTS` with `from` replaced by `to`, once.
fn changed(from: &str, to: &str) -> String {
    assert!(PROJECTS.contains(from), "the case holds {from:?}");
    PROJECTS.replacen(from, to, 1)
}

/// A graph given by its projects is read with each file's own project first: a module that two projects hold is its own project's for a file of either, and each is possible for a file of a third.
///
/// Scenario: a case gives its graph as four files of three projects, each rooted at its own folder: `a` and `b` each hold `utils.py`, and `a/main.py` and `c/main.py` each import `utils`. It judges a forbid of `a/main.py` to the other project's `utils.py`, and a forbid of `c/main.py` to both, and asks the imports of `a/main.py`.
///
/// Expected behavior:
/// - the case holds, having compared two judgments and one set: the first forbid is kept, since `a/main.py` names its own project's module alone; the second is possibly broken, by a possible breach to each module; and `a/main.py` names `a/utils.py`.
#[test]
fn a_graph_given_by_its_projects_is_read_with_each_file_s_own_project_first() {
    let checked = checked("projects.md", PROJECTS, &Model, &pages());

    assert_eq!(
        checked.map(|(held, _)| held),
        Ok(Held {
            judged: 2,
            selected: 1
        })
    );
}

/// A list of projects that cannot be read, one given beside `roots`, a project whose folder holds no file and a file under no project are each refused at their line.
///
/// Scenario: the members are six changes of the case, one at a time: `roots` given beside `projects`, on a line of its own before it; the first project given a key `src`; the second given no root; the third given no `folder`; the first project's folder misspelt `aa`, which holds no file of the graph; and the third project left out of the list, so that `c/main.py` stands under none.
///
/// Expected behavior:
/// - `roots` beside `projects` fails at the line of `roots`, 6, as a graph that gives both;
/// - the stray key fails at its project's line, 7, as no key of the table;
/// - the project with no root fails at its line, 8, as giving none;
/// - the project with no folder fails at its line, 9, as lacking the key;
/// - the misspelt folder fails at its project's line, 7, as one that holds no file of the graph;
/// - the file under no project fails at the line of `projects`, 6, named.
#[test]
fn projects_that_cannot_be_read_or_that_stand_beside_roots_are_refused_at_their_line() {
    let members = [
        (
            "projects = [",
            "roots = [\".\"]\nprojects = [",
            "projects.md:6: A graph that is read from its statements gives `written` with `roots` or with `projects`, one of the two, and `binds`, `external` and `missing` with them alone.",
        ),
        (
            "{ folder = \"a\", roots = [\"a\"] }",
            "{ folder = \"a\", roots = [\"a\"], src = true }",
            "projects.md:7: `src` is no key of this table.",
        ),
        (
            "{ folder = \"b\", roots = [\"b\"] }",
            "{ folder = \"b\", roots = [] }",
            "projects.md:8: A project gives one root at least, and `roots` holds none.",
        ),
        (
            "{ folder = \"c\", roots = [\"c\"] }",
            "{ roots = [\"c\"] }",
            "projects.md:9: The table lacks the key `folder`.",
        ),
        (
            "{ folder = \"a\", roots = [\"a\"] }",
            "{ folder = \"aa\", roots = [\"a\"] }",
            "projects.md:7: The project `aa` holds no file of the graph.",
        ),
        (
            "  { folder = \"c\", roots = [\"c\"] },\n",
            "",
            "projects.md:6: The file `c/main.py` stands under no project of `projects`. List the top, `.`, as a project where a file stands outside the others.",
        ),
    ];

    let failures = members.map(|(from, to, _)| {
        checked("projects.md", &changed(from, to), &Model, &pages()).map(|(held, _)| held)
    });

    for ((_, to, expected), failure) in members.iter().zip(failures) {
        assert_eq!(failure, Err(vec![(*expected).to_owned()]), "{to}");
    }
}

/// A project's second root is tried after its first, in the order given.
///
/// Scenario: the case is changed in one place: the project `a` gives two roots, `a/first`, which holds no file, and then `a`, which holds its two files.
///
/// Expected behavior:
/// - the case holds as before, two judgments and one set: `a/main.py` still names its own project's `utils.py`, which only the second root gives.
#[test]
fn a_project_s_second_root_is_tried_after_its_first() {
    let later = changed(
        "{ folder = \"a\", roots = [\"a\"] }",
        "{ folder = \"a\", roots = [\"a/first\", \"a\"] }",
    );

    let checked = checked("projects.md", &later, &Model, &pages());

    assert_eq!(
        checked.map(|(held, _)| held),
        Ok(Held {
            judged: 2,
            selected: 1
        })
    );
}

/// The case of [`ORDERED`] with its projects in the order `first` and then `second`, and the verdict and the certainty that the order gives.
fn ordered(first: &str, second: &str, verdict: &str, certainty: &str) -> String {
    let project = |folder: &str| format!("{{ folder = \"{folder}\", roots = [\"{folder}\"] }}");
    ORDERED
        .replace("FIRST", &project(first))
        .replace("SECOND", &project(second))
        .replace("VERDICT", verdict)
        .replace("CERTAINTY", certainty)
}

/// A case whose reading turns on the order of its projects: `a` holds a
/// regular package `pkg` with the module `m`, `b` holds a package `pkg`
/// whose `__init__.py` binds `__path__`, and `c/main.py`, of a project
/// that holds neither, imports `pkg.m`. Four words stand for the two
/// projects, the verdict and the certainty.
const ORDERED: &str = r#"# A graph whose projects stand in an order

```toml layer-1
[graphs.tree]
files = ["a/pkg/__init__.py", "a/pkg/m.py", "b/pkg/__init__.py", "c/main.py"]
projects = [
  FIRST,
  SECOND,
  { folder = "c", roots = ["c"] },
]
written = [
  { in = "c/main.py", import = "pkg.m" },
]
binds = [["b/pkg/__init__.py", "__path__"]]

[[rules]]
id = "c-reaches-no-module"
form = "forbid"
subject = ["c/main.py"]
to = ["a/pkg/m.py"]

[[judged]]
rule = "c-reaches-no-module"
on = "tree"
verdict = "VERDICT"
breaches = [
  { member = "c/main.py", reached = "a/pkg/m.py", chain = ["c/main.py", "a/pkg/m.py"], certainty = "CERTAINTY" },
]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "c/main.py" = "import pkg.m\n" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 4
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// The order in which a case gives its projects is no part of its graph: a name that two of them hold is read the same whichever stands first.
///
/// Scenario: the members are two cases of one graph: `a` holds a regular package `pkg` with the module `m`, `b` holds a package `pkg` whose `__init__.py` binds `__path__`, and `c/main.py`, whose own project holds neither, imports `pkg.m`. In the first the projects stand as `a`, `b`, `c`, and in the second as `b`, `a`, `c`. Each is given twice: stating that its forbid from `c/main.py` to `a/pkg/m.py` is broken, by a certain breach, and stating it possibly broken, by a possible one. On every order of a run's path the module loads: from the regular package where `a` stands first, and through the namespace package's path where `b` does.
///
/// Expected behavior:
/// - each of the two holds where it states the forbid broken, by a certain breach;
/// - each fails where it states the forbid possibly broken.
#[test]
fn the_order_in_which_a_case_gives_its_projects_changes_no_verdict() {
    let held = Ok(Held {
        judged: 1,
        selected: 0,
    });
    let judged = |case: String| {
        let checked = checked("ordered.md", &case, &Model, &pages());
        checked.map(|(held, _)| held)
    };

    assert_eq!(judged(ordered("a", "b", "broken", "certain")), held);
    assert_eq!(judged(ordered("b", "a", "broken", "certain")), held);
    assert!(judged(ordered("a", "b", "possibly broken", "possible")).is_err());
    assert!(judged(ordered("b", "a", "possibly broken", "possible")).is_err());
}
