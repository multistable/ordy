// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the names that extend a path, and of a module beside a package of its name that extends its path, kept as a name that several projects hold (2.37 and 2.53 of `docs/spec/graph.md`).

use crate::written::{Given, Way, module_name, read};

use super::namespace::{by_project, gives};

/// An `__init__.py` extends its path only where the codebase gives `__path__` among the names that it binds at its top level: a class whose body assigns it, and an assignment under `if TYPE_CHECKING:`, give no such name.
///
/// Scenario: three roots are given, each with a package `crate` and a module of its own in it. The codebase gives the first `__init__.py` as binding `Holder` alone, as a file does whose class body assigns `__path__`; no name for the second, as for an assignment in the body of an `if TYPE_CHECKING:`; and `__path__` for the third. `crate.one`, `crate.two` and `crate.three` are looked up with each of the three roots first.
///
/// Expected behavior:
/// - with the first root or the second first, the package is regular: it gives its own module and neither of the others;
/// - with the third first, it is a namespace package and gives all three modules.
#[test]
fn only_a_name_given_as_bound_at_the_top_level_extends_a_path() {
    let files = [
        "r1/crate/__init__.py",
        "r1/crate/one.py",
        "r2/crate/__init__.py",
        "r2/crate/two.py",
        "r3/crate/__init__.py",
        "r3/crate/three.py",
    ];
    let binds = [
        ("r1/crate/__init__.py", "Holder"),
        ("r3/crate/__init__.py", "__path__"),
    ];
    let orders = [["r1", "r2", "r3"], ["r2", "r1", "r3"], ["r3", "r1", "r2"]];
    let given = |roots: &[&str; 3]| {
        let codebase = super::namespace::given(&files, roots, &[], &binds);
        ["crate.one", "crate.two", "crate.three"].map(|name| gives(name, "", &codebase))
    };

    let [first, second, third] = orders.map(|roots| given(&roots));

    let file = |path: &str| vec![Given::File(path.to_owned())];
    let nothing = vec![Given::Nothing];
    assert_eq!(
        first,
        [file("r1/crate/one.py"), nothing.clone(), nothing.clone()]
    );
    assert_eq!(second, [nothing.clone(), file("r2/crate/two.py"), nothing]);
    assert_eq!(
        third,
        [
            file("r1/crate/one.py"),
            file("r2/crate/two.py"),
            file("r3/crate/three.py"),
        ]
    );
}

/// A module of one project beside a package of another whose `__init__.py` extends its path is kept as a name that several projects hold: each file is given to its own project's files alone, and no lookup gives the two together.
///
/// Scenario: the project `pa` holds the module `q.py`, and the project `pb` holds the package `q`, whose `__init__.py` binds `__path__`. No file imports anything.
///
/// Expected behavior:
/// - each of the two files bears the module name `q`;
/// - the reading keeps `q` with the two files, in the order of their paths, as a name that several projects hold.
#[test]
fn a_module_beside_an_extending_package_of_another_project_is_kept_as_several_projects() {
    let (plain, extending) = ("pa/q.py", "pb/q/__init__.py");
    let projects: [(&str, &[&str]); 2] = [("pa", &["pa"]), ("pb", &["pb"])];
    let codebase = by_project(
        &[plain, extending],
        &projects,
        &[],
        &[(extending, "__path__")],
    );

    let read = read(&codebase);

    let name = Some("q".to_owned());
    assert_eq!(module_name(plain, &codebase), name);
    assert_eq!(module_name(extending, &codebase), name);
    let kept: Vec<_> = read
        .borne
        .iter()
        .map(|(name, borne)| (name.as_str(), borne.way, borne.files.clone()))
        .collect();
    assert_eq!(
        kept,
        [(
            "q",
            Way::SeveralProjects,
            vec![plain.to_owned(), extending.to_owned()]
        )]
    );
}

/// Returns the edges that go from `from` in `codebase` as it is read, each as its target, whether it is certain, and its label.
fn edges_from(codebase: &crate::written::Codebase, from: &str) -> Vec<(String, bool, String)> {
    let edges = read(codebase).edges.into_iter();
    let own = edges.filter(|edge| edge.from == from);
    let told = own.map(|edge| {
        let certain = edge.certainty == crate::graph::Certainty::Certain;
        (edge.to, certain, edge.mechanism)
    });
    told.collect()
}

