// SPDX-License-Identifier: MIT OR Apache-2.0
//! How many imports a cut takes, on the tree of the cut's tests: the pairs that an import statement joins, and those that a certain edge by another mechanism joins, but none that a possible string alone joins.

use graph::{Certainty, Cut, Graph, Head, Loads, Point};

use super::{affected, drawn, imports_taken, named, taken};

/// The imports that a cut takes are the pairs of files that an import statement joins, of any hop word and certainty, each once, and neither a possible edge by another mechanism nor one to a package loaded on the way.
///
/// Scenario: beside the tree, `test_forms.py` imports `app.core.db` for types alone and may load it by a string, and `test_views.py` imports `app.core.db` again inside a function. `--cut tests --to app/core` and `--cut app/web/forms.py --to app` are counted.
///
/// Expected behavior:
/// - the first takes three: `db.py` and `cache.py` from `test_views.py`, each once, and `db.py` from `test_forms.py`;
/// - the second takes none, since `forms.py` imports nothing, and its cut follows every edge that the graph does.
#[test]
fn the_imports_taken_are_the_pairs_that_a_statement_joins() {
    let extra = [
        (
            "tests/web/test_forms.py",
            "app/core/db.py",
            Certainty::Certain,
            Loads::ForTypes,
            "import statement",
        ),
        (
            "tests/web/test_forms.py",
            "app/core/db.py",
            Certainty::Possible,
            Loads::AtImport,
            "string",
        ),
        (
            "tests/test_views.py",
            "app/core/db.py",
            Certainty::Certain,
            Loads::Later,
            "import statement",
        ),
    ];
    let kept = drawn(&extra);
    let graph: Graph<'_, Head> = Graph::of(&kept);
    let (tests, core) = (named(&graph, "tests"), named(&graph, "app/core"));
    let (forms, app) = (named(&graph, "app/web/forms.py"), named(&graph, "app"));
    let nothing = taken(&graph, &forms, &app, Point::Mentioned);

    assert_eq!(imports_taken(&graph, &tests, &core), 3);
    assert_eq!(imports_taken(&graph, &forms, &app), 0);
    assert!(nothing.is_empty());
}

/// A pair that a certain edge by another mechanism joins is an import that a cut takes, and moves the figures; one that a possible string alone joins is none, and moves nothing: so a cut takes no import exactly where neither count can move.
///
/// Scenario: beside the tree, `test_forms.py` loads `app.core.db` by a certain declaration at import; in a second tree, by a possible string alone. On each, `--cut tests/web --to app/core/db.py` is counted, and each of five files of `app`, `db.py` first, is a change, up to `loaded` and up to `at-import`.
///
/// Expected behavior:
/// - on the first, the cut takes one import, and a change of `db.py` can affect two tests without the cut and one with it, at each point;
/// - on the second, it takes none, and each change counts as many tests with the cut as without it, at each point.
#[test]
fn a_certain_declaration_is_an_import_taken_and_a_possible_string_is_none() {
    let changes = [
        "app/core/db.py",
        "app/core/cache.py",
        "app/web/views.py",
        "app/web/forms.py",
        "app/api/routes.py",
    ];
    let told = |certainty: Certainty, mechanism: &str| {
        let snapshot = drawn(&[(
            "tests/web/test_forms.py",
            "app/core/db.py",
            certainty,
            Loads::AtImport,
            mechanism,
        )]);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let (web, db) = (named(&graph, "tests/web"), named(&graph, "app/core/db.py"));
        let counts = [Point::Loaded, Point::AtImport].map(|point| {
            let cut = taken(&graph, &web, &db, point);
            let real = affected(&graph, &changes, point, &Cut::of([]));
            (real, affected(&graph, &changes, point, &cut))
        });
        (imports_taken(&graph, &web, &db), counts)
    };

    let (declared, by_declaration) = told(Certainty::Certain, "declared");
    let (strings, by_string) = told(Certainty::Possible, "string");

    assert_eq!(declared, 1);
    for (real, assumed) in &by_declaration {
        assert_eq!((real[0], assumed[0]), (2, 1));
    }
    assert_eq!(strings, 0);
    for (real, assumed) in &by_string {
        assert_eq!(real, assumed);
    }
}
