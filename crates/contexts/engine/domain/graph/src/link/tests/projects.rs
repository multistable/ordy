// SPDX-License-Identifier: MIT OR Apache-2.0
//! The orders that are allowed for a file and the names that several files bear, where projects give the roots: the `__init__.py` files of one namespace package, and a regular package or a module that several projects hold (2.25, 2.36, 2.53 and 2.56 to 2.59 of `docs/spec/graph.md`).

use super::super::{IMPORT_STATEMENT, PARENT_PACKAGE};
use super::{built, defines, from, loaded, module, says, stated};
use crate::{Borne, Certainty, Found, Given, Graph, Head, Loads, Rooted, Way};

/// Returns what is found of the roots where each of `projects` gives its
/// own folder as its one root, inferred.
fn each_at_its_folder(projects: &[&str]) -> Found {
    let rooted = |folder: &&str| {
        let root = (*folder).to_owned();
        let dropped = Vec::new();
        (
            (*folder).to_owned(),
            Rooted::Inferred {
                roots: vec![root],
                dropped,
            },
        )
    };
    Found::Projects(projects.iter().map(rooted).collect())
}

/// The edge that a statement at the top level gives to `to`, of
/// `certainty`, by the label `label`.
fn edge<'given>(
    to: &'given str,
    certainty: Certainty,
    label: &'given str,
) -> (&'given str, Certainty, Loads, &'given str) {
    (to, certainty, Loads::AtImport, label)
}

/// Each `__init__.py` of a namespace package gets the edge as possible, its modules stay certain, and no edge goes from one of them to another.
///
/// Scenario: the projects `.`, `one` and `two` each give their own folder as their root. `one/acme/__init__.py` and `two/acme/__init__.py` each bind `__path__` at their top level; `one/acme/ledger.py` and `two/acme/report.py` hold nothing. `two/app.py` holds `import acme.ledger` and `import acme`; `one/acme/__init__.py` holds `from . import ledger` and `import acme.report`.
///
/// Expected behavior:
/// - `two/app.py` loads `one/acme/ledger.py` by an import statement, certain, and each of the two `__init__.py` both by an import statement and by a parent package, each of those four edges possible;
/// - `one/acme/__init__.py` loads `one/acme/ledger.py` and `two/acme/report.py`, each certain, and has no edge to `two/acme/__init__.py`;
/// - both `__init__.py` have the module name `acme`, which gives the two of them, in the order of their paths;
/// - the names that several files bear are `acme` alone, a namespace package's, with its two files.
#[test]
fn each_init_of_a_namespace_package_gets_the_edge_as_possible_and_its_modules_stay_certain() {
    let extends = || vec![defines("__path__", &[])];
    let own = vec![from(".", "ledger"), module("acme.report")];
    let files = [
        ("one/acme/__init__.py", says(own, extends())),
        ("one/acme/ledger.py", says(vec![], vec![])),
        ("two/acme/__init__.py", says(vec![], extends())),
        ("two/acme/report.py", says(vec![], vec![])),
        (
            "two/app.py",
            says(vec![module("acme.ledger"), module("acme")], vec![]),
        ),
    ];

    let builder = built(&files, &each_at_its_folder(&[".", "one", "two"]));
    let borne = builder.borne();
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let (first, second) = ("one/acme/__init__.py", "two/acme/__init__.py");
    let (sure, may) = (Certainty::Certain, Certainty::Possible);
    let expected = [
        edge(first, may, IMPORT_STATEMENT),
        edge(first, may, PARENT_PACKAGE),
        edge("one/acme/ledger.py", sure, IMPORT_STATEMENT),
        edge(second, may, IMPORT_STATEMENT),
        edge(second, may, PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "two/app.py"), expected);
    let expected = [
        edge("one/acme/ledger.py", sure, IMPORT_STATEMENT),
        edge("two/acme/report.py", sure, IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, first), expected);
    let named = |path: &str| graph.file(path).and_then(|file| graph.module(file));
    assert_eq!((named(first), named(second)), (Some("acme"), Some("acme")));
    let given: Vec<&str> = graph
        .files_of(graph.gives("acme"))
        .into_iter()
        .filter_map(|file| graph.path(file))
        .collect();
    assert_eq!(given, [first, second]);
    assert!(matches!(graph.gives("acme"), Given::Several(_)));
    let namespace = Borne {
        way: Way::NamespacePackage,
        files: vec![first.to_owned(), second.to_owned()],
    };
    assert_eq!(
        borne.into_iter().collect::<Vec<_>>(),
        [("acme".to_owned(), namespace)]
    );
}

