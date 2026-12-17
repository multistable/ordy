// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the imports of a package's file that bind the name which a `from` statement imports, read by what each names, on one order and over the orders that count, each against 2.21, 2.24 and 2.52 of `docs/spec/graph.md`. Beside each stands what `CPython` 3.15.2 answered, isolated, on a tree of the same files.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use crate::graph::{Certainty, IMPORT_STATEMENT, Loads};
use crate::written::{AsRead, Import, PARENT_PACKAGE, read};

use super::super::namespace::{by_project, given};
use super::super::reading::{module, name, relative};
use super::bound_first::to_core;

/// Returns the edges of `from` in `read`, each as its target, how sure it
/// is and its label.
fn said_of(read: &AsRead, from: &str) -> Vec<String> {
    let own = read.edges.iter().filter(|edge| edge.from == from);
    own.map(|edge| format!("{} {:?} {}", edge.to, edge.certainty, edge.mechanism))
        .collect()
}

/// An import of the package's file that binds the name is read by what it names: one that names nothing, or another file, makes the name, and one that names the module, or a statement under it that loads the module, leaves the edge certain.
///
/// Scenario: `user.py` holds `from pkg import core`, beside `pkg/core.py` and `other.py`, which binds `core`. The members are 4 files `pkg/__init__.py`: one that holds `from ... import core`, whose level leaves no part of its package; one that holds `lazy from . import core` and under it `from other import core`; one that holds `from other import core` and under it `import pkg.core`; and one that holds `lazy from pkg.core.zz import core`, a missing import that loads `pkg/core.py` on the way. Asked with `user.py`, `CPython` 3.15.2 held `pkg/core.py` among its modules after the first, where the statement stands in a `try`, after the third, and after the fourth, where the statement of `user.py` raised for `pkg.core.zz`; and not after the second.
///
/// Expected behavior:
/// - with the first, the edge from `user.py` to `pkg/core.py` is possible: 2.24 reads an import that names no file as one that names another file than the module, wider than the run in which a `try` holds it;
/// - with the second, it is possible: the lazy import names the module and loads nothing, and the import under it binds the name from elsewhere;
/// - with the third, it is certain;
/// - with the fourth, it is possible: the lazy import writes a missing import and names no file (2.27), so it makes the name, as the first does, and loads `pkg/core.py` only where its name is first used: wider than the run, in which the statement of `user.py` used it.
#[test]
fn an_import_of_the_package_s_file_that_binds_the_name_is_read_by_what_it_names() {
    let second = NonZeroU32::MIN.saturating_add(1);
    let elsewhere = || name("other", "core").binding("core");
    let lazy = Import::relative(NonZeroU32::MIN, "", "core", Loads::Later).binding("core");
    let whole = module("pkg.core").binding("pkg").on_line(second);
    let closed = Import::name("pkg.core.zz", "core", Loads::Later).binding("core");
    let of_the_user = |own: &[Import]| to_core("user.py", own, &[]);

    let names_nothing = of_the_user(&[relative(3, "", "core").binding("core")]);
    let lazy_then_elsewhere = of_the_user(&[lazy, elsewhere().on_line(second)]);
    let elsewhere_then_loaded = of_the_user(&[elsewhere(), whole]);
    let fails_closed = of_the_user(&[closed]);

    assert_eq!(names_nothing, Certainty::Possible);
    assert_eq!(lazy_then_elsewhere, Certainty::Possible);
    assert_eq!(elsewhere_then_loaded, Certainty::Certain);
    assert_eq!(fails_closed, Certainty::Possible);
}

