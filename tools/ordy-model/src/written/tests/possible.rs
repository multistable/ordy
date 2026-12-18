// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the one edge that a codebase as written is read into as possible, each against 2.24 of `docs/spec/graph.md`.

use std::num::NonZeroU32;

use crate::graph::{Certainty, Edge, IMPORT_STATEMENT, Loads};
use crate::written::{Import, Imported, Origin, PARENT_PACKAGE};

use super::namespace::{by_project, certain, given, possible};
use super::reading::{BELOW, bound, edge, module, name, relative, sorted};

mod binders;
mod bound_first;

/// The file of the package `p`.
const PACKAGE: &str = "p/__init__.py";

/// The file of the module `p.n`.
const MODULE: &str = "p/n.py";

/// The file of the module `p.other`.
const OTHER: &str = "p/other.py";

/// The files of the codebase: the package `p`, its modules `n` and `other`, and three files that import from the package.
const FILES: [&str; 6] = [PACKAGE, MODULE, OTHER, "q.py", "r.py", "s.py"];

/// Returns the import `from .other import *`, standing at import.
fn star() -> Import {
    Import {
        imported: Imported::Star {
            origin: Origin::Relative {
                level: NonZeroU32::MIN,
                module: Some("other".to_owned()),
            },
        },
        loads: Loads::AtImport,
        statement: None,
        line: NonZeroU32::MIN,
        binds: None,
        caught: crate::written::Caught::Nothing,
    }
}

/// Returns the edge by an import statement from `from` to the file of `p.n`, of `certainty`, whose target `loads` so.
fn to_n(from: &str, certainty: Certainty, loads: Loads) -> Edge {
    Edge::known(from, MODULE, certainty, loads, IMPORT_STATEMENT)
}

/// Returns the codebase read where `q.py` holds `from p import n`, and the file of `p` holds the imports `own` and binds the names `made` at its top level.
fn asked(own: &[Import], made: &[&str]) -> Vec<Edge> {
    let imports: Vec<(&str, Import)> = [("q.py", name("p", "n"))]
        .into_iter()
        .chain(own.iter().map(|import| (PACKAGE, import.clone())))
        .collect();
    let binds: Vec<(&str, &str)> = made.iter().map(|&made| (PACKAGE, made)).collect();
    bound(&FILES, &imports, &binds).edges
}

/// Returns the edges expected where `q.py` holds `from p import n`: its edge to the file of `p.n`, of `certainty`, its certain edge to the file of `p` by a parent package, and `own`, the edges of the file of `p`.
fn expected(certainty: Certainty, own: &[Edge]) -> Vec<Edge> {
    let at = Loads::AtImport;
    let of_q = [
        to_n("q.py", certainty, at),
        edge("q.py", PACKAGE, at, PARENT_PACKAGE),
    ];
    sorted(&[&of_q[..], own].concat())
}

/// The edge of `from p import n` to the file of `p.n` is possible where the file of `p` makes the name `n` at its top level without loading `p.n`, in each of the four ways, and certain where it makes none, an import that binds `n` from `p.n` itself making none.
///
/// Scenario: under the top, the package `p` and its modules `n` and `other`, and `q.py`, which holds `from p import n`. The codebase is read six times: with `p/__init__.py` making no name; binding `n`, as a definition or an assignment does; holding `from .other import n`, an import that binds `n` from elsewhere; holding `from .other import *` and binding no name; binding `__getattr__`; and holding `from . import n` standing later, as a `lazy` one stands, which binds `n` from `p.n` itself, so that the codebase gives no name as bound.
///
/// Expected behavior:
/// - with no name made, the edge from `q.py` to `p/n.py` is certain;
/// - in each of the four readings after it, the edge is possible;
/// - with the import that stands later, it is certain, and so is the edge from `p/__init__.py` to `p/n.py`, later;
/// - in every reading the edge from `q.py` to `p/__init__.py`, by a parent package, is certain, and so is the edge from `p/__init__.py` to `p/other.py`, where a statement gives one.
#[test]
fn the_edge_of_from_p_import_n_is_possible_where_the_file_of_p_makes_n_without_loading_p_n() {
    let none = asked(&[], &[]);
    let defined = asked(&[], &["n"]);
    let elsewhere = asked(&[relative(1, "other", "n").binding("n")], &[]);
    let starred = asked(&[star()], &[]);
    let answered = asked(&[], &["__getattr__"]);
    let lazy = asked(
        &[Import::relative(NonZeroU32::MIN, "", "n", Loads::Later)],
        &[],
    );

    let other = [edge(PACKAGE, OTHER, Loads::AtImport, IMPORT_STATEMENT)];
    assert_eq!(none, expected(Certainty::Certain, &[]));
    assert_eq!(defined, expected(Certainty::Possible, &[]));
    assert_eq!(elsewhere, expected(Certainty::Possible, &other));
    assert_eq!(starred, expected(Certainty::Possible, &other));
    assert_eq!(answered, expected(Certainty::Possible, &[]));
    assert_eq!(
        lazy,
        expected(
            Certainty::Certain,
            &[to_n(PACKAGE, Certainty::Certain, Loads::Later)]
        )
    );
}

