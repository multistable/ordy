// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that may be among grimp's modules of a check's root packages, held to the module table that the finder makes of trees drawn from a few folders and names, on paths of roots in several orders; and the roots that find a root package that none does (2.7, 2.11 and 3.5 of `docs/spec/compat.md`).

use graph::{Builder, Graph, Head, Kind, Snapshot};

use super::{Packages, Roots, Table, roots_that_find};
use crate::{Given, options};

/// The folders that a drawn tree's files stand in, the top among them.
const FOLDERS: [&str; 9] = [
    "", "a/", "a/b/", "src/", "src/a/", "src/a/b/", "x/", "x/a/", "tests/a/",
];

/// The names that a drawn tree's files bear in a folder.
const NAMES: [&str; 4] = ["__init__.py", "m.py", "a.py", "b.py"];

/// The roots' paths that a drawn tree is found on, each in its order.
const PATHS: [&[&str]; 4] = [&["."], &["src"], &["src", "."], &[".", "x", "src"]];

/// The root packages that a drawn tree is checked with.
const ROOTS: [&[&str]; 4] = [&["a"], &["a.b"], &["b", "a"], &["x.a"]];

/// Returns the drawn tree `draw`: each file of every folder and name
/// whose bit of `draw`, counted on from one draw to the next, is set.
fn drawn(draw: u64) -> Vec<String> {
    let mut paths = Vec::new();
    let mut bits = draw.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for folder in FOLDERS {
        for name in NAMES {
            if bits & 1 == 1 {
                paths.push(format!("{folder}{name}"));
            }
            bits = bits.rotate_right(1) ^ (bits >> 7);
        }
    }
    paths
}

/// Returns the graph whose files are `paths`, and nothing else.
fn graph_of(paths: &[String]) -> Snapshot {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
    }
    builder.freeze().unwrap()
}

/// Every module that the finder names stands in a file that the root packages' folders may hold, on every path of roots, and a file outside every such folder is no module.
///
/// Scenario: 500 trees are drawn from files in nine folders, the top, `a`, `a/b`, `src`, `src/a`, `src/a/b`, `x`, `x/a` and `tests/a`, each named `__init__.py`, `m.py`, `a.py` or `b.py`; each is found on four paths of roots, `.`, `src`, `src` then `.`, and `.` then `x` then `src`, with four lists of root packages, `a`, `a.b`, `b` with `a`, and `x.a`; and the folders of `a.b` are asked of `a/b/m.py`, `src/a/b.py`, `a/bc/m.py`, `ab/m.py`, `a.py` and `b/a/b/m.py`.
///
/// Expected behavior:
/// - each file of every table that the finder makes is one that the root packages' folders may hold;
/// - the folders of `a.b` are `a/b`, and may hold `a/b/m.py`, `src/a/b.py` and `b/a/b/m.py`, and not `a/bc/m.py`, `ab/m.py` or `a.py`.
#[test]
fn every_module_that_the_finder_names_stands_in_a_file_that_the_folders_may_hold() {
    let mut tables = 0;
    for draw in 0..500 {
        let paths = drawn(draw);
        let snapshot = graph_of(&paths);
        let graph = Graph::<Head>::of(&snapshot);
        for folders in PATHS {
            let folders: Vec<String> = folders.iter().map(|folder| (*folder).to_owned()).collect();
            for roots in ROOTS {
                let roots: Vec<String> = roots.iter().map(|root| (*root).to_owned()).collect();
                let Ok(table) = Table::of(&graph, &folders, &roots) else {
                    continue;
                };
                tables += 1;
                let packages = Packages::named(&roots);
                for file in table.names.keys() {
                    let path = graph.path(*file).unwrap_or_default();
                    assert!(
                        packages.may_hold(path),
                        "{path} of {roots:?} on {folders:?}"
                    );
                }
            }
        }
    }
    assert!(tables > 1_000, "only {tables} tables were made");

    let dotted = Packages::named(&["a.b".to_owned()]);
    assert_eq!(dotted.folders(), ["a/b"]);
    let held = ["a/b/m.py", "src/a/b.py", "b/a/b/m.py"].map(|path| dotted.may_hold(path));
    assert_eq!(held, [true, true, true]);
    let held = ["a/bc/m.py", "ab/m.py", "a.py"].map(|path| dotted.may_hold(path));
    assert_eq!(held, [false, false, false]);
}