/// A regular package that two projects hold is each file's own project's, whole and certain, and a third project's file reads it on each order of the two, every edge possible.
///
/// Scenario: the projects `.`, `one`, `three` and `two` each give their own folder as their root. `one/utils/__init__.py` stands beside `one/utils/x.py`, and `two/utils/__init__.py` alone. `one/first.py`, `two/second.py` and `three/third.py` each hold `import utils.x`, and `three/other.py` holds `import utils.gone`.
///
/// Expected behavior:
/// - `one/first.py` loads its own project's `__init__.py` and `x.py`, each certain, and nothing of `two`;
/// - `two/second.py` loads its own project's `__init__.py`, certain, on the way of its missing import `utils.x`, which names no file, and nothing of `one`;
/// - `three/third.py` loads both `__init__.py` and `one/utils/x.py`, each edge possible, and writes no missing import, since one order finds the module;
/// - `three/other.py` loads both `__init__.py`, each by a possible edge, and writes the missing import `utils.gone`, which every order writes;
/// - the names that several files bear are `utils` alone, a regular package of several projects, with its two files.
#[test]
fn a_regular_package_of_two_projects_is_each_file_s_own_and_a_third_reads_it_once_in_each() {
    let imports = |name: &str| says(vec![module(name)], vec![]);
    let files = [
        ("one/first.py", imports("utils.x")),
        ("one/utils/__init__.py", says(vec![], vec![])),
        ("one/utils/x.py", says(vec![], vec![])),
        ("three/other.py", imports("utils.gone")),
        ("three/third.py", imports("utils.x")),
        ("two/second.py", imports("utils.x")),
        ("two/utils/__init__.py", says(vec![], vec![])),
    ];

    let builder = built(&files, &each_at_its_folder(&[".", "one", "three", "two"]));
    let borne = builder.borne();
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let (first, second) = ("one/utils/__init__.py", "two/utils/__init__.py");
    let (sure, may) = (Certainty::Certain, Certainty::Possible);
    let own = [
        edge(first, sure, PARENT_PACKAGE),
        edge("one/utils/x.py", sure, IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "one/first.py"), own);
    assert_eq!(
        loaded(&graph, "two/second.py"),
        [edge(second, sure, PARENT_PACKAGE)]
    );
    let in_each = [
        edge(first, may, PARENT_PACKAGE),
        edge("one/utils/x.py", may, IMPORT_STATEMENT),
        edge(second, may, PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "three/third.py"), in_each);
    let both = [
        edge(first, may, PARENT_PACKAGE),
        edge(second, may, PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "three/other.py"), both);
    let missing = |path: &str| -> Vec<&str> {
        let imports = graph.missing_from(graph.file(path).unwrap());
        imports.map(|import| import.name).collect()
    };
    assert_eq!(missing("one/first.py"), [""; 0]);
    assert_eq!(missing("two/second.py"), ["utils.x"]);
    assert_eq!(missing("three/third.py"), [""; 0]);
    assert_eq!(missing("three/other.py"), ["utils.gone"]);
    let several = Borne {
        way: Way::SeveralProjects,
        files: vec![first.to_owned(), second.to_owned()],
    };
    assert_eq!(
        borne.into_iter().collect::<Vec<_>>(),
        [("utils".to_owned(), several)]
    );
}

/// A file's own project is the deepest that it stands under, and a project that encloses it is another project.
///
/// Scenario: the projects `.`, `outer` and `outer/inner` each give their own folder as their root, and `outer/pkg/__init__.py` and `outer/inner/pkg/__init__.py` are two regular packages of one name. `outer/app.py`, `outer/inner/app.py` and `top.py` each hold `import pkg`.
///
/// Expected behavior:
/// - `outer/inner/app.py` loads `outer/inner/pkg/__init__.py`, its own project's, certain, and not the enclosing project's;
/// - `outer/app.py` loads `outer/pkg/__init__.py`, certain, and not the inner project's;
/// - `top.py`, whose own project holds none, loads both, each by a possible edge;
/// - `outer/inner/pkg/__init__.py` has the module name `pkg`, its name under its own project's root.
#[test]
fn a_file_s_own_project_is_the_deepest_and_an_enclosing_project_is_another() {
    let imports = || says(vec![module("pkg")], vec![]);
    let files = [
        ("outer/app.py", imports()),
        ("outer/inner/app.py", imports()),
        ("outer/inner/pkg/__init__.py", says(vec![], vec![])),
        ("outer/pkg/__init__.py", says(vec![], vec![])),
        ("top.py", imports()),
    ];

    let builder = built(&files, &each_at_its_folder(&[".", "outer", "outer/inner"]));
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let (inner, outer) = ("outer/inner/pkg/__init__.py", "outer/pkg/__init__.py");
    let (sure, may) = (Certainty::Certain, Certainty::Possible);
    assert_eq!(
        loaded(&graph, "outer/inner/app.py"),
        [edge(inner, sure, IMPORT_STATEMENT)]
    );
    assert_eq!(
        loaded(&graph, "outer/app.py"),
        [edge(outer, sure, IMPORT_STATEMENT)]
    );
    let both = [
        edge(inner, may, IMPORT_STATEMENT),
        edge(outer, may, IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "top.py"), both);
    let named = graph.file(inner).and_then(|file| graph.module(file));
    assert_eq!(named, Some("pkg"));
}

