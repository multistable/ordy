// SPDX-License-Identifier: MIT OR Apache-2.0
//! Missing names: what a file writes, what `missing:` names on the whole graph and within a universe, and how it is read, written and placed (1.16, 1.17, 1.19, 8.12 and 8.19 of `docs/spec/selector.md`).

use crate::{
    Builder, Certainty, Declared, Fails, Followed, Graph, Head, Kind, Loads, Point, Position,
    Raised, Reason, Selector, Set, Signs, Snapshot,
};

static EVERY: Followed = Followed::up_to(Point::Mentioned);

/// Returns a graph whose files `a.py`, `b.py` and `c.py` have module names
/// and `script.py` none: `a.py` writes `pkg.gone` at import and, caught,
/// later, and `pkg.lent`, which a file on its way installs; `b.py` writes
/// `pkg.gone.deep`, caught, `pkg.sub`, and `pkg.fast`, which the tree
/// declares an extension module; `c.py` writes `pkg.sub` where a
/// module looks it up, `pkg.goner` and `.up`; `script.py` writes
/// `pkg.gone`. The package `pkg` is the codebase's, with no file.
fn snapshot() -> Snapshot {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "c.py", "script.py"] {
        builder.file(path, Kind::Source);
    }
    for (path, name) in [("a.py", "a"), ("b.py", "b"), ("c.py", "c")] {
        builder.module(path, name);
    }
    builder.package("pkg");
    let fails = |caught, in_a_module| Fails {
        caught,
        in_a_module,
        raised: Raised::ModuleNotFoundError,
        installed: false,
        declared: Declared::Nothing,
        certainty: Certainty::Certain,
    };
    let installed = Fails {
        installed: true,
        certainty: Certainty::Certain,
        ..fails(false, false)
    };
    let declared = Fails {
        declared: Declared::ExtensionModule,
        ..fails(false, false)
    };
    for (path, name, loads, how) in [
        ("a.py", "pkg.gone", Loads::AtImport, fails(false, false)),
        ("a.py", "pkg.gone", Loads::Later, fails(true, false)),
        ("a.py", "pkg.lent", Loads::AtImport, installed),
        (
            "b.py",
            "pkg.gone.deep",
            Loads::AtImport,
            fails(false, false),
        ),
        ("b.py", "pkg.sub", Loads::AtImport, fails(true, false)),
        ("b.py", "pkg.fast", Loads::AtImport, declared),
        ("c.py", "pkg.sub", Loads::AtImport, fails(false, true)),
        ("c.py", "pkg.goner", Loads::AtImport, fails(false, false)),
        ("c.py", ".up", Loads::ForTypes, fails(false, false)),
        (
            "script.py",
            "pkg.gone",
            Loads::AtImport,
            fails(false, false),
        ),
    ] {
        builder.missing(path, name, loads, None, how);
    }
    builder.freeze().unwrap()
}

/// Returns the missing names that `text` names on `graph`, within the
/// files at `universe` where it is given one.
fn named(graph: &Graph<'_, Head>, text: &str, universe: Option<&[&str]>) -> Vec<String> {
    let selector = Selector::read(text, "").unwrap();
    let signs = Signs {
        positive: Certainty::Certain,
        negative: Certainty::Certain,
        followed: &EVERY,
    };
    let set = match universe {
        Some(paths) => {
            let files = Set::of_files(paths.iter().filter_map(|path| graph.file(path)), []);
            selector.set_within(graph, signs, None, &files)
        }
        None => selector.set(graph, signs, None),
    };
    set.unwrap().missing().map(str::to_owned).collect()
}

/// `missing:` names the missing names that files write, at or under a dotted name, and within a universe those that its files write.
///
/// Scenario: on the graph written by hand, `missing:`, `missing:pkg.gone`, `missing:pkg.sub`, `missing:pkg.lent` and `missing:pkg.fast` are asked of the whole graph, and `missing:` within `b.py` and `script.py`.
///
/// Expected behavior:
/// - `missing:` names `.up`, `pkg.gone`, `pkg.gone.deep` and `pkg.goner`: `pkg.sub` is caught where `b.py` writes it and looked up in a module where `c.py` does, a file on the way to `pkg.lent` installs names, and the tree declares `pkg.fast` an extension module;
/// - `missing:pkg.gone` names `pkg.gone` and `pkg.gone.deep`, by whole dotted parts, and not `pkg.goner`, which its text starts with; `missing:pkg.sub`, `missing:pkg.lent` and `missing:pkg.fast` name none;
/// - within `b.py` and `script.py`, `missing:` names `pkg.gone.deep` alone, `script.py` having no module name.
#[test]
fn missing_names_are_those_that_the_files_asked_write() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    assert_eq!(
        named(&graph, "missing:", None),
        [".up", "pkg.gone", "pkg.gone.deep", "pkg.goner"]
    );
    assert_eq!(
        named(&graph, "missing:pkg.gone", None),
        ["pkg.gone", "pkg.gone.deep"]
    );
    assert_eq!(named(&graph, "missing:pkg.sub", None), Vec::<String>::new());
    assert_eq!(
        named(&graph, "missing:pkg.lent", None),
        Vec::<String>::new()
    );
    assert_eq!(
        named(&graph, "missing:pkg.fast", None),
        Vec::<String>::new()
    );
    assert_eq!(
        named(&graph, "missing:", Some(&["b.py", "script.py"])),
        ["pkg.gone.deep"]
    );
}

/// `missing:` is read bare, with a name and in double quotes, written in its canonical form, refused with an empty part, and seen where it stands.
///
/// Scenario: the texts `missing:`, `missing:"pkg.gone"` and `missing: union //a.py` are read and written back; `missing:pkg.` is read; and `reach(missing:)`, `missing: except //a.py` and `//a.py` are asked where they hold missing names.
///
/// Expected behavior:
/// - they write back as `missing:`, `missing:pkg.gone` and `missing: union //a.py`, the first a position of missing names;
/// - `missing:pkg.` is refused at byte 0 as no dotted name;
/// - `reach(missing:)` holds missing names inside a walk, `missing: except //a.py` holds them outside one, and `//a.py` holds none.
#[test]
fn missing_names_are_read_written_and_placed() {
    let written = |text: &str| Selector::read(text, "").unwrap().to_string();
    let read = |text: &str| Selector::read(text, "").unwrap();
    let placed = |text: &str| (read(text).holds_missing(), read(text).walks_missing());

    assert_eq!(
        ["missing:", "missing:\"pkg.gone\"", "missing: union //a.py"].map(written),
        ["missing:", "missing:pkg.gone", "missing: union //a.py"].map(str::to_owned)
    );
    assert_eq!(
        read("missing:")
            .positions()
            .first()
            .map(|(position, _)| *position),
        Some(Position::Missing(None))
    );
    assert_eq!(
        Selector::read("missing:pkg.", "").map_err(|refused| (refused.at, refused.reason)),
        Err((0, Reason::NotDotted))
    );
    assert_eq!(
        [
            placed("reach(missing:)"),
            placed("missing: except //a.py"),
            placed("//a.py")
        ],
        [(true, true), (true, false), (false, false)]
    );
}