/// A statement is read with the projects in any order where its name passes through a namespace package of several `__init__.py` on one order that has its file's own project first, though on another such order it does not.
///
/// Scenario: the projects `a`, `b`, `c`, `e` and `z` each give their own folder as their root. `b/p/__init__.py` and `c/p/__init__.py` each extend their path; `e/p.py` is a module; and `a/p/x.py` and `z/p/x.py` each stand in a folder with no `__init__.py`. `a/u.py` holds `import p.x`. With `a` first, the name passes through the package of two `__init__.py` where `b` or `c` stands before `e`, and gives the module of `e`, in which nothing is looked up, where `e` stands before both. Through the repository's asker `CPython` 3.15.2 answered, on the 120 orders of the five roots: the `__init__.py` of whichever of `b` and `c` stands first among `b`, `c` and `e`, and then the `x.py` of whichever of `a` and `z` stands first, on 80 of them, 20 for each pair; and `[u] e/p.py ! ModuleNotFoundError p.x` on the 40 that have `e` before `b` and `c`.
///
/// Expected behavior:
/// - `a/u.py` has a possible edge to each `__init__.py` on the way, to its own project's `x.py`, to the `x.py` of `z`, which only an order that has `z` before `a` loads, and, by a parent package, to the module of `e`, which the statement loads on the way where it fails;
/// - it writes no missing import, since the statement fails on some orders alone.
#[test]
fn a_statement_is_read_in_any_order_where_its_name_passes_on_one_order_with_its_own_project_first()
{
    let files = [
        "a/p/x.py",
        "a/u.py",
        "b/p/__init__.py",
        "c/p/__init__.py",
        "e/p.py",
        "z/p/x.py",
    ];
    let binds = [
        ("b/p/__init__.py", "__path__"),
        ("c/p/__init__.py", "__path__"),
    ];
    let own =
        |folder: &'static str| -> (&'static str, Vec<&'static str>) { (folder, vec![folder]) };
    let projects = ["a", "b", "c", "e", "z"].map(own);
    let projects: Vec<(&str, &[&str])> = projects
        .iter()
        .map(|(folder, roots)| (*folder, roots.as_slice()))
        .collect();
    let imports = [(
        "a/u.py",
        crate::written::Import::module("p.x", crate::graph::Loads::AtImport),
    )];
    let codebase = by_project(&files, &projects, &imports, &binds);

    let edges = edges_from(&codebase, "a/u.py");
    let missing = read(&codebase).missing;

    let (named, parent) = (
        crate::graph::IMPORT_STATEMENT,
        crate::written::PARENT_PACKAGE,
    );
    let possible = |to: &str, label: &str| (to.to_owned(), false, label.to_owned());
    let expected = [
        possible("a/p/x.py", named),
        possible("b/p/__init__.py", parent),
        possible("c/p/__init__.py", parent),
        possible("e/p.py", parent),
        possible("z/p/x.py", named),
    ];
    assert_eq!(edges, expected);
    assert!(missing.is_empty());
}

/// An order that three projects could stand in only round a ring is no allowed order: a file that only such an order would load gets no edge.
///
/// Scenario: the project `pa` gives the roots `pa/a` and then `s`; the project `pb` gives `s` alone; the project `pc` gives `pc/c0` and then `pc/c1`; and the project `pe` its own folder. `pa/a/ns/__init__.py` extends its path; `pc/c0/ns.py` is a module; and `s/ns/x.py` and `pc/c1/ns/x.py` each stand in a folder with no `__init__.py`. `pe/use.py` holds `import ns.x`. For the `x.py` of `pc` to be loaded, `pa/a` would stand before `pc/c0`, so `pa` before `pc`, and `pc/c1` before `s`, so `pc` before whichever of `pa` and `pb` brings `s`: with `pa` bringing it, `pa` before itself; with `pb`, `pb` before `pa`, `pa` before `pc` and `pc` before `pb`. Through the repository's asker `CPython` 3.15.2 answered, on the 24 orders of the four projects, `[use] pa/a/ns/__init__.py s/ns/x.py` on the 12 that have `pa` before `pc`, and `[use] pc/c0/ns.py ! ModuleNotFoundError ns.x` on the 12 others.
///
/// Expected behavior:
/// - `pe/use.py` has a possible edge to the `__init__.py` on the way, to the `x.py` of `s` and, by a parent package, to the module of `pc`, which the statement loads on the way where it fails, and no edge to `pc/c1/ns/x.py`.
#[test]
fn an_order_that_three_projects_could_stand_in_only_round_a_ring_is_no_allowed_order() {
    let files = [
        "pa/a/ns/__init__.py",
        "pc/c0/ns.py",
        "pc/c1/ns/x.py",
        "pe/use.py",
        "s/ns/x.py",
    ];
    let projects: [(&str, &[&str]); 4] = [
        ("pa", &["pa/a", "s"]),
        ("pb", &["s"]),
        ("pc", &["pc/c0", "pc/c1"]),
        ("pe", &["pe"]),
    ];
    let imports = [(
        "pe/use.py",
        crate::written::Import::module("ns.x", crate::graph::Loads::AtImport),
    )];
    let binds = [("pa/a/ns/__init__.py", "__path__")];

    let edges = edges_from(
        &by_project(&files, &projects, &imports, &binds),
        "pe/use.py",
    );

    let (named, parent) = (
        crate::graph::IMPORT_STATEMENT,
        crate::written::PARENT_PACKAGE,
    );
    let possible = |to: &str, label: &str| (to.to_owned(), false, label.to_owned());
    let expected = [
        possible("pa/a/ns/__init__.py", parent),
        possible("pc/c0/ns.py", parent),
        possible("s/ns/x.py", named),
    ];
    assert_eq!(edges, expected);
}

