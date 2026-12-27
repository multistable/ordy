// SPDX-License-Identifier: MIT OR Apache-2.0
//! A package that a test imports through its basedir, and a module under it at another hop word: each edge to the package is read by its own hop word, so that a cut takes what deleting the import does, at each point.

use graph::{Certainty, Cut, Graph, Head, Loads, Point};

use super::{affected, cut, drawn, imports_taken, named};

/// The changes asked of: `db.py`, which `kit/__init__.py` imports, `kit/__init__.py` and `kit/fakes.py`.
const CHANGES: [&str; 3] = [
    "app/core/db.py",
    "checks/kit/__init__.py",
    "checks/kit/fakes.py",
];

/// Returns, on the tree where `checks/test_cli.py` imports `kit` at import and `kit.fakes` at `second`, both through its basedir, and `kit/__init__.py` imports `app.core.db`, how many imports the cut from `checks/test_cli.py` to `to` takes; and how many tests each of [`CHANGES`] can affect up to `loaded` and up to `at-import`, without a cut and without that one.
fn told(second: Loads, to: &str) -> (u64, [[Vec<u64>; 2]; 2]) {
    let (sure, kit) = (Certainty::Certain, "checks/kit/__init__.py");
    let through = |to, loads| ("checks/test_cli.py", to, sure, loads, "basedir");
    let extra = [
        through(kit, Loads::AtImport),
        through("checks/kit/fakes.py", second),
        through(kit, second),
        (
            kit,
            "app/core/db.py",
            sure,
            Loads::AtImport,
            "import statement",
        ),
        (
            kit,
            "app/__init__.py",
            sure,
            Loads::AtImport,
            "parent package",
        ),
        (
            kit,
            "app/core/__init__.py",
            sure,
            Loads::AtImport,
            "parent package",
        ),
    ];
    let snapshot = drawn(&extra);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let asked = ("checks/test_cli.py", to);
    let points = [Point::Loaded, Point::AtImport];
    let real = points.map(|point| affected(&graph, &CHANGES, point, &Cut::of([])));
    let without = points.map(|point| affected(&graph, &CHANGES, point, &cut(&graph, asked, point)));
    let imports = imports_taken(&graph, &named(&graph, asked.0), &named(&graph, asked.1));
    (imports, [real, without])
}

/// A package that a test imports through its basedir at import, and whose module it imports through it at another hop word, is imported at the first and loaded on the way at the second: a cut takes each edge as deleting its import does, and the second figure never passes the first.
///
/// Scenario: beside the tree, `checks/test_cli.py`, whose folder holds no `__init__.py`, writes `import kit` at the top, as `from kit import Fake` writes it alike, and `import kit.fakes` inside a function, and then under `if TYPE_CHECKING:`; `kit/__init__.py` imports `app.core.db`. The cuts from `checks/test_cli.py` to `checks/kit/__init__.py` and to `checks/kit` are asked; `db.py`, `kit/__init__.py` and `kit/fakes.py` are each a change.
///
/// Expected behavior:
/// - inside a function: without a cut, the three affect 2, 1 and 1 tests as they load and 2, 1 and 0 at import; the cut to `kit/__init__.py` takes one import, keeps the first figures, since the import inside the function still loads the package, and gives 1, 0 and 0 at import; the cut to `kit` takes two, and gives 1, 0 and 0 at both;
/// - under `TYPE_CHECKING`: without a cut, 2, 1 and 0 at both; each cut takes one import and two, and gives 1, 0 and 0 at both.
#[test]
fn a_package_through_a_basedir_is_read_by_the_hop_word_of_each_of_its_edges() {
    let (one, [real, package]) = told(Loads::Later, "checks/kit/__init__.py");
    let (two, [_, kit]) = told(Loads::Later, "checks/kit");
    let (types_one, [types_real, types_package]) = told(Loads::ForTypes, "checks/kit/__init__.py");
    let (types_two, [_, types_kit]) = told(Loads::ForTypes, "checks/kit");

    let none = vec![1, 0, 0];
    assert_eq!((one, two, types_one, types_two), (1, 2, 1, 2));
    assert_eq!(real, [vec![2, 1, 1], vec![2, 1, 0]]);
    assert_eq!(package, [vec![2, 1, 1], none.clone()]);
    assert_eq!(kit, [none.clone(), none.clone()]);
    assert_eq!(types_real, [vec![2, 1, 0], vec![2, 1, 0]]);
    assert_eq!(types_package, [none.clone(), none.clone()]);
    assert_eq!(types_kit, [none.clone(), none]);
}
