// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a file's own project, of the module name that two files of two projects bear, and of the names that the reading keeps as borne by several files (1.11, 2.36 and 2.53 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use crate::graph::IMPORT_STATEMENT;
use crate::written::{Borne, Way, module_name, read};

use super::namespace::{by_project, certain, given, possible};
use super::owned;
use super::reading::{module, sorted};

/// A file's own project is the deepest that it stands under, and a project that encloses it is another project.
///
/// Scenario: the projects `a`, `b` and `b/inner`, each rooted at its `src`: `a` and `b` each hold `utils.py`, `b` holds `x.py`, and `b/inner` holds `main.py`. Both `x.py` and `main.py` hold `import utils`.
///
/// Expected behavior:
/// - `b/src/x.py` has a certain edge to its own project's `utils.py`;
/// - `b/inner/src/main.py`, whose own project holds none, has a possible edge to each of the two, the enclosing project's among them.
#[test]
fn an_enclosing_project_is_another_project() {
    let (main, x) = ("b/inner/src/main.py", "b/src/x.py");
    let files = ["a/src/utils.py", "b/src/utils.py", x, main];
    let projects: [(&str, &[&str]); 3] = [
        ("a", &["a/src"]),
        ("b", &["b/src"]),
        ("b/inner", &["b/inner/src"]),
    ];
    let imports = [(x, module("utils")), (main, module("utils"))];

    let read = read(&by_project(&files, &projects, &imports, &[]));

    assert_eq!(
        read.edges,
        sorted(&[
            certain(x, "b/src/utils.py", IMPORT_STATEMENT),
            possible(main, "a/src/utils.py", IMPORT_STATEMENT),
            possible(main, "b/src/utils.py", IMPORT_STATEMENT),
        ])
    );
}

/// Two files of two projects bear one module name, each from its own project, and a file that an earlier root of its own project hides bears none.
///
/// Scenario: the project `a` states two roots, `a/one` and `a/two`, each with `utils.py`, and the project `b`, rooted at its own folder, holds `utils.py` too.
///
/// Expected behavior:
/// - `a/one/utils.py` and `b/utils.py` each have the module name `utils`;
/// - `a/two/utils.py`, which the first root of its own project hides, has none.
#[test]
fn two_files_of_two_projects_bear_one_module_name_and_a_hidden_file_bears_none() {
    let files = ["a/one/utils.py", "a/two/utils.py", "b/utils.py"];
    let projects: [(&str, &[&str]); 2] = [("a", &["a/one", "a/two"]), ("b", &["b"])];
    let codebase = by_project(&files, &projects, &[], &[]);

    let names = files.map(|file| module_name(file, &codebase));

    assert_eq!(
        names,
        [Some("utils".to_owned()), None, Some("utils".to_owned())]
    );
}

/// The reading keeps each name that several files bear, with its files in the order of their paths and with which way it is.
///
/// Scenario: the projects `billing` and `core`, each rooted at its `src`, each hold the package `acme`, whose `__init__.py` binds `__path__`, and the module `utils.py`; `core` holds `acme/ledger.py` too. The codebase is read by project, and then with the two `src` folders as given roots.
///
/// Expected behavior:
/// - by project, two names are kept: `acme`, the two `__init__.py` of a namespace package, and `utils`, a module of several projects, each with its two files in the order of their paths; `acme.ledger`, which one file bears, is not kept;
/// - under the given roots, where the first of each is taken alone, no name is kept.
#[test]
fn the_reading_keeps_each_name_that_several_files_bear_with_its_way() {
    let inits = ["billing/src/acme/__init__.py", "core/src/acme/__init__.py"];
    let modules = ["billing/src/utils.py", "core/src/utils.py"];
    let files = [
        inits[0],
        inits[1],
        modules[0],
        modules[1],
        "core/src/acme/ledger.py",
    ];
    let projects: [(&str, &[&str]); 2] = [("billing", &["billing/src"]), ("core", &["core/src"])];
    let binds = inits.map(|init| (init, "__path__"));

    let by_project = read(&by_project(&files, &projects, &[], &binds));
    let given = read(&given(&files, &["billing/src", "core/src"], &[], &binds));

    let kept = |way: Way, files: [&str; 2]| Borne {
        way,
        files: owned(&files),
    };
    assert_eq!(
        by_project.borne,
        BTreeMap::from([
            ("acme".to_owned(), kept(Way::NamespacePackage, inits)),
            ("utils".to_owned(), kept(Way::SeveralProjects, modules)),
        ])
    );
    assert_eq!(given.borne, BTreeMap::new());
}

