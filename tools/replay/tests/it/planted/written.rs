// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph given as its codebase is written: its roots and its statements read into edges by the reference model, the external packages and the missing imports that it states held to what the statements keep, each statement that cannot be read refused at its line, each statement placed on the line of its place in the list, and a name that a file binds read as a possible edge.

use model::Model;
use model::written::{Entering, Found, Statement, read};
use toml::de::DeTable;

use crate::case::checked;
use crate::first::fields::Fields;
use crate::first::{At, Held, placed};

use super::given::{pages, planted};

/// A case whose graph is given as written: `app.py` imports `pkg.core` and,
/// later, `requests`, which the codebase does not hold, and `pkg/core.py`
/// imports `pkg.gone`, which the package does not hold. Its statements
/// stand on lines 8 to 10, and what they keep on lines 12 and 13.
const WRITTEN: &str = r#"# A graph given as its codebase is written

```toml layer-1
[graphs.tree]
files = ["app.py", "pkg/__init__.py", "pkg/core.py"]
roots = ["."]
written = [
  { in = "app.py", import = "pkg.core" },
  { in = "app.py", import = "requests", stands = "later" },
  { in = "pkg/core.py", import = "pkg.gone" },
]
external = [["app.py", "requests", "later"]]
missing = [["pkg/core.py", "pkg.gone", "at import"]]

[[rules]]
id = "app-reaches-no-package-file"
form = "forbid"
subject = ["app.py"]
to = ["pkg/__init__.py"]

[[judged]]
rule = "app-reaches-no-package-file"
on = "tree"
verdict = "broken"
breaches = [
  { member = "app.py", reached = "pkg/__init__.py", chain = ["app.py", "pkg/__init__.py"], certainty = "certain" },
]

[[selected]]
on = "tree"
selector = { imports = ["pkg/core.py"] }
files = []

[[selected]]
on = "tree"
selector = { reach = ["pkg/core.py"] }
files = ["pkg/__init__.py", "pkg/core.py"]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "app.py" = "import pkg.core\n" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 4
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// The case `WRITTEN` with `from` replaced by `to`, once.
fn written(from: &str, to: &str) -> String {
    assert!(WRITTEN.contains(from), "the case holds {from:?}");
    WRITTEN.replacen(from, to, 1)
}

/// A graph given as written is read into its edges, to the file that each statement names and to each package on the way, and a missing import names no file and loads the files on its way.
///
/// Scenario: a case gives its graph as three files under the top and three statements: `app.py` imports `pkg.core` and, later, `requests`, and `pkg/core.py` imports `pkg.gone`. It states the one external package and the one missing import, judges a forbid of `app.py` to `pkg/__init__.py`, and asks the imports of `pkg/core.py` and what it reaches; it is checked on the model.
///
/// Expected behavior:
/// - the case holds, having compared one judgment and two sets: the forbid is broken by the one hop to the package's file, loaded on the way to `pkg.core`; and `pkg/core.py` names no file by its missing import, and its reach holds the package's file, loaded on its way, beside itself.
#[test]
fn a_graph_given_as_written_is_read_into_its_edges_in_a_case() {
    let checked = checked("written.md", WRITTEN, &Model, &pages());

    assert_eq!(
        checked.map(|(held, _)| held),
        Ok(Held {
            judged: 1,
            selected: 2
        })
    );
}

/// A statement of a graph that cannot be read, or that Python could not write, is refused at its line.
///
/// Scenario: the members are eleven changes of the case, one at a time: its first statement put in `main.py`, no file of the graph; that statement given `from` beside `import`; its second statement said to stand `soon`; and its third written from `pkg..core`, from `.class`, as `import pkg..core`, as `import my-mod`, as `import class.x`, as importing the name `core.x`, as importing no name, and as importing the name `*`.
///
/// Expected behavior:
/// - the statement in `main.py`, and the one with `from` beside `import`, each fail at line 8;
/// - `soon` fails at line 9 as no hop word;
/// - each of the eight others fails at line 10: the five names with a part that is empty, no identifier or a keyword, the relative one among them, as no dotted name, the two names imported as no name that a statement imports, and the empty list as importing no name.
#[test]
fn a_statement_that_cannot_be_read_or_that_python_cannot_write_is_refused_at_its_line() {
    let first = "{ in = \"app.py\", import = \"pkg.core\" }";
    let third = "import = \"pkg.gone\"";
    let no_name = |name: &str| {
        format!(
            "written.md:10: `{name}` is no name that a statement imports: it is no identifier, or is a keyword."
        )
    };
    let members = [
        (first, "{ in = \"main.py\", import = \"pkg.core\" }", "written.md:8: `main.py` is no file of the graph, so it holds no statement.".to_owned()),
        (first, "{ in = \"app.py\", import = \"pkg.core\", from = \"pkg\" }", "written.md:8: A statement is `import`, a dotted name; or `from` with `names`; or `from` with `star = true`.".to_owned()),
        ("stands = \"later\"", "stands = \"soon\"", "written.md:9: `soon` is none of `at import`, `later`, `for types only`.".to_owned()),
        (third, "from = \"pkg..core\", names = [\"x\"]", "written.md:10: `pkg..core` is no dotted name, and no dots with a dotted name or none after them.".to_owned()),
        (third, "from = \".class\", names = [\"x\"]", "written.md:10: `.class` is no dotted name, and no dots with a dotted name or none after them.".to_owned()),
        (third, "import = \"pkg..core\"", "written.md:10: `pkg..core` is no dotted name.".to_owned()),
        (third, "import = \"my-mod\"", "written.md:10: `my-mod` is no dotted name.".to_owned()),
        (third, "import = \"class.x\"", "written.md:10: `class.x` is no dotted name.".to_owned()),
        (third, "from = \"pkg\", names = [\"core.x\"]", no_name("core.x")),
        (third, "from = \"pkg\", names = []", "written.md:10: A `from` imports one name at least, and `names` holds none.".to_owned()),
        (third, "from = \"pkg\", names = [\"*\"]", no_name("*")),
    ];

    let failures = members.each_ref().map(|(from, to, _)| {
        checked("written.md", &written(from, to), &Model, &pages()).map(|_| ())
    });

    for ((_, to, expected), failure) in members.iter().zip(failures) {
        assert_eq!(failure, Err(vec![expected.clone()]), "{to}");
    }
}

/// A graph whose statements keep other external packages or missing imports than it states, or that gives `roots`, `binds`, `external` or `missing` without what they go with, is refused at its line.
///
/// Scenario: the members are four changes of the case, one at a time: its `roots` left out; its `external` left empty; its `external` given one package more than the statements name; and its `missing` given the hop word `later`. Then the planted case, whose graph gives its edges, is given `external = []`, then `binds = []`, and then `missing = []`, after them.
///
/// Expected behavior:
/// - with no `roots`, the case fails at the statements' line, then 6, as a graph that gives its statements with neither `roots` nor `projects`;
/// - the empty `external`, the one with a package more, and the `missing` that stands otherwise, each fail at the statements' line, 7, naming what the statements keep and what the graph states;
/// - the planted case fails at the line of the stray key, 7, for each of the three.
#[test]
fn a_graph_that_keeps_otherwise_than_it_states_or_gives_a_stray_key_is_refused_at_its_line() {
    let alone = "A graph that is read from its statements gives `written` with `roots` or with `projects`, one of the two, and `binds`, `external` and `missing` with them alone.";
    let external = "external = [[\"app.py\", \"requests\", \"later\"]]";
    let kept = "(\"app.py\", \"requests\", Later)";
    let members = [
        ("roots = [\".\"]\n", "", format!("written.md:6: {alone}")),
        (external, "external = []", format!("written.md:7: The statements keep the external packages {{{kept}}}, and the graph states {{}}.")),
        (external, "external = [[\"app.py\", \"requests\", \"later\"], [\"app.py\", \"zz\", \"later\"]]", format!("written.md:7: The statements keep the external packages {{{kept}}}, and the graph states {{{kept}, (\"app.py\", \"zz\", Later)}}.")),
        ("\"pkg.gone\", \"at import\"", "\"pkg.gone\", \"later\"", "written.md:7: The statements keep the missing imports {(\"pkg/core.py\", \"pkg.gone\", AtImport)}, and the graph states {(\"pkg/core.py\", \"pkg.gone\", Later)}.".to_owned()),
    ];
    let edges = "certain = [[\"a.py\", \"b.py\"], [\"b.py\", \"c.py\"]]";

    let failures = members.each_ref().map(|(from, to, _)| {
        checked("written.md", &written(from, to), &Model, &pages()).map(|_| ())
    });
    let stray = ["external", "binds", "missing"].map(|key| {
        let given = planted(edges, &format!("{edges}\n{key} = []"));
        checked("planted.md", &given, &Model, &pages()).map(|_| ())
    });

    for ((_, to, expected), failure) in members.iter().zip(failures) {
        assert_eq!(failure, Err(vec![expected.clone()]), "{to}");
    }
    let refused = Err(vec![format!("planted.md:7: {alone}")]);
    assert_eq!(stray, [refused.clone(), refused.clone(), refused]);
}

/// A case whose statement imports from a package a name that the package's
/// file binds at its top level, beside a module of that name. Its statement
/// stands on line 8, its `binds` on line 10 and its verdict on line 21.
const BOUND: &str = r#"# A name that a package's file binds

```toml layer-1
[graphs.tree]
files = ["p/__init__.py", "p/n.py", "p/other.py", "q.py"]
roots = ["."]
written = [
  { in = "q.py", from = "p", names = ["n"] },
]
binds = [["p/__init__.py", "n"]]

