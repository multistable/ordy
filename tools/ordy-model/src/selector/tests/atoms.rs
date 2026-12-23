// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a path that names a folder, a glob, a unit given by a glob, and an external package (1.2, 1.3 and 1.8 to 1.15 of `docs/spec/selector.md`).

use crate::graph::{External, Graph, Kind, Loads, Malformed, Means, Unit};
use crate::laws::{Implementation, Model};
use crate::selector::{Node, Selector, Set};

/// Returns a graph of folders, with units and external packages.
fn graph() -> Graph {
    let files = [
        "a.py",
        "shop/a.py",
        "shop/cart/b.py",
        "shop/cart/test_b.py",
        "shopping.py",
        "test_a.py",
        "x[1].py",
    ];
    let outside = [
        ("a.py", "google"),
        ("a.py", "google.cloud"),
        ("a.py", "google.cloud.storage"),
        ("shop/a.py", "googleapis"),
    ];
    Graph::new(
        files.map(str::to_owned).to_vec(),
        Vec::new(),
        vec![
            Unit::new("src/vendors/post", &["shop/a.py"]),
            Unit::new("src/vendors/post/next", &["shop/cart/b.py"]),
            Unit::new("src/vendors", &["a.py"]),
        ],
    )
    .unwrap()
    .with_externals(
        outside
            .map(|(file, package)| External {
                file: file.to_owned(),
                package: package.to_owned(),
                loads: Loads::AtImport,
                means: Means::Statement,
            })
            .to_vec(),
    )
    .unwrap()
}

/// Returns what `selector` names, each by its path or name.
fn named(selector: &Selector) -> Vec<String> {
    match Model.set(&graph(), selector).unwrap() {
        Set::Files(nodes) => nodes
            .into_iter()
            .map(|node| match node {
                Node::File(path) | Node::External(path) | Node::Missing(path) => path,
            })
            .collect(),
        Set::Units(names) => names.into_iter().collect(),
    }
}

/// A path names the file at it and every file under it, by whole parts.
///
/// Scenario: on a graph of files at the top, under `shop` and under `shop/cart`, the paths `shop`, `shop/cart`, `a.py`, `shopping`, the top's own, and one that no file has are asked.
///
/// Expected behavior:
/// - `shop` names the three files under it and not `shopping.py`, and `shop/cart` its two;
/// - `a.py` names that file alone, and neither `shopping` nor `sh` names any;
/// - the top names all seven files.
#[test]
fn a_path_names_its_file_and_each_file_under_it_by_whole_parts() {
    let of = |path: &str| named(&Selector::paths(&[path]));

    assert_eq!(
        of("shop"),
        ["shop/a.py", "shop/cart/b.py", "shop/cart/test_b.py"]
    );
    assert_eq!(of("shop/cart"), ["shop/cart/b.py", "shop/cart/test_b.py"]);
    assert_eq!(of("a.py"), ["a.py"]);
    assert_eq!(of("shopping"), Vec::<String>::new());
    assert_eq!(of("sh"), Vec::<String>::new());
    assert_eq!(of("").len(), 7);
}

/// A path that is a file's and begins another's names both.
///
/// Scenario: a graph holds the files `a` and `a/b.py`, and the path `a` is asked.
///
/// Expected behavior:
/// - the set holds both files.
#[test]
fn a_path_that_is_a_file_s_and_a_folder_s_names_both() {
    let both = Graph::new(
        vec!["a".to_owned(), "a/b.py".to_owned()],
        Vec::new(),
        Vec::new(),
    )
    .unwrap();

    let set = Model.select(&both, &Selector::paths(&["a"])).unwrap();

    assert_eq!(set.into_iter().collect::<Vec<_>>(), ["a", "a/b.py"]);
}

/// A `*` stands for any run of characters of one part, and a part `**` for any number of whole parts.
///
/// Scenario: on the graph of files at the top, under `shop` and under `shop/cart`, globs are asked: `*` at a part's end, at its start, alone, in its middle for no character and twice; `**` at the start, in the middle, at the end and alone; and `**` beside a letter, where it is no whole part.
///
/// Expected behavior:
/// - `*.py` names the four files at the top, and `shop/*` every file under `shop`;
/// - `sh*/a.py`, `s*hop/a.py` and `*h*/a.py` each name `shop/a.py` alone, and `shop*a.py` names nothing, since `*` stands for no `/`;
/// - `**/test_*.py` names the two tests, the one at the top among them, and `shop/**/b.py` `shop/cart/b.py`;
/// - `shop/**/a.py` names `shop/a.py`, `**` standing for no part, and `shop/**` and `**` every file under `shop` and of the graph;
/// - `s**/a.py` names `shop/a.py`, and `s**b.py` nothing.
#[test]
fn a_star_stands_for_a_run_of_one_part_and_two_for_whole_parts() {
    let of = |path: &str| named(&Selector::paths(&[path]));
    let shop = ["shop/a.py", "shop/cart/b.py", "shop/cart/test_b.py"];

    assert_eq!(of("*.py"), ["a.py", "shopping.py", "test_a.py", "x[1].py"]);
    assert_eq!(of("shop/*"), shop);
    assert_eq!(of("sh*/a.py"), ["shop/a.py"]);
    assert_eq!(of("s*hop/a.py"), ["shop/a.py"]);
    assert_eq!(of("*h*/a.py"), ["shop/a.py"]);
    assert_eq!(of("shop*a.py"), Vec::<String>::new());
    assert_eq!(of("**/test_*.py"), ["shop/cart/test_b.py", "test_a.py"]);
    assert_eq!(of("shop/**/b.py"), ["shop/cart/b.py"]);
    assert_eq!(of("shop/**/a.py"), ["shop/a.py"]);
    assert_eq!(of("shop/**"), shop);
    assert_eq!(of("**").len(), 7);
    assert_eq!(of("s**/a.py"), ["shop/a.py"]);
    assert_eq!(of("s**b.py"), Vec::<String>::new());
}

