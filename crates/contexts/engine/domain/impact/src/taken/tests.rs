// SPDX-License-Identifier: MIT OR Apache-2.0
//! A cut by hand, on one small tree whose edges are written as linking gives them: an import taken with the packages that only it loaded, at each point; an import kept between two files of both sets; what pytest loads by where a file stands, kept; which edges keep a package; and how many imports a cut takes.

use graph::{
    Builder, Certainty, Cut, Followed, Graph, Head, Kind, Loads, Node, Point, Set, Snapshot,
};

use super::{imports_taken, taken};
use crate::typical::Changes;

/// An edge of the tree beside those of [`drawn`]: its two files, its certainty, its hop word and its mechanism.
type Extra<'e> = (&'e str, &'e str, Certainty, Loads, &'e str);

/// The import statements of the tree, each as its file, the module's file that it names and its hop word, and the packages that linking loads on the way.
const STATEMENTS: [(&str, &str, Loads, &[&str]); 8] = [
    (
        "app/web/views.py",
        "app/web/forms.py",
        Loads::AtImport,
        &["app/__init__.py", "app/web/__init__.py"],
    ),
    (
        "app/api/routes.py",
        "app/api/schemas.py",
        Loads::AtImport,
        &["app/__init__.py", "app/api/__init__.py"],
    ),
    (
        "app/api/routes.py",
        "app/core/cache.py",
        Loads::AtImport,
        &["app/__init__.py", "app/core/__init__.py"],
    ),
    (
        "tests/conftest.py",
        "app/web/forms.py",
        Loads::AtImport,
        &["app/__init__.py", "app/web/__init__.py"],
    ),
    (
        "tests/test_views.py",
        "app/web/views.py",
        Loads::AtImport,
        &["app/__init__.py", "app/web/__init__.py"],
    ),
    (
        "tests/test_views.py",
        "app/core/db.py",
        Loads::AtImport,
        &["app/__init__.py", "app/core/__init__.py"],
    ),
    (
        "tests/test_views.py",
        "app/core/cache.py",
        Loads::Later,
        &["app/__init__.py", "app/core/__init__.py"],
    ),
    (
        "tests/web/test_forms.py",
        "app/web/forms.py",
        Loads::AtImport,
        &["app/__init__.py", "app/web/__init__.py"],
    ),
];

/// pytest's loading in the tree: each test module's edge to its conftest, and each edge to a package that pytest imports on the way to a test module or a conftest.
const PYTEST: [(&str, &str, &str); 6] = [
    ("tests/test_views.py", "tests/conftest.py", "conftest"),
    ("tests/web/test_forms.py", "tests/conftest.py", "conftest"),
    ("tests/test_views.py", "tests/__init__.py", "parent package"),
    ("tests/conftest.py", "tests/__init__.py", "parent package"),
    (
        "tests/web/test_forms.py",
        "tests/__init__.py",
        "parent package",
    ),
    (
        "tests/web/test_forms.py",
        "tests/web/__init__.py",
        "parent package",
    ),
];

