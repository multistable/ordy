// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a namespace package: the `__init__.py` that extends its path, its portions, and the part that it lacks, as the lookup gives them, each against a statement of `docs/spec/graph.md` (2.20, 2.26, 2.36 to 2.38); `namespace/edges.rs` holds those of the edges that it gives, and the helpers here make a codebase under given roots or by project.

use crate::graph::{Certainty, Edge, Loads};
use crate::written::{Bound, Codebase, Found, Given, Import, Rooted, look_up};

use super::owned;
use super::reading::{BELOW, edge};

mod edges;

/// Returns the codebase of `files` with `imports` and the names that files
/// bind at their top level, `binds`, each on the second line of its file,
/// where `found` is what is found of its roots.
fn written(
    files: &[&str],
    found: Found,
    imports: &[(&str, Import)],
    binds: &[(&str, &str)],
) -> Codebase {
    let pair = |(file, bound): &(&str, &str)| Bound::on_line(file, bound, BELOW);
    Codebase {
        files: owned(files),
        found,
        imports: imports
            .iter()
            .map(|(file, import)| ((*file).to_owned(), import.clone()))
            .collect(),
        binds: binds.iter().map(pair).collect(),
        installs: Vec::new(),
    }
}

/// Returns the codebase of `files` under the roots `given`, in the order
/// given, with `imports` and `binds`.
pub(super) fn given(
    files: &[&str],
    given: &[&str],
    imports: &[(&str, Import)],
    binds: &[(&str, &str)],
) -> Codebase {
    written(files, Found::Given(owned(given)), imports, binds)
}

/// Returns the codebase of `files` whose `projects`, each a folder beside
/// the roots that its file states, are given in their order, with
/// `imports` and `binds`.
pub(super) fn by_project(
    files: &[&str],
    projects: &[(&str, &[&str])],
    imports: &[(&str, Import)],
    binds: &[(&str, &str)],
) -> Codebase {
    let rooted = |roots: &[&str]| {
        let mut roots = owned(roots).into_iter();
        Rooted::Stated {
            root: roots.next().unwrap_or_default(),
            more: roots.collect(),
            dropped: Vec::new(),
        }
    };
    let found = projects
        .iter()
        .map(|(folder, roots)| ((*folder).to_owned(), rooted(roots)))
        .collect();
    written(files, Found::Projects(found), imports, binds)
}

/// Returns the possible edge from `from` to `to`, at import.
pub(super) fn possible(from: &str, to: &str, mechanism: &str) -> Edge {
    Edge::known(from, to, Certainty::Possible, Loads::AtImport, mechanism)
}

/// Returns the certain edge from `from` to `to`, at import.
pub(super) fn certain(from: &str, to: &str, mechanism: &str) -> Edge {
    edge(from, to, Loads::AtImport, mechanism)
}

/// Returns what `name` gives the file `from` in `codebase`, reading by
/// reading.
pub(super) fn gives(name: &str, from: &str, codebase: &Codebase) -> Vec<Given> {
    look_up(name, from, codebase)
        .into_iter()
        .map(|looked| looked.gives)
        .collect()
}

/// Returns the file `path` as the one file that a name gives, in one
/// reading.
fn one(path: &str) -> Vec<Given> {
    vec![Given::File(path.to_owned())]
}