/// A root package that no root finds is found by one folder more after the codebase's roots, which stay; and where one folder is not the whole answer, or which one is not known, that is what is said.
///
/// Scenario: trees of the package `app`, and of `app` with `lib`, stand in one folder, in two, or in none, and are asked, under the roots given, for the roots that find `app`, or `app` with `lib`.
///
/// Expected behavior:
/// - `app` in `backend/src` is found by `.` and then `backend/src`, and at the top by `src` and then `.`;
/// - `app` in `backend` beside `lib` at the top is found by `.` and then `backend`;
/// - `Unsure` where two folders hold `app`, where `app` and `lib` stand each in a folder of its own, and where the top holds a module `lib.py` in the place of the package beside `app`;
/// - nothing where the folder that holds `app` is a package itself, where only a module `app.py` stands, in a folder's place or beside it, where a regular package holds it, where no folder holds `lib`, where the roots given find it, or where they find a module `app.py` in its place.
#[test]
fn the_roots_that_find_every_root_package_are_given_where_one_folder_does() {
    let found = |files: &[&str], folders: &[&str], packages: &[&str]| {
        let owned = |texts: &[&str]| texts.iter().map(|text| (*text).to_owned()).collect();
        let files: Vec<String> = owned(files);
        let folders: Vec<String> = owned(folders);
        let snapshot = graph_of(&files);
        let file = format!(
            "[importlinter]\nroot_packages =\n    {}\n\n[importlinter:contract:any]\nname = any\n",
            packages.join("\n    ")
        );
        let read = options(&Given::Ini(file)).unwrap().unwrap();
        roots_that_find(&Graph::<Head>::of(&snapshot), &folders, &read)
    };
    let given = |roots: &[&str]| {
        let roots = roots.iter().map(|root| (*root).to_owned());
        Some(Roots::Found(roots.collect()))
    };

    let below = ["backend/src/app/__init__.py", "backend/src/app/a.py"];
    assert_eq!(
        found(&below, &["."], &["app"]),
        given(&[".", "backend/src"])
    );
    assert_eq!(
        found(&["app/a.py"], &["src"], &["app"]),
        given(&["src", "."])
    );
    let nested = ["app/pyproject.py", "app/app/__init__.py"];
    assert_eq!(found(&nested, &["src"], &["app.app"]), given(&["src", "."]));
    let beside = ["backend/app/__init__.py", "lib/__init__.py"];
    let both = found(&beside, &["."], &["app", "lib"]);
    assert_eq!(both, given(&[".", "backend"]));

    let twice = ["one/app/__init__.py", "two/app/__init__.py"];
    assert_eq!(found(&twice, &["."], &["app"]), Some(Roots::Unsure));
    let apart = ["one/app/__init__.py", "two/lib/__init__.py"];
    let both = found(&apart, &["."], &["app", "lib"]);
    assert_eq!(both, Some(Roots::Unsure));
    let placed = ["lib.py", "one/app/__init__.py", "one/lib/__init__.py"];
    let both = found(&placed, &["."], &["app", "lib"]);
    assert_eq!(both, Some(Roots::Unsure));
    assert_eq!(found(&twice[..1], &["."], &["app", "lib"]), None);
    let inside = ["pkg/__init__.py", "pkg/app/__init__.py"];
    assert_eq!(found(&inside, &["."], &["app"]), None);
    assert_eq!(found(&["src/app.py"], &["."], &["app"]), None);
    assert_eq!(
        found(&["src/app.py", "src/app/a.py"], &["."], &["app"]),
        None
    );
    let held = ["src/app/__init__.py", "src/app/core/__init__.py"];
    assert_eq!(found(&held, &["."], &["app.core"]), None);
    assert_eq!(found(&["app/a.py"], &["."], &["app"]), None);
    assert_eq!(found(&["app.py", "lib/app/a.py"], &["."], &["app"]), None);
}