/// Returns the graph of the tree, with `extra`: `app`, with `core` (`db.py`, `cache.py`), `web` (`views.py`, which imports `forms.py`) and `api` (`routes.py`, which imports `schemas.py` and `app.core.cache`); and `tests`, whose conftest imports `app.web.forms`, whose `test_views.py` imports `app.web.views` and `app.core.db` and, inside a function, `app.core.cache`, and whose `web/test_forms.py` imports `app.web.forms`, every package with its `__init__.py`. Beside them stand the package `gen` and the folder `checks`, with no `__init__.py`, which holds `test_cli.py`, `helpers.py` and the package `kit` with `fakes.py`; none of them has an edge but by `extra`.
fn drawn(extra: &[Extra<'_>]) -> Snapshot {
    let mut builder = Builder::default();
    let sources = [
        "app/__init__.py",
        "app/core/__init__.py",
        "app/core/db.py",
        "app/core/cache.py",
        "app/web/__init__.py",
        "app/web/views.py",
        "app/web/forms.py",
        "app/api/__init__.py",
        "app/api/routes.py",
        "app/api/schemas.py",
        "gen/__init__.py",
        "checks/helpers.py",
        "checks/kit/__init__.py",
        "checks/kit/fakes.py",
    ];
    for path in sources {
        builder.file(path, Kind::Source);
    }
    let tests = [
        "tests/__init__.py",
        "tests/conftest.py",
        "tests/test_views.py",
        "tests/web/__init__.py",
        "tests/web/test_forms.py",
        "checks/test_cli.py",
    ];
    for path in tests {
        builder.file(path, Kind::Test);
    }
    let sure = Certainty::Certain;
    for (from, to, loads, packages) in STATEMENTS {
        builder.edge(from, to, sure, loads, "import statement", None);
        for package in packages {
            builder.edge(from, package, sure, loads, "parent package", None);
        }
    }
    for (from, to, mechanism) in PYTEST {
        builder.edge(from, to, sure, Loads::AtImport, mechanism, None);
    }
    for (from, to, certainty, loads, mechanism) in extra {
        builder.edge(from, to, *certainty, *loads, mechanism, None);
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the set of `graph`'s files that `name` names, as a selector's path does: the file at it, each file under its folder, or every file for `.`.
fn named(graph: &Graph<'_, Head>, name: &str) -> Set<Head> {
    let under = format!("{name}/");
    let files = graph.files().filter(|file| {
        let path = graph.path(*file).unwrap();
        name == "." || path == name || path.starts_with(&under)
    });
    Set::of_files(files.collect::<Vec<_>>(), [])
}

/// Returns the cut of `graph` up to `point` that `--cut from --to to` asks for.
fn cut(graph: &Graph<'_, Head>, (from, to): (&str, &str), point: Point) -> Cut<Head> {
    taken(graph, &named(graph, from), &named(graph, to), point)
}

/// Returns the files that the certain graph followed up to `point`, without `cut`, takes `file` to by one edge, by their paths.
fn followed(graph: &Graph<'_, Head>, cut: &Cut<Head>, point: Point, file: &str) -> Vec<String> {
    let view = graph
        .view(Certainty::Certain, &Followed::up_to(point))
        .without(cut);
    let mut paths: Vec<String> = view
        .edges_from(graph.file(file).unwrap())
        .map(|edge| graph.path(edge.to).unwrap().to_owned())
        .collect();
    paths.sort_unstable();
    paths.dedup();
    paths
}

/// Returns, for each of `changes`, each of one file, how many test modules it can affect on the certain graph up to `point` without `cut`.
fn affected(graph: &Graph<'_, Head>, changes: &[&str], point: Point, cut: &Cut<Head>) -> Vec<u64> {
    let mut read = Changes::new(graph);
    for path in changes {
        let _ = read.read(&[(*path).to_owned()]);
    }
    read.affected((Certainty::Certain, point), cut)
}

/// An import that a cut takes takes with it the edge to each package that the file then no longer loads up to the point, and no other: one cut for each count.
///
/// Scenario: `--cut tests --to app/core/db.py`, which takes the import of `db.py` by `test_views.py`. That import alone loaded `app/core/__init__.py` as the test loads; the import of `app.core.cache` inside a function loads it later; the import of `app.web.views` loads `app/__init__.py` too. The changes of `db.py`, of `app/core/__init__.py` and of `cache.py` are counted, and the engine's own cut of the one import beside it.
///
/// Expected behavior:
/// - up to `loaded`, `test_views.py` loses `db.py` alone, since the later import keeps `app.core` loaded; up to `at-import`, it loses `db.py` and `app/core/__init__.py`; it keeps `app/__init__.py`, `tests/__init__.py` and its conftest at both;
/// - the three changes, which could each affect the test (`1`, `1`, `1`) and `1`, `1`, `0` of them as soon as it loads, can affect it `0`, `1`, `1` times and `0`, `0`, `0` times; the engine's own cut leaves `1` for `app/core/__init__.py` as soon as it loads;
/// - the cut takes one import.
#[test]
fn an_import_takes_the_packages_that_only_it_loaded_at_each_point() {
    let kept = drawn(&[]);
    let graph: Graph<'_, Head> = Graph::of(&kept);
    let asked = ("tests", "app/core/db.py");
    let (loaded, at_import) = (
        cut(&graph, asked, Point::Loaded),
        cut(&graph, asked, Point::AtImport),
    );
    let changes = [
        "app/core/db.py",
        "app/core/__init__.py",
        "app/core/cache.py",
    ];
    let none = Cut::of([]);
    let own = Cut::of([(
        graph.file("tests/test_views.py").unwrap(),
        Node::File(graph.file("app/core/db.py").unwrap()),
    )]);

    let test = "tests/test_views.py";
    assert_eq!(
        followed(&graph, &loaded, Point::Loaded, test),
        [
            "app/__init__.py",
            "app/core/__init__.py",
            "app/core/cache.py",
            "app/web/__init__.py",
            "app/web/views.py",
            "tests/__init__.py",
            "tests/conftest.py",
        ]
    );
    assert_eq!(
        followed(&graph, &at_import, Point::AtImport, test),
        [
            "app/__init__.py",
            "app/web/__init__.py",
            "app/web/views.py",
            "tests/__init__.py",
            "tests/conftest.py"
        ]
    );
    assert_eq!(affected(&graph, &changes, Point::Loaded, &none), [1, 1, 1]);
    assert_eq!(
        affected(&graph, &changes, Point::AtImport, &none),
        [1, 1, 0]
    );
    assert_eq!(
        affected(&graph, &changes, Point::Loaded, &loaded),
        [0, 1, 1]
    );
    assert_eq!(
        affected(&graph, &changes, Point::AtImport, &at_import),
        [0, 0, 0]
    );
    assert_eq!(affected(&graph, &changes, Point::AtImport, &own), [0, 1, 0]);
    assert_eq!(
        imports_taken(&graph, &named(&graph, asked.0), &named(&graph, asked.1)),
        1
    );
}

/// An import between two files that each stand in both sets stays, and so does the edge to a package that a kept import still loads, whichever set the package stands in.
///
/// Scenario: `--cut app/api --to .`: `routes.py` imports `schemas.py`, which both sets hold, and `app.core.cache`, which the second alone holds.
///
/// Expected behavior:
/// - at both points, `routes.py` loses `cache.py` and `app/core/__init__.py`, and keeps `schemas.py`, `app/api/__init__.py` and `app/__init__.py`, which the second set holds too;
/// - the cut takes one import.
#[test]
fn an_import_between_two_files_of_both_sets_stays() {
    let kept = drawn(&[]);
    let graph: Graph<'_, Head> = Graph::of(&kept);
    let asked = ("app/api", ".");

    for point in [Point::Loaded, Point::AtImport] {
        let cut = cut(&graph, asked, point);
        assert_eq!(
            followed(&graph, &cut, point, "app/api/routes.py"),
            [
                "app/__init__.py",
                "app/api/__init__.py",
                "app/api/schemas.py"
            ],
            "{point:?}"
        );
    }
    assert_eq!(
        imports_taken(&graph, &named(&graph, asked.0), &named(&graph, asked.1)),
        1
    );
}

/// What pytest loads by where a file stands stays, though the second set holds it: a test module's conftest, and each package whose folder holds the file, also where an import that the cut takes loaded it on the way.
///
/// Scenario: `--cut tests/web/test_forms.py --to .`: the test imports `app.web.forms`, which its conftest imports too, and, beside the tree, `tests.conftest`, on the way to which it loads `tests/__init__.py`. The changes of `forms.py` and of `app/web/__init__.py` are counted.
///
/// Expected behavior:
/// - the test loses `forms.py`, `app/web/__init__.py` and `app/__init__.py`, and keeps its conftest, `tests/__init__.py` and `tests/web/__init__.py`;
/// - each change can affect both tests before and after: the conftest still loads `forms.py`;
/// - the cut takes two imports.
#[test]
fn what_pytest_loads_by_where_a_file_stands_stays() {
    let extra = [(
        "tests/web/test_forms.py",
        "tests/conftest.py",
        Certainty::Certain,
        Loads::AtImport,
        "import statement",
    )];
    let kept = drawn(&extra);
    let graph: Graph<'_, Head> = Graph::of(&kept);
    let asked = ("tests/web/test_forms.py", ".");
    let cut = cut(&graph, asked, Point::Loaded);
    let changes = ["app/web/forms.py", "app/web/__init__.py"];

    assert_eq!(
        followed(&graph, &cut, Point::Loaded, "tests/web/test_forms.py"),
        [
            "tests/__init__.py",
            "tests/conftest.py",
            "tests/web/__init__.py"
        ]
    );
    assert_eq!(
        affected(&graph, &changes, Point::Loaded, &Cut::of([])),
        [2, 2]
    );
    assert_eq!(affected(&graph, &changes, Point::Loaded, &cut), [2, 2]);
    assert_eq!(
        imports_taken(&graph, &named(&graph, asked.0), &named(&graph, asked.1)),
        2
    );
}

/// A package stays where the file keeps an import statement's edge to a file under its folder up to the point, possible as much as certain, and a string keeps none: by a string, linking loads a package on the way possibly alone.
///
/// Scenario: beside the tree, `test_views.py` may load `app.core.cache` at import, by a string on one graph and by an import statement on another, as `from app.core import cache` may where `app/core/__init__.py` makes the name. `--cut tests --to app/core/db.py` is asked up to `at-import`.
///
/// Expected behavior:
/// - by the string, `test_views.py` loses `db.py` and `app/core/__init__.py`;
/// - by the statement, it loses `db.py` alone, and keeps `app/core/__init__.py`, which the statement still loads for certain as the test loads.
#[test]
fn a_possible_import_keeps_a_package_and_a_string_keeps_none() {
    let by = |mechanism| {
        let extra = [(
            "tests/test_views.py",
            "app/core/cache.py",
            Certainty::Possible,
            Loads::AtImport,
            mechanism,
        )];
        let kept = drawn(&extra);
        let graph: Graph<'_, Head> = Graph::of(&kept);
        let cut = cut(&graph, ("tests", "app/core/db.py"), Point::AtImport);
        followed(&graph, &cut, Point::AtImport, "tests/test_views.py")
    };
    let others = [
        "app/web/__init__.py",
        "app/web/views.py",
        "tests/__init__.py",
        "tests/conftest.py",
    ];

    assert_eq!(by("string"), [&["app/__init__.py"][..], &others].concat());
    assert_eq!(
        by("import statement"),
        [&["app/__init__.py", "app/core/__init__.py"][..], &others].concat()
    );
}

/// A package that only a missing import loads stays: no import that the cut takes named a file under its folder.
///
/// Scenario: beside the tree, `test_views.py` imports `gen.missing`, which names no file, so that linking loads `gen/__init__.py` on the way alone. `--cut tests --to app/core/db.py` is asked up to `at-import`.
///
/// Expected behavior:
/// - `test_views.py` loses `db.py` and `app/core/__init__.py`, and keeps `gen/__init__.py`.
#[test]
fn a_package_that_only_a_missing_import_loads_stays() {
    let extra = [(
        "tests/test_views.py",
        "gen/__init__.py",
        Certainty::Certain,
        Loads::AtImport,
        "parent package",
    )];
    let kept = drawn(&extra);
    let graph: Graph<'_, Head> = Graph::of(&kept);
    let cut = cut(&graph, ("tests", "app/core/db.py"), Point::AtImport);

    assert_eq!(
        followed(&graph, &cut, Point::AtImport, "tests/test_views.py"),
        [
            "app/__init__.py",
            "app/web/__init__.py",
            "app/web/views.py",
            "gen/__init__.py",
            "tests/__init__.py",
            "tests/conftest.py",
        ]
    );
}

/// An import that a test's statement reads through its basedir is an import the cut takes, and the package that it loads on the way, which linking gives through the basedir too, goes with it where nothing kept names a file under it.
///
/// Scenario: beside the tree, `checks/test_cli.py`, whose folder holds no `__init__.py`, writes `from helpers import make` and `from kit.fakes import Fake`, which its basedir `checks` gives: an edge through it to `helpers.py`, to `kit/fakes.py`, and to `kit/__init__.py` on the way. Cuts from `checks` to `checks/kit`, to `checks/kit/fakes.py` and to `checks/kit/__init__.py`, and from `checks/test_cli.py` to `checks/helpers.py`, are asked up to `loaded`.
///
/// Expected behavior:
/// - each of the first two takes `fakes.py` and `kit/__init__.py` and one import, and keeps `helpers.py`;
/// - the third takes nothing: no statement names `kit/__init__.py`;
/// - the fourth takes one import.
#[test]
fn an_import_through_a_basedir_is_taken_with_its_package() {
    let through = |to| {
        let edge = (
            "checks/test_cli.py",
            to,
            Certainty::Certain,
            Loads::AtImport,
        );
        (edge.0, edge.1, edge.2, edge.3, "basedir")
    };
    let extra = [
        through("checks/helpers.py"),
        through("checks/kit/fakes.py"),
        through("checks/kit/__init__.py"),
    ];
    let kept = drawn(&extra);
    let graph: Graph<'_, Head> = Graph::of(&kept);
    let imports = |(from, to)| imports_taken(&graph, &named(&graph, from), &named(&graph, to));

    for to in ["checks/kit", "checks/kit/fakes.py"] {
        let cut = cut(&graph, ("checks", to), Point::Loaded);
        let followed = followed(&graph, &cut, Point::Loaded, "checks/test_cli.py");
        assert_eq!(followed, ["checks/helpers.py"], "{to}");
        assert_eq!(imports(("checks", to)), 1, "{to}");
    }
    let package = ("checks", "checks/kit/__init__.py");
    assert!(cut(&graph, package, Point::Loaded).is_empty());
    assert_eq!(imports(package), 0);
    assert_eq!(imports(("checks/test_cli.py", "checks/helpers.py")), 1);
}

/// The imports that a cut takes are the pairs of files that an import statement joins, of any hop word and certainty, each once, and neither an edge by another mechanism nor one to a package loaded on the way.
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