[[rules]]
id = "q-loads-no-n"
form = "forbid"
subject = ["q.py"]
to = ["p/n.py"]

[[judged]]
rule = "q-loads-no-n"
on = "tree"
verdict = "possibly broken"
breaches = [
  { member = "q.py", reached = "p/n.py", chain = ["q.py", "p/n.py"], certainty = "possible" },
]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "q.py" = "from p import n\n" }

[[commands]]
line = 'ordy check'
words = ["check"]
exit = 0
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// The line of `BOUND` that states what the package's file binds.
const BINDS: &str = "binds = [[\"p/__init__.py\", \"n\"]]\n";

/// Returns what checking `BOUND` on the model gives, with `from` replaced by `to`, once: what the case compared, or its failures.
fn bound(from: &str, to: &str) -> Result<(usize, usize), Vec<String>> {
    assert!(BOUND.contains(from), "the case holds {from:?}");
    let case = BOUND.replacen(from, to, 1);
    checked("bound.md", &case, &Model, &pages()).map(|(held, _)| (held.judged, held.selected))
}

/// The edge of `from p import n` to the module `p.n` is possible in a case where the package's file makes `n` without loading `p.n`, and certain where it makes none, or loads the module itself.
///
/// Scenario: a case gives the package `p`, its modules `n` and `other`, and `q.py`, which holds `from p import n`, states that `p/__init__.py` binds `n`, and judges a forbid of `q.py` to `p/n.py` as possibly broken, by one possible breach. It is checked on the model as given; with `__getattr__` bound in place of `n`; with no name bound and the package's file holding `from .other import *`; with its `binds` left out; and as given, with the package's file holding `from . import n` beside.
///
/// Expected behavior:
/// - as given, with `__getattr__` bound, and with the star import, the case holds, having compared one judgment and no set;
/// - with no name bound, the case fails first at its verdict, then on line 20: the edge is certain, and the forbid broken;
/// - with the package's file importing `n` itself, it fails first at its verdict, then on line 22, in the same words.
#[test]
fn a_name_that_a_package_s_file_makes_gives_a_possible_edge_in_a_case_unless_it_loads_the_module() {
    let asked = "  { in = \"q.py\", from = \"p\", names = [\"n\"] },\n";
    let star = "  { in = \"p/__init__.py\", from = \".other\", star = true },\n";
    let own = "  { in = \"p/__init__.py\", from = \".\", names = [\"n\"] },\n";

    let possible = [
        bound(BINDS, BINDS),
        bound(BINDS, "binds = [[\"p/__init__.py\", \"__getattr__\"]]\n"),
        bound(&format!("{asked}]\n{BINDS}"), &format!("{asked}{star}]\n")),
    ];
    let certain = [bound(BINDS, ""), bound(asked, &format!("{asked}{own}"))]
        .map(|failure| failure.map_err(|lines| lines.into_iter().next()));

    let broken = |line: u32| {
        Err(Some(format!(
            "bound.md:{line}: The verdict is Broken, where the case expects PossiblyBroken."
        )))
    };
    assert_eq!(possible, [Ok((1, 0)), Ok((1, 0)), Ok((1, 0))]);
    assert_eq!(certain, [broken(20), broken(22)]);
}