/// A name that the `__init__.py` of a package that extends its path binds by an import is one that the file makes: `from ns import c` names that file, and no external package.
///
/// Scenario: under the top, `ns/__init__.py` binds `__path__` and holds `from elsewhere import c`; `elsewhere.py` binds `c`; and `u.py` holds `from ns import c`. The name `ns.c` gives nothing, and a folder outside the codebase could hold it, the package extending its path. Asked with `u.py`, `CPython` 3.15.2 answered `[u] ns/__init__.py`, with no error.
///
/// Expected behavior:
/// - the one edge of `u.py` goes to `ns/__init__.py`, certain, by its import statement;
/// - the reading holds no external package and no missing import.
#[test]
fn a_name_that_an_import_of_an_extending_package_s_file_binds_names_that_file() {
    let files = ["ns/__init__.py", "elsewhere.py", "u.py"];
    let imports = [
        ("ns/__init__.py", name("elsewhere", "c").binding("c")),
        ("u.py", name("ns", "c").binding("c")),
    ];
    let binds = [("ns/__init__.py", "__path__"), ("elsewhere.py", "c")];

    let as_read = read(&given(&files, &["."], &imports, &binds));

    let expected = [format!("ns/__init__.py Certain {IMPORT_STATEMENT}")];
    assert_eq!(said_of(&as_read, "u.py"), expected);
    assert_eq!(as_read.external, BTreeSet::new());
    assert_eq!(as_read.missing, BTreeSet::new());
}

/// An import of the package's file that names the module on some ways of its name, and another file on others, is asked on each order: the edge is possible where one order that counts has it name the other file.
///
/// Scenario: the top states itself as a root, the project `pa` the roots `pa`, `pa/ns` and `pa/ns/sub`, and the project `pb` its own folder. `pa/ns/sub/__init__.py` holds `import x`, beside `pa/ns/sub/x.py`, and `pb/x.py` stands under the other project. `use.py`, `pa/use_a.py` and `pb/use_b.py` each hold `from ns.sub import x`. Asked with each of the three on each of the six orders that keep a project's roots together, `CPython` 3.15.2 ran the package's file and held no module `ns.sub.x`; asked with the package's file, its `import x` took `pa/ns/sub/x.py` on the three orders that have the roots of `pa` before `pb`, and `pb/x.py` on the other three.
///
/// Expected behavior:
/// - the edge of `use.py` to `pa/ns/sub/x.py` is possible: of its two orders, one has `pb` first of the two;
/// - the edge of `pb/use_b.py` is possible: on its orders the import names `pb/x.py`;
/// - the edge of `pa/use_a.py` is certain: on its orders the import names that file;
/// - each has the package's file on the way for certain.
#[test]
fn an_import_that_names_the_module_on_some_ways_alone_is_asked_on_each_order() {
    let asks = || name("ns.sub", "x").binding("x");
    let files = [
        "pa/ns/sub/__init__.py",
        "pa/ns/sub/x.py",
        "pa/use_a.py",
        "pb/use_b.py",
        "pb/x.py",
        "use.py",
    ];
    let roots_of_a: &[&str] = &["pa", "pa/ns", "pa/ns/sub"];
    let projects = [(".", &["."][..]), ("pa", roots_of_a), ("pb", &["pb"][..])];
    let imports = [
        ("pa/ns/sub/__init__.py", module("x").binding("x")),
        ("pa/use_a.py", asks()),
        ("pb/use_b.py", asks()),
        ("use.py", asks()),
    ];

    let as_read = read(&by_project(&files, &projects, &imports, &[]));

    let with = |certainty: Certainty| {
        [
            format!("pa/ns/sub/__init__.py Certain {PARENT_PACKAGE}"),
            format!("pa/ns/sub/x.py {certainty:?} {IMPORT_STATEMENT}"),
        ]
    };
    assert_eq!(said_of(&as_read, "use.py"), with(Certainty::Possible));
    assert_eq!(said_of(&as_read, "pb/use_b.py"), with(Certainty::Possible));
    assert_eq!(said_of(&as_read, "pa/use_a.py"), with(Certainty::Certain));
}

