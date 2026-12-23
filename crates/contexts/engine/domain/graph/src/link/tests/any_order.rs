// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names that are kept as a namespace package's, a statement read with the projects in any order on the word of one order, and an order of three projects that no run has (2.36, 2.53 and 2.59 of `docs/spec/graph.md`). Beside the last two stands what `CPython` 3.15.2 answered, isolated, on a tree of the same files.

use super::super::{IMPORT_STATEMENT, PARENT_PACKAGE};
use super::{built, defines, from, loaded, may, module, on_line, said_of, says, stated, sure};
use crate::{Borne, Graph, Head, Way};

/// Returns the facts of an `__init__.py` that binds `__path__` at its top
/// level.
fn extending() -> facts::Facts {
    says(vec![], vec![defines("__path__", &[])])
}

/// Returns the name `name` kept as a namespace package's, borne by `files`.
fn namespace(name: &str, files: &[&str]) -> (String, Borne) {
    let borne = Borne {
        way: Way::NamespacePackage,
        files: files.iter().map(|file| (*file).to_owned()).collect(),
    };
    (name.to_owned(), borne)
}

/// A name is kept as a namespace package's where one order that counts for one of its files gives it so, though another order that counts gives that file as the package's one file.
///
/// Scenario: the projects `r1`, `r2`, `r2/a/b` and `r3` each state their own folder as their root. `r1/a/__init__.py` binds `__path__` and `r2/a/__init__.py` does not; `r2/a/b/__init__.py` binds `__path__`, a file of the project that stands inside `r2`, and `r3/a/b/__init__.py` does not. Where `r1` stands before `r2`, `a` is the package of `r1`, whose path takes the folders `r2/a` and `r3/a`, and where `r2` stands before `r3` the name `a.b` gives the `__init__.py` of `r2`, whose path takes the folder `r3/a/b` with its `__init__.py`. Where `r2` stands before `r1`, `a` is the regular package of `r2`, and `a.b` its one folder's.
///
/// Expected behavior:
/// - the names that several files bear are `a` and `a.b`, each kept as a namespace package's, with its two files.
#[test]
fn a_name_is_kept_as_a_namespace_package_s_where_one_order_that_counts_gives_it_so() {
    let empty = || says(vec![], vec![]);
    let files = [
        ("r1/a/__init__.py", extending()),
        ("r2/a/__init__.py", empty()),
        ("r2/a/b/__init__.py", extending()),
        ("r3/a/b/__init__.py", empty()),
    ];
    let found = stated(&[
        ("r1", &["r1"]),
        ("r2", &["r2"]),
        ("r2/a/b", &["r2/a/b"]),
        ("r3", &["r3"]),
    ]);

    let borne = built(&files, &found).borne();

    let expected = [
        namespace("a", &["r1/a/__init__.py", "r2/a/__init__.py"]),
        namespace("a.b", &["r2/a/b/__init__.py", "r3/a/b/__init__.py"]),
    ];
    assert_eq!(borne, expected.into_iter().collect());
}

/// A name is kept as a namespace package's where it is one for one of the files that bear it, though it is a regular package for another.
///
/// Scenario: the projects `a` and `b` each state their own folder as their root. `a/p/__init__.py` binds `__path__`, and `b/p/__init__.py` does not. For the file of `a`, where `a` stands first, the name `p` gives that file and its path takes the folder `b/p` with its `__init__.py`; for the file of `b`, the name gives a regular package.
///
/// Expected behavior:
/// - the one name that several files bear is `p`, kept as a namespace package's, with its two files.
#[test]
fn a_name_is_kept_as_a_namespace_package_s_where_it_is_one_for_one_of_its_files() {
    let files = [
        ("a/p/__init__.py", extending()),
        ("b/p/__init__.py", says(vec![], vec![])),
    ];
    let found = stated(&[("a", &["a"]), ("b", &["b"])]);

    let borne = built(&files, &found).borne();

    let expected = [namespace("p", &["a/p/__init__.py", "b/p/__init__.py"])];
    assert_eq!(borne, expected.into_iter().collect());
}

