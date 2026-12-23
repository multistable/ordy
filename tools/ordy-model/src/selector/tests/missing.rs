// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of missing names: what a file writes, and what `missing:` names, alone and under the operators (1.16, 1.17, 7.4, 8.12 and 8.19 of `docs/spec/selector.md`).

use crate::graph::{Certainty, Declared, Graph, Loads, Missing};
use crate::laws::{Implementation, Model};
use crate::selector::{Node, Selector, Set, Why, canonical, read};

/// How a drawn missing import fails: written, caught, looked up in a
/// module, installed by a file on its way, or declared an extension module.
#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    Written,
    Caught,
    LookedUp,
    Installed,
    Declared,
}

/// Returns the missing import of `name` from `file`, at import, failing as
/// `how` says.
fn import(file: &str, name: &str, how: How) -> Missing {
    Missing {
        file: file.to_owned(),
        name: name.to_owned(),
        loads: Loads::AtImport,
        caught: how == How::Caught,
        in_a_module: how == How::LookedUp,
        installed: how == How::Installed,
        declared: if how == How::Declared {
            Declared::ExtensionModule
        } else {
            Declared::Nothing
        },
        certainty: Certainty::Certain,
    }
}

/// Returns a graph whose files with a module name write `gone`, `gone.deep`,
/// `goner` and `.up`, and fail to write `gone.sub` five ways: caught, looked
/// up in a module, installed by a file on its way, declared an extension
/// module, and from `script.py`, which has no module name.
fn graph() -> Graph {
    let files = ["a.py", "b.py", "c.py", "d.py", "e.py", "script.py"];
    Graph::new(files.map(str::to_owned).to_vec(), Vec::new(), Vec::new())
        .and_then(|graph| {
            graph.with_missing(
                vec![
                    import("a.py", "gone", How::Written),
                    import("a.py", ".up", How::Written),
                    import("b.py", "gone.deep", How::Written),
                    import("b.py", "gone.sub", How::Caught),
                    import("c.py", "gone.sub", How::LookedUp),
                    import("c.py", "goner", How::Written),
                    import("d.py", "gone.sub", How::Installed),
                    import("e.py", "gone.sub", How::Declared),
                    import("script.py", "gone.sub", How::Written),
                ],
                ["a.py", "b.py", "c.py", "d.py", "e.py"]
                    .map(str::to_owned)
                    .into(),
            )
        })
        .unwrap()
}

/// Returns what `selector` names on the graph, by path and by `missing:`.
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

/// `missing:` names each missing name that a file writes, and a missing import that is caught, looked up in a module, installed, declared an extension module or in a file with no module name is none.
///
/// Scenario: on the graph written by hand, `missing:` is asked bare, then with `gone`, `gone.sub`, `go` and `.up` after it.
///
/// Expected behavior:
/// - bare, it names `.up`, `gone`, `gone.deep` and `goner`, and never `gone.sub`, which each file fails to write by one narrowing;
/// - `missing:gone` names `gone` and `gone.deep`, and not `goner`;
/// - `missing:gone.sub` and `missing:go` name none.
#[test]
fn missing_names_are_those_that_files_write_at_or_under_a_name() {
    let names = |name: Option<&str>| named(&Selector::missing(name));

    assert_eq!(
        names(None),
        [
            "missing:.up",
            "missing:gone",
            "missing:gone.deep",
            "missing:goner"
        ]
    );
    assert_eq!(names(Some("gone")), ["missing:gone", "missing:gone.deep"]);
    assert_eq!(
        [names(Some("gone.sub")), names(Some("go"))],
        [Vec::<String>::new(), Vec::new()]
    );
}

/// The operators join missing names as sets, apart from files, and `files` drops them.
///
/// Scenario: `missing:` less `missing:gone`; their intersection; `missing:gone` joined to `a.py`; and `files` of `missing:`.
///
/// Expected behavior:
/// - the difference holds `.up` and `goner`;
/// - the intersection holds `gone` and `gone.deep`;
/// - the union holds `a.py` and the two names;
/// - `files` names nothing.
#[test]
fn the_operators_join_missing_names_and_files_drops_them() {
    let (every, gone) = (Selector::missing(None), Selector::missing(Some("gone")));

    let less = named(&Selector::difference(every.clone(), gone.clone()));
    let both = named(&Selector::intersection(every.clone(), gone.clone()));
    let joined = named(&Selector::union(gone, Selector::paths(&["a.py"])));
    let files = named(&Selector::Files(Box::new(every)));

    assert_eq!(less, ["missing:.up", "missing:goner"]);
    assert_eq!(both, ["missing:gone", "missing:gone.deep"]);
    assert_eq!(joined, ["a.py", "missing:gone", "missing:gone.deep"]);
    assert_eq!(files, Vec::<String>::new());
}

/// `missing:` is read bare, with a dotted name and in double quotes, written back in its canonical form, and refused with an empty part.
///
/// Scenario: the texts `missing:`, `missing:gone.sub`, `missing:"gone"` and `missing: union //a.py` are read and written back; then `missing:gone.` and `missing:.up` are read.
///
/// Expected behavior:
/// - each of the first reads as its missing names and writes back as `missing:`, `missing:gone.sub`, `missing:gone` and `missing: union //a.py`;
/// - the last two are refused at byte 0 as no dotted name.
#[test]
fn missing_names_are_read_and_written_and_an_empty_part_is_refused() {
    let read_back = |text: &str| {
        let selector = read(text, "shop").unwrap();
        (selector.clone(), canonical(&selector).unwrap())
    };
    let refused = |text: &str| read(text, "shop").map_err(|refused| (refused.at, refused.why));

    assert_eq!(
        read_back("missing:"),
        (Selector::missing(None), "missing:".to_owned())
    );
    assert_eq!(
        read_back("missing:gone.sub"),
        (
            Selector::missing(Some("gone.sub")),
            "missing:gone.sub".to_owned()
        )
    );
    assert_eq!(
        read_back("missing:\"gone\""),
        (Selector::missing(Some("gone")), "missing:gone".to_owned())
    );
    assert_eq!(
        read_back("missing: union //a.py").1,
        "missing: union //a.py"
    );
    assert_eq!(refused("missing:gone."), Err((0, Why::NotDotted)));
    assert_eq!(refused("missing:.up"), Err((0, Why::NotDotted)));
}