/// An import of the package's file that names the module on the ways that give one package for its name, and a name of another file on the others, leaves the edge possible.
///
/// Scenario: the projects `d`, `pa`, `pa/inner` and `pc` each state their own folder as their root. `pa/inner/q/__init__.py` holds `from inner.q import x`, beside `pa/inner/q/x.py`; `pa/inner/__init__.py` and `pc/inner/__init__.py` say nothing, and `pc/inner/q.py` binds `x`. `d/u.py` holds `from q import x`. Asked with `d/u.py` on each of the 24 orders, `CPython` 3.15.2 ran `pa/inner/q/__init__.py` and held no module `q.x`; asked with that file, run as `q`, it loaded `pa/inner/q/x.py` on the 12 orders that have `pa` before `pc`, and took `x` from `pc/inner/q.py` on the other 12.
///
/// Expected behavior:
/// - the edge of `d/u.py` to `pa/inner/q/x.py` is possible, and its edge to the package's file, on the way, certain.
#[test]
fn an_import_that_names_the_module_through_one_of_two_packages_leaves_the_edge_possible() {
    let files = [
        "d/u.py",
        "pa/inner/__init__.py",
        "pa/inner/q/__init__.py",
        "pa/inner/q/x.py",
        "pc/inner/__init__.py",
        "pc/inner/q.py",
    ];
    let projects: [(&str, &[&str]); 4] = [
        ("d", &["d"]),
        ("pa", &["pa"]),
        ("pa/inner", &["pa/inner"]),
        ("pc", &["pc"]),
    ];
    let imports = [
        ("pa/inner/q/__init__.py", name("inner.q", "x").binding("x")),
        ("d/u.py", name("q", "x").binding("x")),
    ];

    let as_read = read(&by_project(
        &files,
        &projects,
        &imports,
        &[("pc/inner/q.py", "x")],
    ));

    let expected = [
        format!("pa/inner/q/__init__.py Certain {PARENT_PACKAGE}"),
        format!("pa/inner/q/x.py Possible {IMPORT_STATEMENT}"),
    ];
    assert_eq!(said_of(&as_read, "d/u.py"), expected);
}

/// A package's file is read, on each order, as the module of the first of its names under the roots for which that order gives it, and not as the module that the statement reached it by: the edge is possible where every run loads the module.
///
/// Scenario: five projects each have their own folder as their one root: `d`, `r`, `r/a`, `x` and `y`. `d/u.py` holds `from a.b import c`. `r/a/b/__init__.py` binds `__path__`, holds `from . import c` under it and, under that, defines a `__getattr__`. `y/a/b/c.py` is the one module of that name, and `x/b/k.py` makes `x/b` a folder of the name `b`. Asked with `d/u.py` on each of the 120 orders of the five roots, `CPython` 3.15.2 ran `r/a/b/__init__.py` as `a.b` and loaded `y/a/b/c.py` on every one: run as `a.b`, the file's `from . import c` asks for `a.b.c`. The page reads the file, on each order, as the module of the first of its names under the roots for which that order gives it (2.52): its name under the deeper root `r/a` is `b`, every order gives the file for `b`, and as `b` its statement asks for `b.c`, which nothing gives.
///
/// Expected behavior:
/// - the edge from `d/u.py` to `r/a/b/__init__.py` is certain, by a parent package;
/// - its edge to `y/a/b/c.py` is possible: the file makes the name `c` by its `__getattr__`, and read as `b` it loads no `y/a/b/c.py`.
#[test]
fn a_package_s_file_is_read_as_the_module_that_each_order_runs_it_as() {
    let files = ["d/u.py", "r/a/b/__init__.py", "x/b/k.py", "y/a/b/c.py"];
    let projects: [(&str, &[&str]); 5] = [
        ("d", &["d"]),
        ("r", &["r"]),
        ("r/a", &["r/a"]),
        ("x", &["x"]),
        ("y", &["y"]),
    ];
    let init = "r/a/b/__init__.py";
    let imports = [
        ("d/u.py", name("a.b", "c").binding("c")),
        (init, relative(1, "", "c").binding("c")),
    ];

    let as_read = read(&by_project(
        &files,
        &projects,
        &imports,
        &[(init, "__path__"), (init, "__getattr__")],
    ));

    let expected = [
        format!("r/a/b/__init__.py Certain {PARENT_PACKAGE}"),
        format!("y/a/b/c.py Possible {IMPORT_STATEMENT}"),
    ];
    assert_eq!(said_of(&as_read, "d/u.py"), expected);
}

