// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that may be among grimp's modules of a check's root packages, held to the module table that the finder makes of trees drawn from a few folders and names, on paths of roots in several orders (3.5 and 2.11 of `docs/spec/compat.md`).

use graph::{Builder, Graph, Head, Kind, Snapshot};

use super::{Packages, Table};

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