/// An item of `binds` that names no file of the graph, or a name that no file can bind, is refused at its line.
///
/// Scenario: the members are four changes of the case's `binds`, one at a time: its file given as `p/gone.py`, no file of the graph; its name given as `my-name`, no identifier; its name given as `class`, a keyword; and its item given a third part.
///
/// Expected behavior:
/// - each fails at the item's line, 10, as no list of a file of the graph and a name that it binds.
#[test]
fn an_item_of_binds_that_names_no_file_of_the_graph_or_no_name_is_refused_at_its_line() {
    let members = [
        "binds = [[\"p/gone.py\", \"n\"]]\n",
        "binds = [[\"p/__init__.py\", \"my-name\"]]\n",
        "binds = [[\"p/__init__.py\", \"class\"]]\n",
        "binds = [[\"p/__init__.py\", \"n\", \"later\"]]\n",
    ];

    let failures = members.map(|to| bound(BINDS, to));

    let refused = "bound.md:10: An item of `binds` is a list of a file of the graph and a name that it binds, an identifier that is no keyword.";
    for (to, failure) in members.iter().zip(failures) {
        assert_eq!(failure, Err(vec![refused.to_owned()]), "{to}");
    }
}

/// Each statement of a graph given as written stands on the line of its place in the list, counted from 1, and every import of one statement on that statement's line.
///
/// Scenario: the runner places a list of four statements for the files `app.py` and `kit/__init__.py`: `import kit`; `from kit import saw, drill`, one statement that imports two names; `from kit import *`, written later; and, in `kit/__init__.py`, `import numpy`.
///
/// Expected behavior:
/// - five imports are read, in the list's order: four of `app.py`, then one of `kit/__init__.py`;
/// - they stand on the lines 1, 2, 2, 3 and 4: the two names of the second statement share its line, and the third statement stands on line 3, its place among the statements and not among the imports.
#[test]
fn each_statement_of_a_graph_given_as_written_stands_on_the_line_of_its_place_in_the_list() {
    let text = r#"written = [
  { in = "app.py", import = "kit" },
  { in = "app.py", from = "kit", names = ["saw", "drill"] },
  { in = "app.py", from = "kit", star = true, stands = "later" },
  { in = "kit/__init__.py", import = "numpy" },
]
"#;
    let at = At {
        case: "placed.md",
        text,
        line: 1,
    };
    let document = DeTable::parse(text).unwrap();
    let mut fields = Fields::new(at, document.get_ref(), 0);
    let statements = fields.required("written").unwrap();
    let files = ["app.py", "kit/__init__.py"].map(str::to_owned);

    let imports = placed(at, statements, &files).unwrap();

    let stood: Vec<(&str, u32)> = imports
        .iter()
        .map(|(file, import)| (file.as_str(), import.line.get()))
        .collect();
    assert_eq!(
        stood,
        [
            ("app.py", 1),
            ("app.py", 2),
            ("app.py", 2),
            ("app.py", 3),
            ("kit/__init__.py", 4),
        ]
    );
}