/// An `__init__.py` that binds `__path__` makes its package a namespace package over every folder of its name, and one that binds none closes the name in its own folder.
///
/// Scenario: under the given roots `r1`, `r2` and `r3`, the package `pkg` stands three times: in `r1` with an `__init__.py` and the module `a`, in `r2` as a folder with no `__init__.py` and the module `b`, and in `r3` with an `__init__.py` and the module `c`. The names `pkg.a`, `pkg.b` and `pkg.c` are looked up twice: where the codebase gives `__path__` as bound by the `__init__.py` of `r1`, and where it gives no name as bound.
///
/// Expected behavior:
/// - where the first `__init__.py` binds `__path__`, each of the three names gives its module, in whichever root it stands;
/// - where it binds none, `pkg.a` gives its module, and `pkg.b` and `pkg.c` give nothing.
#[test]
fn an_init_that_binds_its_path_takes_every_folder_of_its_name() {
    let files = [
        "r1/pkg/__init__.py",
        "r1/pkg/a.py",
        "r2/pkg/b.py",
        "r3/pkg/__init__.py",
        "r3/pkg/c.py",
    ];
    let roots = ["r1", "r2", "r3"];
    let extends = given(&files, &roots, &[], &[("r1/pkg/__init__.py", "__path__")]);
    let plain = given(&files, &roots, &[], &[]);
    let names = ["pkg.a", "pkg.b", "pkg.c"];

    let over = names.map(|name| gives(name, "", &extends));
    let closed = names.map(|name| gives(name, "", &plain));

    assert_eq!(
        over,
        [one("r1/pkg/a.py"), one("r2/pkg/b.py"), one("r3/pkg/c.py")]
    );
    assert_eq!(
        closed,
        [
            one("r1/pkg/a.py"),
            vec![Given::Nothing],
            vec![Given::Nothing]
        ]
    );
}

/// The portion of the `__init__.py` that decides a namespace package stands first, and its other portions follow in the order given.
///
/// Scenario: under the given roots `r1`, `r2` and `r3`, `pkg` is a folder with no `__init__.py` in `r1` and in `r3`, and a package whose `__init__.py` binds `__path__` in `r2`. The module `m` stands in all three in the first codebase, and in `r1` and `r3` alone in the second. `pkg.m` is looked up in each.
///
/// Expected behavior:
/// - where every portion holds `m`, the name gives the one of `r2`, whose `__init__.py` decides, though `r1` is tried first;
/// - where the deciding portion holds none, it gives the one of `r1`, the first of the others in the order given.
#[test]
fn the_portion_of_the_init_that_decides_stands_first_and_the_others_in_the_order_given() {
    let binds = [("r2/pkg/__init__.py", "__path__")];
    let roots = ["r1", "r2", "r3"];
    let every = [
        "r1/pkg/m.py",
        "r2/pkg/__init__.py",
        "r2/pkg/m.py",
        "r3/pkg/m.py",
    ];
    let others = ["r1/pkg/m.py", "r2/pkg/__init__.py", "r3/pkg/m.py"];

    let decided = gives("pkg.m", "", &given(&every, &roots, &[], &binds));
    let ordered = gives("pkg.m", "", &given(&others, &roots, &[], &binds));

    assert_eq!(decided, one("r2/pkg/m.py"));
    assert_eq!(ordered, one("r1/pkg/m.py"));
}

/// The first regular package in the order given closes the name, whatever folder with no `__init__.py` stands before it, and an `__init__.py` that extends its path before it takes the regular package's folder as a portion.
///
/// Scenario: `pkg` is a folder with no `__init__.py` in `r1`, with the module `a`; a package whose `__init__.py` binds no name in `r2`, with the module `c`; and a package whose `__init__.py` binds `__path__` in `r3`, with the module `b`. The names `pkg`, `pkg.a`, `pkg.b` and `pkg.c` are looked up under the roots given as `r1`, `r2`, `r3`, and then as `r1`, `r3`, `r2`.
///
/// Expected behavior:
/// - with the regular package before the one that extends, `pkg` gives the regular package's `__init__.py`, `pkg.c` its module, and `pkg.a` and `pkg.b` nothing, with no external package named;
/// - with the one that extends first, `pkg` gives that `__init__.py`, and each of the three modules is given, the regular package's among them.
#[test]
fn a_regular_package_closes_the_name_whatever_folder_with_no_init_stands_before_it() {
    let files = [
        "r1/pkg/a.py",
        "r2/pkg/__init__.py",
        "r2/pkg/c.py",
        "r3/pkg/__init__.py",
        "r3/pkg/b.py",
    ];
    let binds = [("r3/pkg/__init__.py", "__path__")];
    let regular = given(&files, &["r1", "r2", "r3"], &[], &binds);
    let extends = given(&files, &["r1", "r3", "r2"], &[], &binds);
    let names = ["pkg", "pkg.a", "pkg.b", "pkg.c"];

    let closed = names.map(|name| gives(name, "", &regular));
    let outside: Vec<Option<String>> = ["pkg.a", "pkg.b"]
        .iter()
        .flat_map(|name| look_up(name, "", &regular))
        .map(|looked| looked.outside)
        .collect();
    let over = names.map(|name| gives(name, "", &extends));

    assert_eq!(
        closed,
        [
            one("r2/pkg/__init__.py"),
            vec![Given::Nothing],
            vec![Given::Nothing],
            one("r2/pkg/c.py")
        ]
    );
    assert_eq!(outside, [None, None]);
    assert_eq!(
        over,
        [
            one("r3/pkg/__init__.py"),
            one("r1/pkg/a.py"),
            one("r3/pkg/b.py"),
            one("r2/pkg/c.py")
        ]
    );
}