/// A statement of the file of `p` that itself loads `p.n` at import leaves the edge of `from p import n` certain, whatever the file makes, and its own edge to the file of `p.n` is certain; one that stands later leaves the edge possible.
///
/// Scenario: on the same codebase, `p/__init__.py` binds `n` and `__getattr__` and holds `from .other import *`, so that it makes `n` in three ways, and `q.py` holds `from p import n`. The codebase is read with one statement more on the first line of `p/__init__.py`, above the star import and the two names, in turn: `from . import n`; `import p.n`; `from .n import thing`; `import p.n.nothing`, a missing import, which loads `p.n` on the way; and `from . import n` standing later.
///
/// Expected behavior:
/// - with each of the four statements that stand at import, the edge from `q.py` to `p/n.py` is certain, and so is the edge from `p/__init__.py` to `p/n.py`: by an import statement with the first three, and by a parent package with the missing import, which names no file;
/// - with the statement that stands later, the edge from `q.py` to `p/n.py` is possible, and so is the edge from `p/__init__.py` to `p/n.py`, later: the file's own statement is read as any `from p import n` is.
#[test]
fn a_statement_of_the_file_of_p_that_loads_p_n_at_import_leaves_the_edge_certain() {
    let made = ["n", "__getattr__"];
    let with = |own: Import| asked(&[star().on_line(BELOW), own], &made);
    let later = Import::relative(NonZeroU32::MIN, "", "n", Loads::Later);

    let read = [
        relative(1, "", "n"),
        module("p.n"),
        relative(1, "n", "thing"),
    ]
    .map(with);
    let read_missing = with(module("p.n.nothing"));
    let read_later = with(later);

    let own = |certainty, loads| {
        [
            edge(PACKAGE, OTHER, Loads::AtImport, IMPORT_STATEMENT),
            to_n(PACKAGE, certainty, loads),
        ]
    };
    let certain = expected(
        Certainty::Certain,
        &own(Certainty::Certain, Loads::AtImport),
    );
    assert_eq!(read, [(); 3].map(|()| certain.clone()));
    let on_the_way = [
        edge(PACKAGE, OTHER, Loads::AtImport, IMPORT_STATEMENT),
        edge(PACKAGE, MODULE, Loads::AtImport, PARENT_PACKAGE),
    ];
    assert_eq!(read_missing, expected(Certainty::Certain, &on_the_way));
    assert_eq!(
        read_later,
        expected(Certainty::Possible, &own(Certainty::Possible, Loads::Later))
    );
}

/// An edge read once as certain and once as possible is certain, whichever of the two statements stands first.
///
/// Scenario: on the same codebase, `p/__init__.py` binds `n`. `q.py` holds `from p import n`; `r.py` holds `from p import n` and then `import p.n`; and `s.py` holds `import p.n` and then `from p import n`.
///
/// Expected behavior:
/// - the edge from `q.py` to `p/n.py` is possible;
/// - the edges from `r.py` and from `s.py` to `p/n.py` are certain, each once: `import p.n` gives each as certain;
/// - each file's edge to `p/__init__.py`, by a parent package, is certain.
#[test]
fn an_edge_read_certain_and_possible_is_certain_whichever_statement_stands_first() {
    let imports = [
        ("q.py", name("p", "n")),
        ("r.py", name("p", "n")),
        ("r.py", module("p.n")),
        ("s.py", module("p.n")),
        ("s.py", name("p", "n")),
    ];
    let at = Loads::AtImport;

    let read = bound(&FILES, &imports, &[(PACKAGE, "n")]).edges;

    let of = |from: &str, certainty| {
        [
            to_n(from, certainty, at),
            edge(from, PACKAGE, at, PARENT_PACKAGE),
        ]
    };
    assert_eq!(
        read,
        sorted(
            &[
                of("q.py", Certainty::Possible),
                of("r.py", Certainty::Certain),
                of("s.py", Certainty::Certain),
            ]
            .concat()
        )
    );
}