/// No character of a path but `*` and `/` stands for anything but itself.
///
/// Scenario: on a graph that holds `x[1].py` and no `x1.py`, the paths `x[1].py`, `?.py`, `{a,b}.py` and `\\a.py` are asked.
///
/// Expected behavior:
/// - the first names its file, and each of the others names none.
#[test]
fn no_other_character_of_a_path_is_special() {
    let of = |path: &str| named(&Selector::paths(&[path]));

    assert_eq!(of("x[1].py"), ["x[1].py"]);
    for path in ["?.py", "{a,b}.py", "\\a.py"] {
        assert_eq!(of(path), Vec::<String>::new(), "{path}");
    }
}

/// A unit's name names that unit alone, and a glob each unit whose whole name it stands for.
///
/// Scenario: a graph has the units `src/vendors`, `src/vendors/post` and `src/vendors/post/next`; the first name, a glob over one part, one over every part and a name that no unit has are asked.
///
/// Expected behavior:
/// - `src/vendors` names its unit alone, though two other units' names begin with it;
/// - `src/vendors/*` names `src/vendors/post` alone, and `src/**` all three;
/// - `src` names none;
/// - the first set's files are its unit's, and the kind of one of them names no other.
#[test]
fn a_unit_s_name_names_it_alone_and_a_glob_each_whole_name() {
    let of = |name: &str| named(&Selector::unit(name));

    assert_eq!(of("src/vendors"), ["src/vendors"]);
    assert_eq!(of("src/vendors/*"), ["src/vendors/post"]);
    assert_eq!(
        of("src/**"),
        ["src/vendors", "src/vendors/post", "src/vendors/post/next"]
    );
    assert_eq!(of("src"), Vec::<String>::new());
    assert_eq!(
        Model
            .select(&graph(), &Selector::unit("src/vendors"))
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>(),
        ["a.py"]
    );
}

/// An external package names itself and each package under it, by whole parts, and no other atom names one.
///
/// Scenario: files of a graph have edges into `google`, `google.cloud`, `google.cloud.storage` and `googleapis`; packages are asked by name, and so are every path, every unit and each kind.
///
/// Expected behavior:
/// - `google` names the three of its parts and not `googleapis`, and `google.cloud` two;
/// - `googleapis` names itself, and `cloud` and `requests` nothing;
/// - the path `**` names the seven files, the glob `**` over units the three units, and each kind no package: the source files are the seven, and there is no test file.
#[test]
fn an_external_package_names_itself_and_each_under_it_and_no_other_atom_names_one() {
    let of = |name: &str| named(&Selector::external(name));

    assert_eq!(
        of("google"),
        ["google", "google.cloud", "google.cloud.storage"]
    );
    assert_eq!(of("google.cloud"), ["google.cloud", "google.cloud.storage"]);
    assert_eq!(of("googleapis"), ["googleapis"]);
    assert_eq!(of("cloud"), Vec::<String>::new());
    assert_eq!(of("requests"), Vec::<String>::new());
    assert_eq!(named(&Selector::paths(&["**"])).len(), 7);
    assert_eq!(named(&Selector::unit("**")).len(), 3);
    assert_eq!(named(&Selector::kind(Kind::Source)).len(), 7);
    assert_eq!(named(&Selector::kind(Kind::Test)), Vec::<String>::new());
}

/// An edge into an external package from a path that is no file makes no graph.
///
/// Scenario: a graph of one file is given an edge into `httpx` from a path that it lacks.
///
/// Expected behavior:
/// - it is malformed, by that path.
#[test]
fn an_edge_into_a_package_from_no_file_makes_no_graph() {
    let alone = Graph::new(vec!["a.py".to_owned()], Vec::new(), Vec::new()).unwrap();

    let refused = alone.with_externals(vec![External {
        file: "b.py".to_owned(),
        package: "httpx".to_owned(),
        loads: Loads::AtImport,
        means: Means::Statement,
    }]);

    assert_eq!(refused, Err(Malformed::External("b.py".to_owned())));
}
