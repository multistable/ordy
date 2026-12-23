// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of external packages on routes and by name (3.17 to 3.20 of `docs/spec/selector.md`).

use crate::graph::{
    Certainty, Edge, External, Followed, Graph, IMPORT_STATEMENT, Loads, Means, Point,
};
use crate::laws::{Implementation, Model};
use crate::selector::{Node, Selector, Set};

/// Returns a graph in which `top.py` imports `mid.py`, which imports
/// `httpx` inside a function, and `top.py` imports `attrs` at its top level
/// and `mypy` for types only.
fn graph() -> Graph {
    let outside = [
        ("mid.py", "httpx", Loads::Later),
        ("top.py", "attrs", Loads::AtImport),
        ("top.py", "mypy", Loads::ForTypes),
    ];
    Graph::new(
        ["mid.py", "other.py", "top.py"].map(str::to_owned).to_vec(),
        vec![Edge::new("top.py", "mid.py", Certainty::Certain)],
        Vec::new(),
    )
    .unwrap()
    .with_externals(
        outside
            .map(|(file, package, loads)| External {
                file: file.to_owned(),
                package: package.to_owned(),
                loads,
                means: Means::Statement,
            })
            .to_vec(),
    )
    .unwrap()
}

/// Returns what `selector` names on the graph, by path and by `ext:` name.
fn named(selector: &Selector) -> Vec<String> {
    match Model.set(&graph(), selector).unwrap() {
        Set::Files(nodes) => nodes
            .into_iter()
            .map(|node| match node {
                Node::File(path) => path,
                Node::External(name) => format!("ext:{name}"),
                Node::Missing(name) => format!("missing:{name}"),
            })
            .collect(),
        Set::Units(names) => panic!("a set of units: {names:?}"),
    }
}

/// Reach and dependents follow an edge into an external package by its hop word and its mechanism, and go no further from one.
///
/// Scenario: `top.py` imports `mid.py`, `attrs` at import and `mypy` for types only, and `mid.py` imports `httpx` later. The reach of `top.py` is asked with no point, up to each earlier point and of two sets of mechanisms; and the reach and the dependents of packages.
///
/// Expected behavior:
/// - with no point the reach holds both files and the three packages;
/// - up to `loaded` it lacks `mypy`, and up to `at-import` `httpx` as well;
/// - of the mechanism of an import statement it is the first, and of a parent package alone it is `top.py`;
/// - the reach of `httpx` is `httpx`, its dependents are it, `mid.py` and `top.py`, and up to `at-import` it alone;
/// - the dependents of `requests`, which no file names, hold nothing.
#[test]
fn reach_and_dependents_end_at_a_package_by_its_hop_word_and_mechanism() {
    let top = || Selector::paths(&["top.py"]);
    let following = |followed| named(&Selector::reach_following(top(), followed));
    let every = ["mid.py", "top.py", "ext:attrs", "ext:httpx", "ext:mypy"];

    assert_eq!(named(&Selector::reach(top())), every);
    assert_eq!(
        following(Followed::up_to(Point::Loaded)),
        ["mid.py", "top.py", "ext:attrs", "ext:httpx"]
    );
    assert_eq!(
        following(Followed::up_to(Point::AtImport)),
        ["mid.py", "top.py", "ext:attrs"]
    );
    assert_eq!(
        following(Followed::naming(Point::Mentioned, &[IMPORT_STATEMENT])),
        every
    );
    assert_eq!(
        following(Followed::naming(Point::Mentioned, &["parent package"])),
        ["top.py"]
    );
    let httpx = || Selector::external("httpx");
    assert_eq!(named(&Selector::reach(httpx())), ["ext:httpx"]);
    assert_eq!(
        named(&Selector::dependents(httpx())),
        ["mid.py", "top.py", "ext:httpx"]
    );
    assert_eq!(
        named(&Selector::dependents_following(
            httpx(),
            Followed::up_to(Point::AtImport)
        )),
        ["ext:httpx"]
    );
    assert_eq!(
        named(&Selector::dependents(Selector::external("requests"))),
        Vec::<String>::new()
    );
}

/// Imports name the packages that a set's statements name, and importers the files that name a package, by one hop and up to a point.
///
/// Scenario: on the same graph, the imports of `top.py` and of `mid.py`, and the importers of `attrs` and of `httpx`, are asked with no point, and those of `top.py` and of `httpx` up to `at-import` as well; and the imports of a package.
///
/// Expected behavior:
/// - `top.py` imports `mid.py`, `attrs` and `mypy`, and not `httpx`; `mid.py` imports `httpx`;
/// - `attrs` is imported by `top.py`, and `httpx` by `mid.py` alone;
/// - up to `at-import`, `top.py` imports `mid.py` and `attrs`, and nothing imports `httpx`;
/// - `httpx` imports nothing.
#[test]
fn imports_name_packages_and_importers_the_files_that_name_one() {
    let top = || Selector::paths(&["top.py"]);
    let mid = || Selector::paths(&["mid.py"]);
    let httpx = || Selector::external("httpx");

    assert_eq!(
        named(&Selector::imports(top())),
        ["mid.py", "ext:attrs", "ext:mypy"]
    );
    assert_eq!(named(&Selector::imports(mid())), ["ext:httpx"]);
    assert_eq!(
        named(&Selector::importers(Selector::external("attrs"))),
        ["top.py"]
    );
    assert_eq!(named(&Selector::importers(httpx())), ["mid.py"]);
    assert_eq!(
        named(&Selector::imports_up_to(top(), Point::AtImport)),
        ["mid.py", "ext:attrs"]
    );
    assert_eq!(
        named(&Selector::importers_up_to(httpx(), Point::AtImport)),
        Vec::<String>::new()
    );
    assert_eq!(named(&Selector::imports(httpx())), Vec::<String>::new());
}

/// An edge into an external package is certain: it is followed at a negative place too.
///
/// Scenario: the reach of `top.py` and its imports are each taken away from the packages `attrs` and `mypy`, the second part of a difference being read on the certain graph.
///
/// Expected behavior:
/// - nothing of the two packages is left of either difference.
#[test]
fn an_edge_into_a_package_is_followed_on_the_certain_graph() {
    let both = || Selector::union(Selector::external("attrs"), Selector::external("mypy"));
    let top = || Selector::paths(&["top.py"]);

    assert_eq!(named(&both()), ["ext:attrs", "ext:mypy"]);
    assert_eq!(
        named(&Selector::difference(both(), Selector::reach(top()))),
        Vec::<String>::new()
    );
    assert_eq!(
        named(&Selector::difference(both(), Selector::imports(top()))),
        Vec::<String>::new()
    );
}