/// Returns the edges that go from `from` in `codebase` as it is read, in their order.
fn from_the_file(codebase: &crate::written::Codebase, from: &str) -> Vec<Edge> {
    let edges = crate::written::read(codebase).edges.into_iter();
    edges.filter(|edge| edge.from == from).collect()
}

/// An import of the package's file binds the name that a `from` statement imports wherever, on the order read, it names another file than the module: the edge to the module is then possible, also where the same import names the module on another order.
///
/// Scenario: the top gives itself as a root, the project `pa` states the roots `pa/r1` and then `pa/r2`, and the project `pb` its own folder. `pa/r1/ns/sub/user.py` holds `from . import common`, beside the module `common.py` and the package's file, which holds `from ns.sub import common`. Under `pa/r2` a package `ns`, whose `__init__.py` extends its path, holds a package `sub` whose file binds `common`. The members are two codebases: in the first `pb/ns/__init__.py` extends its path too, so that the import of the package's file is read with the projects in any order, and names the module `common.py` where `pb` stands before `pa`; in the second `pb` holds no `ns`. The file `user.py` is `pa.r1.ns.sub.user`, by the top's root, and its statement is read with its own project first. On each of those two orders, the roots of `pa` and then the top and `pb` either way, `CPython` 3.15.2 answered through the repository's asker `[pa.r1.ns.sub.user] - - - pa/r1/ns/sub/__init__.py` in both codebases: it ran the package's file, whose import took the name that the package under `pa/r2` binds, and loaded `common.py` under no name.
///
/// Expected behavior:
/// - in the first codebase the edge of `user.py` to `common.py` is possible, and its edge to the package's file certain;
/// - in the second, the same.
#[test]
fn an_import_of_the_package_s_file_binds_the_name_where_it_names_another_file_on_that_order() {
    let (init, user) = ("pa/r1/ns/sub/__init__.py", "pa/r1/ns/sub/user.py");
    let read = |of_pb: &str, extends: &[(&str, &str)]| {
        let files = [
            init,
            "pa/r1/ns/sub/common.py",
            user,
            "pa/r2/ns/__init__.py",
            "pa/r2/ns/sub/__init__.py",
            of_pb,
        ];
        let imports = [
            (init, name("ns.sub", "common").binding("common")),
            (user, relative(1, "", "common").binding("common")),
        ];
        let binds = [
            ("pa/r2/ns/__init__.py", "__path__"),
            ("pa/r2/ns/sub/__init__.py", "common"),
        ];
        let binds = [binds.as_slice(), extends].concat();
        let projects: [(&str, &[&str]); 3] =
            [(".", &["."]), ("pa", &["pa/r1", "pa/r2"]), ("pb", &["pb"])];
        from_the_file(&by_project(&files, &projects, &imports, &binds), user)
    };

    let any_order = read("pb/ns/__init__.py", &[("pb/ns/__init__.py", "__path__")]);
    let own_first = read("pb/keep.py", &[]);

    let expected = [
        certain(user, init, PARENT_PACKAGE),
        possible(user, "pa/r1/ns/sub/common.py", IMPORT_STATEMENT),
    ];
    assert_eq!(any_order, expected);
    assert_eq!(own_first, expected);
}

/// The files of the package `a.b` whose file is `r/a/b/__init__.py`, under the roots `r/a` and `r`, beside a module `b` under a root `x`: the package's file and its module `c`.
const NEXT_OUT: [&str; 3] = ["r/a/b/__init__.py", "r/a/b/c.py", "x/b.py"];