/// A statement is read with the projects in any order where its name passes through a namespace package of several `__init__.py` on one order that has its file's own project first, though on another such order it does not.
///
/// Scenario: the projects `a`, `b`, `c`, `e` and `z` each state their own folder as their root. `b/p/__init__.py` and `c/p/__init__.py` each bind `__path__`; `e/p.py` is a module; and `a/p/x.py` and `z/p/x.py` each stand in a folder with no `__init__.py`. `a/u.py` holds `import p.x`. With `a` first, the name passes through the package of two `__init__.py` where `b` or `c` stands before `e`, and gives the module of `e`, in which nothing is looked up, where `e` stands before both. Through the repository's asker `CPython` 3.15.2 answered, on the 120 orders of the five roots: the `__init__.py` of whichever of `b` and `c` stands first among `b`, `c` and `e`, and then the `x.py` of whichever of `a` and `z` stands first, on 80 of them, 20 for each pair; and `[u] e/p.py ! ModuleNotFoundError p.x` on the 40 that have `e` before `b` and `c`.
///
/// Expected behavior:
/// - `a/u.py` has a possible edge to each `__init__.py` on the way, to its own project's `x.py`, to the `x.py` of `z`, which only an order that has `z` before `a` loads, and, by a parent package, to the module of `e`, which the statement loads on the way where it fails;
/// - it writes no missing import, since the statement fails on some orders alone.
#[test]
fn a_statement_is_read_in_any_order_where_its_name_passes_on_one_order_with_its_own_project_first()
{
    let empty = || says(vec![], vec![]);
    let files = [
        ("a/p/x.py", empty()),
        ("a/u.py", says(vec![module("p.x")], vec![])),
        ("b/p/__init__.py", extending()),
        ("c/p/__init__.py", extending()),
        ("e/p.py", empty()),
        ("z/p/x.py", empty()),
    ];
    let own =
        |folder: &'static str| -> (&'static str, Vec<&'static str>) { (folder, vec![folder]) };
    let projects = ["a", "b", "c", "e", "z"].map(own);
    let projects: Vec<(&str, &[&str])> = projects
        .iter()
        .map(|(folder, roots)| (*folder, roots.as_slice()))
        .collect();

    let snapshot = built(&files, &stated(&projects)).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        may("a/p/x.py", IMPORT_STATEMENT),
        may("b/p/__init__.py", PARENT_PACKAGE),
        may("c/p/__init__.py", PARENT_PACKAGE),
        may("e/p.py", PARENT_PACKAGE),
        may("z/p/x.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "a/u.py"), expected);
    assert_eq!(super::lacks(&graph, "a/u.py"), [""; 0]);
}

/// An order that three projects could stand in only round a ring is no allowed order: a file that only such an order would load gets no edge.
///
/// Scenario: the project `pa` states the roots `pa/a` and then `s`; the project `pb` states `s` alone; the project `pc` states `pc/c0` and then `pc/c1`; and the project `pe` its own folder. `pa/a/ns/__init__.py` binds `__path__`; `pc/c0/ns.py` is a module; and `s/ns/x.py` and `pc/c1/ns/x.py` each stand in a folder with no `__init__.py`. `pe/use.py` holds `import ns.x`. For the `x.py` of `pc` to be loaded, `pa/a` would stand before `pc/c0`, so `pa` before `pc`, and `pc/c1` before `s`, so `pc` before whichever of `pa` and `pb` brings `s`: with `pa` bringing it, `pa` before itself; with `pb`, `pb` before `pa`, `pa` before `pc` and `pc` before `pb`. Through the repository's asker `CPython` 3.15.2 answered, on the 24 orders of the four projects, `[use] pa/a/ns/__init__.py s/ns/x.py` on the 12 that have `pa` before `pc`, and `[use] pc/c0/ns.py ! ModuleNotFoundError ns.x` on the 12 others.
///
/// Expected behavior:
/// - `pe/use.py` has a possible edge to the `__init__.py` on the way, to the `x.py` of `s` and, by a parent package, to the module of `pc`, which the statement loads on the way where it fails, and no edge to `pc/c1/ns/x.py`.
#[test]
fn an_order_that_three_projects_could_stand_in_only_round_a_ring_is_no_allowed_order() {
    let empty = || says(vec![], vec![]);
    let files = [
        ("pa/a/ns/__init__.py", extending()),
        ("pc/c0/ns.py", empty()),
        ("pc/c1/ns/x.py", empty()),
        ("pe/use.py", says(vec![module("ns.x")], vec![])),
        ("s/ns/x.py", empty()),
    ];
    let found = stated(&[
        ("pa", &["pa/a", "s"]),
        ("pb", &["s"]),
        ("pc", &["pc/c0", "pc/c1"]),
        ("pe", &["pe"]),
    ]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        may("pa/a/ns/__init__.py", PARENT_PACKAGE),
        may("pc/c0/ns.py", PARENT_PACKAGE),
        may("s/ns/x.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "pe/use.py"), expected);
}

/// A name that passes through a namespace package of several `__init__.py` gives each of them also where one stands under a root that only a project with no file of its own gives.
///
/// Scenario: the project `a` states its own folder as its root, and the project `b`, which holds no file, states the root `a/alt`, a folder of `a`. `a/ns/__init__.py` and `a/alt/ns/__init__.py` each bind `__path__`, and `a/u.py` holds `import ns`. Every file is of the project `a`. With `a` first the name `ns` gives `a/ns/__init__.py`; two roots hold an `__init__.py` of `ns` and two projects give them, so the name is read with the projects in any order, and with `b` first it gives `a/alt/ns/__init__.py`. Through the repository's asker `CPython` 3.15.2 answered `[u] a/ns/__init__.py` with the root `a` before `a/alt`, and `[u] a/alt/ns/__init__.py` with `a/alt` first.
///
/// Expected behavior:
/// - the name `ns` gives both `__init__.py`, in the order of their paths;
/// - `a/alt/ns/__init__.py`, which no order that has its own project first gives for `ns`, has the module name `alt.ns`, by the root `a`;
/// - `a/u.py` has a possible edge to each `__init__.py`.
#[test]
fn a_name_that_passes_gives_each_init_also_under_a_root_of_a_project_with_no_file() {
    let files = [
        ("a/alt/ns/__init__.py", extending()),
        ("a/ns/__init__.py", extending()),
        ("a/u.py", says(vec![module("ns")], vec![])),
    ];
    let found = stated(&[("a", &["a"]), ("b", &["a/alt"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let file = |path: &str| graph.file(path).unwrap();
    let (other, own) = (file("a/alt/ns/__init__.py"), file("a/ns/__init__.py"));
    assert_eq!(graph.files_of(graph.gives("ns")), [other, own]);
    assert_eq!(graph.module(other), Some("alt.ns"));
    let expected = [
        may("a/alt/ns/__init__.py", IMPORT_STATEMENT),
        may("a/ns/__init__.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "a/u.py"), expected);
}

/// A file's own statements give no edge on an allowed order that does not count for the file.
///
/// Scenario: the projects `pa` and `pb` each state their own folder as their root, and the top holds no project. `pa/ns/__init__.py` and `pb/ns/__init__.py` each bind `__path__`; `pa/ns/m.py` holds `import ns`, and `pb/ns/m.py` holds nothing. Two roots hold an `__init__.py` of `ns` and two projects give them, so the statement is read with the projects in any order. With `pa` first the name `ns.m` gives `pa/ns/m.py`, which is its module name; with `pb` first it gives `pb/ns/m.py`, so that order does not count for `pa/ns/m.py`. Through the repository's asker `CPython` 3.15.2 answered `[ns.m] pa/ns/__init__.py` with `pa` first; with `pb` first, where it runs the file by its path and as no module, it answered `[-] pb/ns/__init__.py`.
///
/// Expected behavior:
/// - `pa/ns/m.py` has the module name `ns.m`;
/// - its one edge is to `pa/ns/__init__.py`, for certain: the one order that counts gives it;
/// - it has no edge to `pb/ns/__init__.py`, which Python loads from it only on the order that does not count.
#[test]
fn a_file_s_own_statements_give_no_edge_on_an_order_that_does_not_count_for_it() {
    let files = [
        ("pa/ns/__init__.py", extending()),
        ("pa/ns/m.py", says(vec![module("ns")], vec![])),
        ("pb/ns/__init__.py", extending()),
        ("pb/ns/m.py", says(vec![], vec![])),
    ];
    let found = stated(&[("pa", &["pa"]), ("pb", &["pb"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let from = graph.file("pa/ns/m.py").unwrap();
    assert_eq!(graph.module(from), Some("ns.m"));
    let edges = loaded(&graph, "pa/ns/m.py");
    assert_eq!(edges, [sure("pa/ns/__init__.py", IMPORT_STATEMENT)]);
    assert!(!edges.iter().any(|edge| edge.0 == "pb/ns/__init__.py"));
}

/// A file that two prefixes of a name give is loaded on the way, for certain, also where the ways that come to it are made one.
///
/// Scenario: the project `r` states the roots `r` and `r/p`, in that order, and the projects `b` and `c` each state their own folder. `b/p/__init__.py`, `c/p/__init__.py` and `r/p/p/p/__init__.py` each bind `__path__`, `b/p/p/keep.py` and `c/p/p/keep.py` stand in folders with no `__init__.py`, and `r/u.py` holds `import p.p.p`. Two roots hold an `__init__.py` of `p` and two projects give them, so the name is read with the projects in any order: `p` gives the `__init__.py` of `b` or that of `c`, whichever of the two projects stands first, and on each order `p.p` gives `r/p/p/p/__init__.py`, under the root `r/p`, and `p.p.p` gives that same file, under the root `r`. The path of `p.p` holds the folders `b/p/p` and `c/p/p` in the order of the two projects, so the two ways stay apart until the whole name is read, each having met the file twice; there they come to one place, and are one way. Through the repository's asker `CPython` 3.15.2 answered `[u] b/p/__init__.py r/p/p/p/__init__.py r/p/p/p/__init__.py` on the three orders that have `b` before `c`, and the same with `c/p/__init__.py` on the three others.
///
/// Expected behavior:
/// - `r/u.py` has two certain edges to `r/p/p/p/__init__.py`: one by an import statement, for the name, and one by a parent package, for the prefix `p.p`;
/// - it has a possible edge by a parent package to each `__init__.py` of `p`.
#[test]
fn a_file_that_two_prefixes_give_is_loaded_on_the_way_also_where_two_ways_are_made_one() {
    let files = [
        ("b/p/__init__.py", extending()),
        ("b/p/p/keep.py", says(vec![], vec![])),
        ("c/p/__init__.py", extending()),
        ("c/p/p/keep.py", says(vec![], vec![])),
        ("r/p/p/p/__init__.py", extending()),
        ("r/u.py", says(vec![module("p.p.p")], vec![])),
    ];
    let found = stated(&[("b", &["b"]), ("c", &["c"]), ("r", &["r", "r/p"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        may("b/p/__init__.py", PARENT_PACKAGE),
        may("c/p/__init__.py", PARENT_PACKAGE),
        sure("r/p/p/p/__init__.py", IMPORT_STATEMENT),
        sure("r/p/p/p/__init__.py", PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "r/u.py"), expected);
}

/// A file that a statement names, and that the same statement loads on the way, is loaded for certain, though it makes the name that the statement imports.
///
/// Scenario: the top states itself as a root, the project `pa` the roots `pa/p` and then `pa`, and the project `pb` its own folder. `pa/p/p/__init__.py` binds `__path__` and `p`, beside `pa/p/p/m.py`; `pa/p/m.py` and `pb/m.py` stand by. The name `p` gives that `__init__.py`, whose path takes the folder `pa/p` too, so that `p.p` gives the same file again. `pa/use.py` holds `from p import p`. On each of the six orders that keep a project's roots together `CPython` 3.15.2 answered through the repository's asker `pa/p/p/__init__.py`, and held no module `p.p`: the file makes the name, and is loaded as the package.
///
/// Expected behavior:
/// - each edge of `pa/use.py` goes to `pa/p/p/__init__.py` and is certain: the one by its import statement, and the one by a parent package.
#[test]
fn a_file_named_and_loaded_on_the_way_is_certain_though_it_makes_the_name() {
    let init = says(vec![], vec![defines("__path__", &[]), defines("p", &[])]);
    let binds = || says(vec![], vec![defines("p", &[])]);
    let files = [
        ("pa/p/m.py", binds()),
        ("pa/p/p/__init__.py", init),
        ("pa/p/p/m.py", binds()),
        ("pa/use.py", says(vec![from("p", "p")], vec![])),
        ("pb/m.py", says(vec![], vec![])),
    ];
    let found = stated(&[(".", &["."]), ("pa", &["pa/p", "pa"]), ("pb", &["pb"])]);

    let of_the_user = said_of(&files, &found, "pa/use.py");

    let expected = [
        format!("pa/p/p/__init__.py Certain {IMPORT_STATEMENT}"),
        format!("pa/p/p/__init__.py Certain {PARENT_PACKAGE}"),
    ];
    assert_eq!(of_the_user, expected);
}

/// A lazy import of the package's file that names the module hands the question on to the import under it, which binds the name from elsewhere: the edge to the module is possible.
///
/// Scenario: the top states itself as a root, the project `pa` the roots `pa/r1` and then `pa/r2`, and the project `pb` its own folder. `pa/r1/ns/sub/__init__.py` holds `lazy from . import x` and under it `from .y import x`, beside `x.py`, `y.py`, which binds `x`, and `user.py`. `pa/r2/ns/__init__.py` and `pb/ns/__init__.py` bind `__path__`. `use_top.py`, `pb/use.py` and `user.py` each hold `from ns.sub import x`. Asked with each of the three on each of the six orders that keep a project's roots together, `CPython` 3.15.2 ran `pa/r2/ns/__init__.py` where the roots of `pa` stand before `pb`, and `pb/ns/__init__.py` otherwise, then `pa/r1/ns/sub/__init__.py` on all six, and held `pa/r1/ns/sub/x.py` among its modules on none.
///
/// Expected behavior:
/// - each of the three files has one edge to `pa/r1/ns/sub/x.py`, and it is possible: the lazy import names the module and loads nothing, and the import under it makes the name from `y.py`.
#[test]
fn a_lazy_import_that_names_the_module_hands_on_to_the_import_that_binds_the_name_elsewhere() {
    let mut lazy = from(".", "x");
    lazy.item.lazy = true;
    let asks = || says(vec![from("ns.sub", "x")], vec![]);
    let binds = || says(vec![], vec![defines("x", &[])]);
    let files = [
        (
            "pa/r1/ns/sub/__init__.py",
            says(vec![lazy, on_line(from(".y", "x"), 2)], vec![]),
        ),
        ("pa/r1/ns/sub/user.py", asks()),
        ("pa/r1/ns/sub/x.py", says(vec![], vec![])),
        ("pa/r1/ns/sub/y.py", binds()),
        ("pa/r2/ns/__init__.py", extending()),
        ("pb/ns/__init__.py", extending()),
        ("pb/use.py", asks()),
        ("use_top.py", asks()),
    ];
    let found = stated(&[(".", &["."]), ("pa", &["pa/r1", "pa/r2"]), ("pb", &["pb"])]);

    for path in ["use_top.py", "pb/use.py", "pa/r1/ns/sub/user.py"] {
        let said = said_of(&files, &found, path);
        let module = format!("pa/r1/ns/sub/x.py Possible {IMPORT_STATEMENT}");
        let to_the_module: Vec<&String> = said
            .iter()
            .filter(|edge| edge.starts_with("pa/r1/ns/sub/x.py "))
            .collect();
        assert_eq!(to_the_module, [&module], "{path}");
    }
}

/// A name under a package that two projects extend gives the file of each, also where one file is both that package and, by its own path, the name under it.
///
/// Scenario: the top and the project `pa` each have their own folder as their inferred root, and the project `pb` states the roots `pb/p` and then `pb`. `pa/p/__init__.py` and `pb/p/p/__init__.py` bind `__path__`; `pa/p/p/__init__.py` says nothing; the codebase holds no other file. Asked through a file `pa/u.py` put beside them, which holds `import p.p`, on each of the six orders that keep a project's roots together, `CPython` 3.15.2 answered `pa/p/__init__.py pa/p/p/__init__.py` on the three that have `pa` before `pb`, and `pb/p/p/__init__.py pb/p/p/__init__.py` on the other three: there the one file is the package `p`, by the root `pb/p`, and the package `p.p` again, by its own path.
///
/// Expected behavior:
/// - the name `p` gives `pa/p/__init__.py` and `pb/p/p/__init__.py`;
/// - the name `p.p` gives `pa/p/p/__init__.py` and `pb/p/p/__init__.py`.
#[test]
fn a_name_under_a_package_that_two_projects_extend_gives_the_file_of_each() {
    let inferred = |root: &str| crate::Rooted::Inferred {
        roots: vec![root.to_owned()],
        dropped: Vec::new(),
    };
    let stated = crate::Rooted::Stated {
        root: "pb/p".to_owned(),
        more: vec!["pb".to_owned()],
        dropped: Vec::new(),
    };
    let found = crate::Found::Projects(vec![
        (".".to_owned(), inferred(".")),
        ("pa".to_owned(), inferred("pa")),
        ("pb".to_owned(), stated),
    ]);
    let files = [
        ("pa/p/__init__.py", extending()),
        ("pa/p/p/__init__.py", says(vec![], vec![])),
        ("pb/p/p/__init__.py", extending()),
    ];

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let given = |name: &str| -> Vec<&str> {
        let files = graph.files_of(graph.gives(name));
        files
            .into_iter()
            .filter_map(|file| graph.path(file))
            .collect()
    };

    assert_eq!(given("p"), ["pa/p/__init__.py", "pb/p/p/__init__.py"]);
    assert_eq!(given("p.p"), ["pa/p/p/__init__.py", "pb/p/p/__init__.py"]);
}