/// A root that a file's own project gives is its own project's for that file, though an earlier project gives the same folder too.
///
/// Scenario: the project `a` states the root `lib`; the project `b` states `lib` too, and then its own folder; and the project `c` is rooted at its own folder. `lib` and `c` each hold `utils.py`, and `b/main.py` holds `import utils`.
///
/// Expected behavior:
/// - the one edge of the reading goes from `b/main.py` to `lib/utils.py`, certain: the module under the root that its own project gives is its own project's, and no edge goes to the one of `c`.
#[test]
fn a_root_that_an_earlier_project_gives_too_is_the_own_project_s_for_its_files() {
    let files = ["lib/utils.py", "c/utils.py", "b/main.py"];
    let projects: [(&str, &[&str]); 3] = [("a", &["lib"]), ("b", &["lib", "b"]), ("c", &["c"])];
    let imports = [("b/main.py", module("utils"))];

    let read = read(&by_project(&files, &projects, &imports, &[]));

    assert_eq!(
        read.edges,
        [certain("b/main.py", "lib/utils.py", IMPORT_STATEMENT)]
    );
}

/// Returns the names that the reading of `codebase` keeps as borne by several files, each with its way.
fn ways_kept(codebase: &crate::written::Codebase) -> Vec<(String, Way)> {
    let borne = read(codebase).borne.into_iter();
    borne.map(|(name, borne)| (name, borne.way)).collect()
}

/// A name is kept as a namespace package's where one order that counts for one of its files gives it so, though another order that counts gives that file as the package's one file.
///
/// Scenario: the projects `r1`, `r2`, `r2/a/b` and `r3` each give their own folder as their root. `r1/a/__init__.py` extends its path and `r2/a/__init__.py` does not; `r2/a/b/__init__.py` extends its path, a file of the project that stands inside `r2`, and `r3/a/b/__init__.py` does not. Where `r1` stands before `r2`, `a` is the package of `r1`, whose path takes the folders `r2/a` and `r3/a`, and where `r2` stands before `r3` the name `a.b` gives the `__init__.py` of `r2`, whose path takes the folder `r3/a/b` with its `__init__.py`. Where `r2` stands before `r1`, `a` is the regular package of `r2`, and `a.b` its one folder's.
///
/// Expected behavior:
/// - the names that several files bear are `a` and `a.b`, each kept as a namespace package's.
#[test]
fn a_name_is_kept_as_a_namespace_package_s_where_one_order_that_counts_gives_it_so() {
    let files = [
        "r1/a/__init__.py",
        "r2/a/__init__.py",
        "r2/a/b/__init__.py",
        "r3/a/b/__init__.py",
    ];
    let binds = [
        ("r1/a/__init__.py", "__path__"),
        ("r2/a/b/__init__.py", "__path__"),
    ];
    let projects: [(&str, &[&str]); 4] = [
        ("r1", &["r1"]),
        ("r2", &["r2"]),
        ("r2/a/b", &["r2/a/b"]),
        ("r3", &["r3"]),
    ];

    let kept = ways_kept(&by_project(&files, &projects, &[], &binds));

    let namespace = |name: &str| (name.to_owned(), Way::NamespacePackage);
    assert_eq!(kept, [namespace("a"), namespace("a.b")]);
}

/// A name is kept as a namespace package's where it is one for one of the files that bear it, though it is a regular package for another.
///
/// Scenario: the projects `a` and `b` each give their own folder as their root. `a/p/__init__.py` extends its path, and `b/p/__init__.py` does not. For the file of `a`, where `a` stands first, the name `p` gives that file and its path takes the folder `b/p` with its `__init__.py`; for the file of `b`, the name gives a regular package.
///
/// Expected behavior:
/// - the one name that several files bear is `p`, kept as a namespace package's.
#[test]
fn a_name_is_kept_as_a_namespace_package_s_where_it_is_one_for_one_of_its_files() {
    let files = ["a/p/__init__.py", "b/p/__init__.py"];
    let binds = [("a/p/__init__.py", "__path__")];
    let projects: [(&str, &[&str]); 2] = [("a", &["a"]), ("b", &["b"])];

    let kept = ways_kept(&by_project(&files, &projects, &[], &binds));

    assert_eq!(kept, [("p".to_owned(), Way::NamespacePackage)]);
}