/// A file that stands under the top alone is of the top's project, so a module that the top holds is its own project's, taken for certain over another project's.
///
/// Scenario: the projects `.` and `pa` each give their own folder as their root, and each holds `tool.py`. `app.py`, which stands under no project but the top, holds `import tool`. On the path of the top's project, its root first, Python loads `tool.py` of the top.
///
/// Expected behavior:
/// - `app.py` loads `tool.py` of the top, certain, and has no edge to `pa/tool.py`.
#[test]
fn a_file_under_the_top_alone_is_of_the_top_s_project() {
    let files = [
        ("app.py", says(vec![module("tool")], vec![])),
        ("pa/tool.py", says(vec![], vec![])),
        ("tool.py", says(vec![], vec![])),
    ];

    let builder = built(&files, &each_at_its_folder(&[".", "pa"]));
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    assert_eq!(
        loaded(&graph, "app.py"),
        [edge("tool.py", Certainty::Certain, IMPORT_STATEMENT)]
    );
}

/// No edge goes from one `__init__.py` of a namespace package to another: its statements are read on the orders on which it is the package's file, and on those Python never runs the other.
///
/// Scenario: the projects `a`, `b` and `d` each give their own folder as their root. `a/ns/__init__.py` binds `__path__` and holds `from . import m`; `b/ns/__init__.py` binds `__path__`, beside the module `b/ns/m.py`; and `d/u.py` holds `import ns`. The codebase is linked with no root given, and then under the roots given with `b` first. With `a` first Python runs `a/ns/__init__.py` as `ns` and loads `ns.m` from the portion of `b`; with `b` first it takes the `__init__.py` of `b` for `ns`, and gives the one of `a` by no name.
///
/// Expected behavior:
/// - with no root given, `a/ns/__init__.py` bears the name `ns`, names `b/ns/m.py` for certain, and has no edge to `b/ns/__init__.py`;
/// - `d/u.py` has a possible edge to each `__init__.py`;
/// - under the roots given with `b` first, `a/ns/__init__.py` has no module name.
#[test]
fn no_edge_goes_from_one_init_of_a_namespace_package_to_another() {
    let extends = || vec![defines("__path__", &[])];
    let files = [
        ("a/ns/__init__.py", says(vec![from(".", "m")], extends())),
        ("b/ns/__init__.py", says(vec![], extends())),
        ("b/ns/m.py", says(vec![], vec![])),
        ("d/u.py", says(vec![module("ns")], vec![])),
    ];

    let by_projects = built(&files, &each_at_its_folder(&["a", "b", "d"]));
    let by_projects = by_projects.freeze().unwrap();
    let given = Found::Given(["b", "a", "d"].map(str::to_owned).to_vec());
    let given = built(&files, &given).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&by_projects);
    let hidden: Graph<'_, Head> = Graph::of(&given);

    let (first, second) = ("a/ns/__init__.py", "b/ns/__init__.py");
    let (sure, may) = (Certainty::Certain, Certainty::Possible);
    let named = graph.file(first).and_then(|file| graph.module(file));
    assert_eq!(named, Some("ns"));
    assert_eq!(
        loaded(&graph, first),
        [edge("b/ns/m.py", sure, IMPORT_STATEMENT)]
    );
    let each = [
        edge(first, may, IMPORT_STATEMENT),
        edge(second, may, IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "d/u.py"), each);
    let named = hidden.file(first).and_then(|file| hidden.module(file));
    assert_eq!(named, None);
}

/// An edge of `from p import x` is possible where the package's file may make the name and loads the module on some allowed orders alone.
///
/// Scenario: four projects each give their own folder as their root: `a`, `a/p`, which stands inside it, `c` and `d`. `a/p/__init__.py` binds the name `x` and holds `import x`, beside the module `a/p/x.py`; the root `a/p` gives that same module the bare name `x` where it stands before the root of `c`, which holds a module `x` too. `d/u.py` holds `from p import x`. On the orders that have the root of `c` before `a/p`, the package's file binds `x` without loading `p.x`.
///
/// Expected behavior:
/// - `d/u.py` has a certain edge by a parent package to `a/p/__init__.py`;
/// - its edge by an import statement to `a/p/x.py` is possible.
#[test]
fn an_edge_is_possible_where_the_package_s_file_loads_the_module_on_some_orders_alone() {
    let init = says(vec![module("x")], vec![defines("x", &[])]);
    let files = [
        ("a/p/__init__.py", init),
        ("a/p/x.py", says(vec![], vec![])),
        ("c/x.py", says(vec![], vec![])),
        ("d/u.py", says(vec![from("p", "x")], vec![])),
    ];

    let builder = built(&files, &each_at_its_folder(&["a", "a/p", "c", "d"]));
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        edge("a/p/__init__.py", Certainty::Certain, PARENT_PACKAGE),
        edge("a/p/x.py", Certainty::Possible, IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "d/u.py"), expected);
}