/// A file's own statements give no edge on an allowed order that does not count for the file.
///
/// Scenario: the projects `pa` and `pb` each give their own folder as their root. `pa/ns/__init__.py` and `pb/ns/__init__.py` each bind `__path__`; `pa/ns/m.py` holds `import ns`, and `pb/ns/m.py` holds nothing. Two roots hold an `__init__.py` of `ns` and two projects give them, so the statement is read with the projects in any order (2.59). With `pa` first the name `ns.m` gives `pa/ns/m.py`, which is its module name; with `pb` first it gives `pb/ns/m.py`, so that order does not count for `pa/ns/m.py` (2.56). Through the repository's asker `CPython` 3.15.2 answered `[ns.m] pa/ns/__init__.py` with `pa` first; with `pb` first, where it runs the file by its path and as no module, it answered `[-] pb/ns/__init__.py`.
///
/// Expected behavior:
/// - `pa/ns/m.py` has the module name `ns.m`;
/// - its one edge is to `pa/ns/__init__.py`, for certain: the one order that counts gives it, and no edge goes to `pb/ns/__init__.py`.
#[test]
fn a_file_s_own_statements_give_no_edge_on_an_order_that_does_not_count_for_it() {
    let files = [
        "pa/ns/__init__.py",
        "pa/ns/m.py",
        "pb/ns/__init__.py",
        "pb/ns/m.py",
    ];
    let projects: [(&str, &[&str]); 2] = [("pa", &["pa"]), ("pb", &["pb"])];
    let imports = [(
        "pa/ns/m.py",
        crate::written::Import::module("ns", crate::graph::Loads::AtImport),
    )];
    let binds = [
        ("pa/ns/__init__.py", "__path__"),
        ("pb/ns/__init__.py", "__path__"),
    ];
    let codebase = by_project(&files, &projects, &imports, &binds);

    let name = module_name("pa/ns/m.py", &codebase);
    let edges = edges_from(&codebase, "pa/ns/m.py");

    assert_eq!(name.as_deref(), Some("ns.m"));
    let named = crate::graph::IMPORT_STATEMENT;
    let expected = [("pa/ns/__init__.py".to_owned(), true, named.to_owned())];
    assert_eq!(edges, expected);
}

/// A file that two prefixes of a name give is loaded on the way, for certain, where the name gives it too.
///
/// Scenario: the project `r` gives the roots `r` and `r/p`, in that order, and the projects `b` and `c` each give their own folder. `b/p/__init__.py`, `c/p/__init__.py` and `r/p/p/p/__init__.py` each bind `__path__`, `b/p/p/keep.py` and `c/p/p/keep.py` stand in folders with no `__init__.py`, and `r/u.py` holds `import p.p.p`. Two roots hold an `__init__.py` of `p` and two projects give them, so the name is read with the projects in any order (2.59): `p` gives the `__init__.py` of `b` or that of `c`, whichever of the two projects stands first, and on each order `p.p` gives `r/p/p/p/__init__.py`, under the root `r/p`, and `p.p.p` gives that same file, under the root `r`. Through the repository's asker `CPython` 3.15.2 answered `[u] b/p/__init__.py r/p/p/p/__init__.py r/p/p/p/__init__.py` on the three orders that have `b` before `c`, and the same with `c/p/__init__.py` on the three others.
///
/// Expected behavior:
/// - `r/u.py` has two certain edges to `r/p/p/p/__init__.py`: one by an import statement, for the name, and one by a parent package, for the prefix `p.p`;
/// - it has a possible edge by a parent package to each `__init__.py` of `p`.
#[test]
fn a_file_that_two_prefixes_give_is_loaded_on_the_way_where_the_name_gives_it_too() {
    let files = [
        "b/p/__init__.py",
        "b/p/p/keep.py",
        "c/p/__init__.py",
        "c/p/p/keep.py",
        "r/p/p/p/__init__.py",
        "r/u.py",
    ];
    let projects: [(&str, &[&str]); 3] = [("b", &["b"]), ("c", &["c"]), ("r", &["r", "r/p"])];
    let imports = [(
        "r/u.py",
        crate::written::Import::module("p.p.p", crate::graph::Loads::AtImport),
    )];
    let binds = [
        ("b/p/__init__.py", "__path__"),
        ("c/p/__init__.py", "__path__"),
        ("r/p/p/p/__init__.py", "__path__"),
    ];

    let edges = edges_from(&by_project(&files, &projects, &imports, &binds), "r/u.py");

    let (named, parent) = (
        crate::graph::IMPORT_STATEMENT,
        crate::written::PARENT_PACKAGE,
    );
    let edge = |to: &str, certain: bool, label: &str| (to.to_owned(), certain, label.to_owned());
    let expected = [
        edge("b/p/__init__.py", false, parent),
        edge("c/p/__init__.py", false, parent),
        edge("r/p/p/p/__init__.py", true, named),
        edge("r/p/p/p/__init__.py", true, parent),
    ];
    assert_eq!(edges, expected);
}