/// A place that holds a module of a namespace package's name gives the package no portion, whatever folder stands beside the module.
///
/// Scenario: `r1` holds the package `pkg`, whose `__init__.py` binds `__path__`, with the module `a`; `r2` holds the module `pkg.py` beside a folder `pkg` with no `__init__.py` and the file `b.py` in it. `pkg.a` and `pkg.b` are looked up under the roots given as `r1`, `r2`, and `pkg` and `pkg.a` under `r2`, `r1`.
///
/// Expected behavior:
/// - with the package first, `pkg.a` gives its module, and `pkg.b` gives nothing, as a part that the namespace package lacks: the external package `pkg.b`;
/// - with the module first, `pkg` gives the module `r2/pkg.py`, and `pkg.a`, looked up in a module, gives nothing and names no external package.
#[test]
fn a_module_beside_a_folder_with_no_init_gives_a_namespace_package_no_portion() {
    let files = [
        "r1/pkg/__init__.py",
        "r1/pkg/a.py",
        "r2/pkg.py",
        "r2/pkg/b.py",
    ];
    let binds = [("r1/pkg/__init__.py", "__path__")];
    let package = given(&files, &["r1", "r2"], &[], &binds);
    let first = given(&files, &["r2", "r1"], &[], &binds);
    let lacking = |name: &str, codebase: &Codebase| -> Vec<(Given, Option<String>)> {
        look_up(name, "", codebase)
            .into_iter()
            .map(|looked| (looked.gives, looked.outside))
            .collect()
    };

    assert_eq!(gives("pkg.a", "", &package), one("r1/pkg/a.py"));
    assert_eq!(
        lacking("pkg.b", &package),
        [(Given::Nothing, Some("pkg.b".to_owned()))]
    );
    assert_eq!(gives("pkg", "", &first), one("r2/pkg.py"));
    assert_eq!(lacking("pkg.a", &first), [(Given::Nothing, None)]);
}

/// Under given roots a namespace package's first portion is the one that Python searches first, so a module that two portions hold is the first portion's, for certain.
///
/// Scenario: under the given roots `pa` and `pb`, each root holds the package `suite`, whose `__init__.py` binds `__path__`, and `suite/gear.py`. `pb/run.py` holds `import suite.gear`. On that path Python runs `pa/suite/__init__.py` and loads `pa/suite/gear.py`.
///
/// Expected behavior:
/// - `pb/run.py` names `pa/suite/gear.py` for certain, with `pa/suite/__init__.py` on the way, and has no edge to a file of `pb`;
/// - `pb/suite/gear.py` bears no module name.
#[test]
fn under_given_roots_a_module_of_two_portions_is_the_first_portion_s() {
    let run = "pb/run.py";
    let (first, second) = ("pa/suite/__init__.py", "pb/suite/__init__.py");
    let (taken, hidden) = ("pa/suite/gear.py", "pb/suite/gear.py");
    let binds = [(first, "__path__"), (second, "__path__")];
    let imports = [(run, Import::module("suite.gear", Loads::AtImport))];
    let files = [first, taken, run, second, hidden];
    let codebase = given(&files, &["pa", "pb"], &imports, &binds);

    let read = crate::written::read(&codebase);

    assert_eq!(
        read.edges,
        super::reading::sorted(&[
            certain(run, first, crate::written::PARENT_PACKAGE),
            certain(run, taken, crate::graph::IMPORT_STATEMENT),
        ])
    );
    assert_eq!(crate::written::module_name(hidden, &codebase), None);
}
