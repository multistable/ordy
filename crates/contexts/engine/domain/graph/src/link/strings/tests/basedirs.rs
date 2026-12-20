// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a test's strings and declarations load through pytest's basedirs: a bare name read through the test's own basedir and through another, the open start of a folded string read through its own and on the roots beside it, and no package on the way to the test's own name there (2.82 of `docs/spec/graph.md`).

use super::{
    Owned, built_of, built_under, edge, edges_in, folded, literal, nothing, open, pragma, read,
};
use crate::{Certainty, Loads};
use crate::{Graph, Head};

/// The files of two folders of tests with no `__init__.py`, each a
/// basedir with a conftest and a helper `helpers.py`, the first with a
/// test and a package of plugins, the second with a package `shared`.
const PATHS: [&str; 9] = [
    "tests/conftest.py",
    "tests/helpers.py",
    "tests/plugins/__init__.py",
    "tests/plugins/x.py",
    "tests/test_a.py",
    "other/tests/conftest.py",
    "other/tests/helpers.py",
    "other/tests/shared/__init__.py",
    "other/tests/shared/data.py",
];

/// A test's literals and its declaration of a bare name are read through its own basedir and through another, keeping their mechanisms, and the open start of a folded string through its own; a file that stands in no basedir reads the same name on the roots alone.
///
/// Scenario: under the top as the one root, given, `tests/test_a.py` holds the literal `helpers.make` on line 3 and `shared.data` on line 4, `# ordy: loads(helpers, helpers.nothing)` on line 5, and on line 6 a folded string whose open start is `plugins.`; `app.py`, at the top, holds the literal `helpers.make` on line 1. The edges from both files, and the missing names of the declarations, are read.
///
/// Expected behavior:
/// - `tests/test_a.py` has a possible edge by `string` to `tests/helpers.py` on line 3, which its own basedir gives on the way to `helpers.make`, and none to `other/tests/helpers.py`, whose basedir gives no file for the whole name; and on line 4 to `other/tests/shared/__init__.py` and `other/tests/shared/data.py`, which another basedir alone gives for `shared.data`;
/// - it has an edge by `declared` to `tests/helpers.py`, certain, and to `other/tests/helpers.py`, possible, each on line 5;
/// - it has a possible edge by `string` on line 6 to `tests/plugins/__init__.py` and to `tests/plugins/x.py`, the files beneath the package that its own basedir gives for the open start;
/// - no declared name is missing: `helpers.nothing`, read through the test's own basedir, is no missing name;
/// - beside these, it has only its edge by `conftest` to `tests/conftest.py`, of pytest's loading;
/// - `app.py`, which stands in no basedir, has no edge, the roots giving nothing for `helpers.make`.
#[test]
fn a_test_s_strings_and_declarations_are_read_through_the_basedirs() {
    let mut test = nothing();
    test.strings = vec![
        literal("helpers.make", 3, None),
        literal("shared.data", 4, None),
    ];
    test.pragmas = vec![pragma("ordy", "loads", &["helpers", "helpers.nothing"], 5)];
    test.pragmas_within = vec![None];
    test.folded = vec![folded(None, open("plugins."), 6)];
    let mut app = nothing();
    app.strings = vec![literal("helpers.make", 1, None)];
    let says = [("tests/test_a.py", &test)];

    let builder = built_of(&PATHS, &app, &says);
    let edges = edges_in(&PATHS, &app, &says, "tests/test_a.py");

    let string = |to, line| edge(to, "string", Certainty::Possible, Loads::AtImport, line);
    let declared = |to, certainty| edge(to, "declared", certainty, Loads::AtImport, 5);
    let mut expected: Vec<Owned> = vec![
        string("tests/helpers.py", 3),
        string("other/tests/shared/__init__.py", 4),
        string("other/tests/shared/data.py", 4),
        declared("tests/helpers.py", Certainty::Certain),
        declared("other/tests/helpers.py", Certainty::Possible),
        string("tests/plugins/__init__.py", 6),
        string("tests/plugins/x.py", 6),
        edge(
            "tests/conftest.py",
            "conftest",
            Certainty::Certain,
            Loads::AtImport,
            0,
        ),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
    assert_eq!(builder.declarations().missing, []);
    assert_eq!(edges_in(&PATHS, &app, &says, "app.py"), []);
}

/// The files of a package of tests in a folder whose name is no
/// identifier, the basedir that its files stand in, which gives them no
/// module name.
const OWN_NAME: [&str; 3] = [
    "my-tests/pkg/__init__.py",
    "my-tests/pkg/helpers.py",
    "my-tests/pkg/test_x.py",
];

/// A test's string that names the test itself through its basedir gives no edge to the packages on the way, which a run loads before the test, as it gives none to those of a module name.
///
/// Scenario: under the top as the one root, given, `my-tests/pkg/test_x.py`, which has no module name, holds the literal `pkg.test_x.Case` on line 3, as a logger's or a class's name is written, and `pkg.helpers` on line 4. Its edges are read.
///
/// Expected behavior:
/// - it has a possible edge by `string` to `my-tests/pkg/helpers.py` on line 4, read through its basedir;
/// - it has none by a string to itself or to `my-tests/pkg/__init__.py`, which pytest imports as `pkg` before it imports the test as `pkg.test_x`;
/// - beside it, only its edge by `parent package` to `my-tests/pkg/__init__.py`, of pytest's loading.
#[test]
fn a_test_s_string_of_its_own_name_through_its_basedir_gives_no_edge_to_its_packages() {
    let mut test = nothing();
    test.strings = vec![
        literal("pkg.test_x.Case", 3, None),
        literal("pkg.helpers", 4, None),
    ];
    let says = [("my-tests/pkg/test_x.py", &test)];

    let edges = edges_in(&OWN_NAME, &nothing(), &says, "my-tests/pkg/test_x.py");

    let mut expected: Vec<Owned> = vec![
        edge(
            "my-tests/pkg/helpers.py",
            "string",
            Certainty::Possible,
            Loads::AtImport,
            4,
        ),
        edge(
            "my-tests/pkg/__init__.py",
            "parent package",
            Certainty::Certain,
            Loads::AtImport,
            0,
        ),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
}

/// A test that stands in the codebase's top, a basedir that is no root, reads its own name from there, so that its string of that name gives no edge to its package.
///
/// Scenario: under the root `src`, given, the package `pkg` at the top holds `test_x.py`, whose basedir is the top, which is no root, so that it has no module name; `test_x.py` holds the literal `pkg.test_x.Case` on line 3. Its edges are read.
///
/// Expected behavior:
/// - it has no edge by `string`, to itself or to `pkg/__init__.py`, which pytest imports as `pkg` before it;
/// - its one edge is by `parent package` to `pkg/__init__.py`, of pytest's loading.
#[test]
fn a_test_at_a_top_that_is_a_basedir_reads_its_own_name_there() {
    let paths = ["src/lib.py", "pkg/__init__.py", "pkg/test_x.py"];
    let mut test = nothing();
    test.strings = vec![literal("pkg.test_x.Case", 3, None)];
    let says = [("pkg/test_x.py", &test)];

    let snapshot = built_under(&["src"], &paths, &nothing(), &says)
        .freeze()
        .unwrap();

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(
        read(&graph, "pkg/test_x.py"),
        [(
            "pkg/__init__.py",
            "parent package",
            Certainty::Certain,
            Loads::AtImport,
            0
        )]
    );
}

/// The files of a package `plugins` at the top and of one of the same
/// name in a folder of tests, a basedir, beside a test there.
const BESIDE: [&str; 6] = [
    "plugins/__init__.py",
    "plugins/y.py",
    "tests/conftest.py",
    "tests/plugins/__init__.py",
    "tests/plugins/x.py",
    "tests/test_a.py",
];

/// The open start of a test's folded string, whose first part its own basedir decides and the roots give too, is read through both, the roots' reading standing beside, as a statement's does.
///
/// Scenario: under the top as the one root, given, the folder `tests`, with no `__init__.py`, holds `conftest.py`, the package `plugins` with `x.py`, and `test_a.py`, which holds on line 6 a folded string whose open start is `plugins.`; the top holds the package `plugins` with `y.py`. The edges from `tests/test_a.py` are read.
///
/// Expected behavior:
/// - it has a possible edge by `string` on line 6 to `tests/plugins/__init__.py` and to `tests/plugins/x.py`, beneath the package that its own basedir gives, and to `plugins/__init__.py` and to `plugins/y.py`, beneath the roots' package, which a whole run may have loaded first;
/// - beside them, only its edge by `conftest` to `tests/conftest.py`.
#[test]
fn an_open_start_that_a_basedir_decides_is_read_on_the_roots_too() {
    let mut test = nothing();
    test.folded = vec![folded(None, open("plugins."), 6)];
    let says = [("tests/test_a.py", &test)];

    let edges = edges_in(&BESIDE, &nothing(), &says, "tests/test_a.py");

    let string = |to| edge(to, "string", Certainty::Possible, Loads::AtImport, 6);
    let mut expected: Vec<Owned> = vec![
        string("plugins/__init__.py"),
        string("plugins/y.py"),
        string("tests/plugins/__init__.py"),
        string("tests/plugins/x.py"),
        edge(
            "tests/conftest.py",
            "conftest",
            Certainty::Certain,
            Loads::AtImport,
            0,
        ),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
}