/// An import that binds `__getattr__` in the `__init__.py` of a package that extends its path makes the name that the package lacks: `from ns import c` names that file, and no external package.
///
/// Scenario: under the top, `ns/__init__.py` binds `__path__` and holds `from ._g import __getattr__`; `ns/_g.py` defines a `__getattr__` that answers for every name; and `u.py` holds `from ns import c`. The name `ns.c` gives nothing, and a folder outside the codebase may hold it. Asked with `u.py`, `CPython` 3.15.2 ran `ns/__init__.py` and raised nothing; with the import taken out of that file it raised an `ImportError` for the name `c`.
///
/// Expected behavior:
/// - the one edge of `u.py` goes to `ns/__init__.py`, certain, by its import statement;
/// - the reading holds no external package and no missing import.
#[test]
fn a_getattr_that_an_extending_package_s_file_imports_names_that_file() {
    let files = ["ns/__init__.py", "ns/_g.py", "u.py"];
    let answers = relative(1, "_g", "__getattr__").binding("__getattr__");
    let imports = [
        ("ns/__init__.py", answers),
        ("u.py", name("ns", "c").binding("c")),
    ];
    let binds = [("ns/__init__.py", "__path__"), ("ns/_g.py", "__getattr__")];

    let as_read = read(&given(&files, &["."], &imports, &binds));

    let expected = [format!("ns/__init__.py Certain {IMPORT_STATEMENT}")];
    assert_eq!(said_of(&as_read, "u.py"), expected);
    assert_eq!(as_read.external, BTreeSet::new());
    assert_eq!(as_read.missing, BTreeSet::new());
}

/// Where an import of the package's file names the module on some orders alone, and a statement of that file loads the module on the others, the edge is certain: each order is asked for itself.
///
/// Scenario: five projects each have their own folder as their one root: the top, `d`, `m`, `r` and `r/w`. `m/w/__init__.py` binds `__path__` and holds `lazy import c` and under it `import r.w.c`. The codebase holds `c.py`, `r/w/c.py` and `r/w/r/w/c.py`, and `d/u.py` holds `from w import c`, which names `r/w/c.py`: the package `w` extends over the folder `r/w`. The lazy import binds `c`: on the orders that have the root `r/w` before the top it names `r/w/c.py`, the module itself, and on the others `c.py`. And `import r.w.c` loads `r/w/c.py` on the orders that have the top before `r/w`, and `r/w/r/w/c.py` on the others. Run with `d/u.py` on each of the 120 orders of the five roots, `CPython` 3.15.2 held `r/w/c.py` among its modules on every one: as `r.w.c` on the 60 that have the top first of the two, and as `c`, once the name is read from the package, on the other 60.
///
/// Expected behavior:
/// - the edge from `d/u.py` to `m/w/__init__.py` is certain, by a parent package;
/// - its edge to `r/w/c.py` is certain: on each order either the import that binds `c` names that file, or the statement under it loads it.
#[test]
fn an_edge_is_certain_where_each_order_names_the_module_or_loads_it() {
    let files = [
        "c.py",
        "d/u.py",
        "m/w/__init__.py",
        "r/w/c.py",
        "r/w/r/w/c.py",
    ];
    let projects: [(&str, &[&str]); 5] = [
        (".", &["."]),
        ("d", &["d"]),
        ("m", &["m"]),
        ("r", &["r"]),
        ("r/w", &["r/w"]),
    ];
    let init = "m/w/__init__.py";
    let second = NonZeroU32::MIN.saturating_add(1);
    let lazy = Import::module("c", Loads::Later).binding("c");
    let imports = [
        ("d/u.py", name("w", "c").binding("c")),
        (init, lazy),
        (init, module("r.w.c").binding("r").on_line(second)),
    ];

    let as_read = read(&by_project(
        &files,
        &projects,
        &imports,
        &[(init, "__path__")],
    ));

    let expected = [
        format!("m/w/__init__.py Certain {PARENT_PACKAGE}"),
        format!("r/w/c.py Certain {IMPORT_STATEMENT}"),
    ];
    assert_eq!(said_of(&as_read, "d/u.py"), expected);
}