/// Where one project gives both roots that hold an `__init__.py` of a namespace package, the importing file's own project stays first: two projects must give such roots for the projects to stand in any order.
///
/// Scenario: the project `one` states two roots, `one/src` and then `one/lib`, and each holds a package `ns` whose `__init__.py` binds `__path__`, the later root's with a module `y`; the project `two` holds a folder `ns` with a module `y` and no `__init__.py`. `two/u.py` holds `import ns.y`, and so does `one/src/v.py`. Two roots hold an `__init__.py` of `ns`, and one project alone gives them.
///
/// Expected behavior:
/// - `two/u.py` names its own project's `y` for certain, with the earlier root's `__init__.py` on the way for certain, and has no edge to the `y` of `one/lib`;
/// - `one/src/v.py` names the `y` of `one/lib` for certain, with the earlier root's `__init__.py` on the way for certain, and has no edge to the `y` of `two`.
#[test]
fn the_own_project_stays_first_where_one_project_gives_both_roots_that_hold_an_init() {
    let extends = || vec![defines("__path__", &[])];
    let asks = || says(vec![module("ns.y")], vec![]);
    let files = [
        ("one/lib/ns/__init__.py", says(vec![], extends())),
        ("one/lib/ns/y.py", says(vec![], vec![])),
        ("one/src/ns/__init__.py", says(vec![], extends())),
        ("one/src/v.py", asks()),
        ("two/ns/y.py", says(vec![], vec![])),
        ("two/u.py", asks()),
    ];
    let found = stated(&[("one", &["one/src", "one/lib"]), ("two", &["two"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let sure = Certainty::Certain;
    let another = [
        edge("one/src/ns/__init__.py", sure, PARENT_PACKAGE),
        edge("two/ns/y.py", sure, IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "two/u.py"), another);
    let its_own = [
        edge("one/lib/ns/y.py", sure, IMPORT_STATEMENT),
        edge("one/src/ns/__init__.py", sure, PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "one/src/v.py"), its_own);
}

/// An edge of `from p import sub` is certain where two statements of the package's file load the module between them, each on the orders on which the other does not.
///
/// Scenario: the top project gives the roots `.` and then `c1`; the project `a` its own folder; the project `a/p` the roots `a/p` and then `c2`; and the project `d` its own folder. `a/p/__init__.py` binds the name `sub` and holds `import sub` and `import a.p.sub`, beside the package `a/p/sub`. The bare name `sub` is that package where the root `a/p` stands before `c1`, which holds a module `sub`; and `a.p.sub` is that package where the top stands before `c2`, which holds a package `a` with its own `a.p.sub`. The top's project brings `c1` and the project `a/p` brings `c2`, so on every allowed order one of the two statements loads the package. `d/u.py` holds `from p import sub`.
///
/// Expected behavior:
/// - `d/u.py` names `a/p/sub/__init__.py` for certain, with `a/p/__init__.py` on the way for certain, though neither statement of that file loads the package on every order.
#[test]
fn an_edge_is_certain_where_two_statements_of_the_package_s_file_load_the_module_between_them() {
    let init = says(
        vec![module("sub"), module("a.p.sub")],
        vec![defines("sub", &[])],
    );
    let empty = || says(vec![], vec![]);
    let files = [
        ("a/__init__.py", empty()),
        ("a/p/__init__.py", init),
        ("a/p/sub/__init__.py", empty()),
        ("c1/sub.py", empty()),
        ("c2/a/__init__.py", empty()),
        ("c2/a/p/__init__.py", empty()),
        ("c2/a/p/sub.py", empty()),
        ("d/u.py", says(vec![from("p", "sub")], vec![])),
    ];
    let found = stated(&[
        (".", &[".", "c1"]),
        ("a", &["a"]),
        ("a/p", &["a/p", "c2"]),
        ("d", &["d"]),
    ]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        edge("a/p/__init__.py", Certainty::Certain, PARENT_PACKAGE),
        edge("a/p/sub/__init__.py", Certainty::Certain, IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "d/u.py"), expected);
}