/// Each statement of a graph given as written is the statement of its place in the list, so that two statements of one file that name one external package are kept as two.
///
/// Scenario: the runner places a list of three statements of `app.py`: `import numpy`, `import numpy` once more, and `from numpy import array, zeros`, one statement that imports two names. The imports are read by the reference model under the top.
///
/// Expected behavior:
/// - the four imports are numbered 1, 2, 3 and 3: the two names of the third statement share its number;
/// - the reading keeps three statements as naming the external package `numpy`, the first, the second and the third, each once.
#[test]
fn each_statement_of_a_graph_given_as_written_is_the_statement_of_its_place_in_the_list() {
    let text = r#"written = [
  { in = "app.py", import = "numpy" },
  { in = "app.py", import = "numpy" },
  { in = "app.py", from = "numpy", names = ["array", "zeros"] },
]
"#;
    let at = At {
        case: "numbered.md",
        text,
        line: 1,
    };
    let document = DeTable::parse(text).unwrap();
    let mut fields = Fields::new(at, document.get_ref(), 0);
    let statements = fields.required("written").unwrap();
    let files = ["app.py".to_owned()];

    let imports = placed(at, statements, &files).unwrap();
    let numbers: Vec<Option<u32>> = imports
        .iter()
        .map(|(_, import)| import.statement.map(std::num::NonZeroU32::get))
        .collect();
    let reading = read(&model::Codebase {
        files: files.to_vec(),
        found: Found::Given(vec![".".to_owned()]),
        imports,
        binds: Vec::new(),
        installs: Vec::new(),
    });

    assert_eq!(numbers, [Some(1), Some(2), Some(3), Some(3)]);
    let kept: Vec<Statement> = reading
        .entering
        .iter()
        .map(|Entering { statement, .. }| *statement)
        .collect();
    let numbered = |number: u32| Statement::Numbered(std::num::NonZeroU32::new(number).unwrap());
    assert_eq!(kept, [numbered(1), numbered(2), numbered(3)]);
}