/// The package's file is read, on each order, as the module of the first of its names under the roots for which that order gives it: where its name under the deepest root gives another file on that order, as the module of its name under the next root out.
///
/// Scenario: the roots `x`, `r/a` and `r` are given, in that order. `r/a/b/__init__.py` holds `from . import c` and binds `__getattr__`, beside the module `c.py`; `x/b.py` is a module, which the bare name `b` gives on that order, so that the package's file is `a.b`, by the root `r`, and its statement names `a.b.c`. `r/u.py` holds `from a.b import c`. `CPython` 3.15.2 answered through the repository's asker `[u] - r/a/b/__init__.py r/a/b/c.py`.
///
/// Expected behavior:
/// - the edge of `r/u.py` to the module is certain, and so is its edge to the package's file: that file loads the module, read as `a.b`.
#[test]
fn the_package_s_file_is_read_as_the_module_of_its_name_under_the_next_root_out() {
    let (init, user) = ("r/a/b/__init__.py", "r/u.py");
    let files = [NEXT_OUT.as_slice(), &[user]].concat();
    let imports = [
        (init, relative(1, "", "c").binding("c")),
        (user, name("a.b", "c").binding("c")),
    ];
    let binds = [(init, "__getattr__")];

    let edges = from_the_file(&given(&files, &["x", "r/a", "r"], &imports, &binds), user);

    let expected = [
        certain(user, init, PARENT_PACKAGE),
        certain(user, "r/a/b/c.py", IMPORT_STATEMENT),
    ];
    assert_eq!(edges, expected);
}

/// The projects `d`, `r`, `r/a` and `x`, each rooted at its own folder.
const FOUR: [(&str, &[&str]); 4] = [
    ("d", &["d"]),
    ("r", &["r"]),
    ("r/a", &["r/a"]),
    ("x", &["x"]),
];

/// Where 2.24 asks whether the package's file loads the module, that file is read on each order as the module of the first of its names under the roots for which this order gives it, whatever its own module name is.
///
/// Scenario: the projects `d`, `r`, `r/a` and `x` each give their own folder as their root. `r/a/b/__init__.py` holds `from . import c` and binds `__getattr__`, beside the module `c.py`; its own module name is `b`, by its own project's root. `x/b.py` is a module, and `d/u.py` holds `from a.b import c`. On an order that has `x` before `r/a`, the bare name `b` gives the module of `x`, a run loads the package's file as `a.b`, and its statement names `a.b.c`. On each of the six orders that have `d` first, `CPython` 3.15.2 answered through the repository's asker `[u] - r/a/b/__init__.py r/a/b/c.py`.
///
/// Expected behavior:
/// - the edge of `d/u.py` to the module is certain, and so is its edge to the package's file: on every order that file loads the module, as `b.c` or as `a.b.c`.
#[test]
fn the_package_s_file_is_read_on_each_order_as_the_module_that_the_order_runs_it_as() {
    let (init, user) = ("r/a/b/__init__.py", "d/u.py");
    let files = [NEXT_OUT.as_slice(), &[user]].concat();
    let imports = [
        (init, relative(1, "", "c").binding("c")),
        (user, name("a.b", "c").binding("c")),
    ];
    let binds = [(init, "__getattr__")];

    let edges = from_the_file(&by_project(&files, &FOUR, &imports, &binds), user);

    let expected = [
        certain(user, init, PARENT_PACKAGE),
        certain(user, "r/a/b/c.py", IMPORT_STATEMENT),
    ];
    assert_eq!(edges, expected);
}

/// The edge to the module is possible where the package's file loads it on some orders alone, each order read by the module that it runs that file as.
///
/// Scenario: the files are those of the test before, save that `r/a/b/__init__.py` binds `c` and holds `import b.c`. Where `r/a` stands before `x`, the bare name `b` gives the package's file, and its statement loads the module, as `b.c`; where `x` stands first, `b` is the module of `x`, in which nothing is looked up, and the statement loads nothing. The codebase is read with no root given, and under the roots given in each of the six orders that have `d` first. Through the repository's asker `CPython` 3.15.2 answered `[u] - r/a/b/__init__.py` on each order that has `r/a` before `x`: the package's file ran and bound `c`, and the asker names no file for `a.b.c`, the module's file being loaded there as `b.c`, which it does not show. On each order that has `x` first the package's file itself raises, and the asker has no answer: the values of those orders are worked from 2.24.
///
/// Expected behavior:
/// - with no root given the edge of `d/u.py` to the module is possible, and its edge to the package's file certain;
/// - under the three orders given that have `r/a` before `x` the edge to the module is certain, and under the three that have `x` first it is possible.
#[test]
fn the_edge_is_possible_where_the_package_s_file_loads_the_module_on_some_orders_alone() {
    let (init, user) = ("r/a/b/__init__.py", "d/u.py");
    let files = [NEXT_OUT.as_slice(), &[user]].concat();
    let imports = [
        (init, module("b.c").binding("b")),
        (user, name("a.b", "c").binding("c")),
    ];
    let binds = [(init, "c")];
    let under = |roots: [&str; 4]| {
        let edges = from_the_file(&given(&files, &roots, &imports, &binds), user);
        let to_the_module = edges.into_iter().find(|edge| edge.to == "r/a/b/c.py");
        to_the_module.map(|edge| edge.certainty)
    };

    let by_projects = from_the_file(&by_project(&files, &FOUR, &imports, &binds), user);
    let loaded = [
        ["d", "r", "r/a", "x"],
        ["d", "r/a", "r", "x"],
        ["d", "r/a", "x", "r"],
    ]
    .map(under);
    let not_loaded = [
        ["d", "r", "x", "r/a"],
        ["d", "x", "r", "r/a"],
        ["d", "x", "r/a", "r"],
    ]
    .map(under);

    let expected = [
        certain(user, init, PARENT_PACKAGE),
        possible(user, "r/a/b/c.py", IMPORT_STATEMENT),
    ];
    assert_eq!(by_projects, expected);
    assert_eq!(loaded, [Some(Certainty::Certain); 3]);
    assert_eq!(not_loaded, [Some(Certainty::Possible); 3]);
}

/// The edge to the module is certain where two statements of the package's file load it between them, each on the orders on which the other does not.
///
/// Scenario: the top project gives the roots `.` and then `c1`; the project `a` its own folder; the project `a/p` the roots `a/p` and then `c2`; and the project `d` its own folder. `a/p/__init__.py` binds the name `sub` and holds `import sub` and `import a.p.sub`, beside the package `a/p/sub`. The bare name `sub` is that package where the root `a/p` stands before `c1`, which holds a module `sub`; and `a.p.sub` is that package where the top stands before `c2`, which holds a package `a` with its own `a.p.sub`. The top's project brings `c1` and the project `a/p` brings `c2`, so on every allowed order one of the two statements loads the package. `d/u.py` holds `from p import sub`.
///
/// Expected behavior:
/// - the edge of `d/u.py` to `a/p/sub/__init__.py` is certain, and so is its edge to `a/p/__init__.py`, though neither statement of that file loads the package on every order.
#[test]
fn the_edge_is_certain_where_two_statements_of_the_package_s_file_load_the_module_between_them() {
    let (init, user) = ("a/p/__init__.py", "d/u.py");
    let files = [
        "a/__init__.py",
        init,
        "a/p/sub/__init__.py",
        "c1/sub.py",
        "c2/a/__init__.py",
        "c2/a/p/__init__.py",
        "c2/a/p/sub.py",
        user,
    ];
    let imports = [
        (init, module("sub").binding("sub")),
        (init, module("a.p.sub").binding("a")),
        (user, name("p", "sub").binding("sub")),
    ];
    let projects: [(&str, &[&str]); 4] = [
        (".", &[".", "c1"]),
        ("a", &["a"]),
        ("a/p", &["a/p", "c2"]),
        ("d", &["d"]),
    ];

    let codebase = by_project(&files, &projects, &imports, &[(init, "sub")]);
    let edges = from_the_file(&codebase, user);

    let expected = [
        certain(user, init, PARENT_PACKAGE),
        certain(user, "a/p/sub/__init__.py", IMPORT_STATEMENT),
    ];
    assert_eq!(edges, expected);
}

/// A statement of the package's file that names nothing is passed over, and the statement after it is asked whether it loads the module.
///
/// Scenario: the top is the one root given. `p/__init__.py` binds `n` and holds `from ... import q`, whose level leaves no part of its package, so that it names nothing, and then `import p.n`, beside the module `p/n.py`. `q.py` holds `from p import n`.
///
/// Expected behavior:
/// - the edge of `q.py` to `p/n.py` is certain: the second statement of the package's file loads the module.
#[test]
fn a_statement_of_the_package_s_file_that_names_nothing_is_passed_over() {
    let own = [relative(3, "", "q"), module("p.n")];

    let edges = asked(&own, &["n"]);

    assert!(edges.contains(&to_n("q.py", Certainty::Certain, Loads::AtImport)));
}
