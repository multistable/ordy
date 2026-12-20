// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph opened again from the bytes of its snapshot: its files read back, and the bytes that open none, each with why.

use compat::{Externals, Scope, TypeChecking, Unbuilt};
use graph::{Builder, Certainty, Kind, Loads};

use super::{Opened, Unopened};

/// Returns the bytes of the snapshot of a graph of two files, `app.py` and `lib/core.py`, given in the other order.
fn two() -> Vec<u8> {
    let mut builder = Builder::default();
    builder.file("lib/core.py", Kind::Source);
    builder.file("app.py", Kind::Source);
    builder.freeze().unwrap().into_bytes()
}

/// A snapshot's bytes open again as the graph frozen, its files in the order of their paths.
///
/// Scenario: the bytes that a graph of `lib/core.py` and `app.py` freezes to are opened.
///
/// Expected behavior:
/// - the graph opens, and its files are `app.py`, then `lib/core.py`.
#[test]
fn a_snapshot_s_bytes_open_again_as_the_graph_frozen() {
    let opened = Opened::read(two()).unwrap();

    assert_eq!(opened.files(), ["app.py", "lib/core.py"]);
}

/// A module name gives the files that bear it, in the order of their paths, and a file that bears none is unnamed.
///
/// Scenario: in a graph, `two/tool.py` and `one/tool.py`, given in that order, bear the name `tool`, `space/inner.py` the name `space.inner`, and `my-scripts/run.py` and `0001_initial.py` none; `space` is a package with no file, and `space.tool` gives `one/tool.py`, whose name is another.
///
/// Expected behavior:
/// - `tool` gives both files, `one/tool.py` first, and `space.inner` gives its one;
/// - `space`, `space.tool`, a name that the graph does not hold and the empty one give none;
/// - `0001_initial.py` and `my-scripts/run.py` are unnamed, in that order.
#[test]
fn a_module_name_gives_its_files_and_a_file_that_bears_none_is_unnamed() {
    let mut builder = Builder::default();
    for (path, module) in [
        ("two/tool.py", Some("tool")),
        ("one/tool.py", Some("tool")),
        ("space/inner.py", Some("space.inner")),
        ("my-scripts/run.py", None),
        ("0001_initial.py", None),
    ] {
        builder.file(path, Kind::Source);
        if let Some(module) = module {
            builder.module(path, module);
        }
    }
    builder.package("space");
    builder.gives("space.tool", "one/tool.py");
    let opened = Opened::read(builder.freeze().unwrap().into_bytes()).unwrap();

    assert_eq!(opened.files_of("tool"), ["one/tool.py", "two/tool.py"]);
    assert_eq!(opened.files_of("space.inner"), ["space/inner.py"]);
    for none in ["space", "space.tool", "my-scripts.run", ""] {
        assert_eq!(opened.files_of(none), [""; 0], "{none:?}");
    }
    assert_eq!(opened.unnamed(), ["0001_initial.py", "my-scripts/run.py"]);
}

/// Bytes that are no snapshot, a snapshot of another major, and one damaged each open no graph, and say which.
///
/// Scenario: a line of JSON, the bytes of the snapshot with the first byte of its major raised, and the bytes with their last byte changed are each opened.
///
/// Expected behavior:
/// - the line is `Foreign`;
/// - the snapshot of another major is `OtherLayout`;
/// - the snapshot whose last byte changed is `Damaged`, since it no longer holds its seal.
#[test]
fn bytes_that_are_no_snapshot_of_this_layout_open_no_graph_and_say_which() {
    let foreign = br#"{"format_version":1,"ok":true}"#.to_vec();
    let mut other = two();
    let major = 12;
    other[major] = other[major].wrapping_add(1);
    let mut damaged = two();
    let last = damaged.len() - 1;
    damaged[last] ^= 0xff;

    assert_eq!(Opened::read(foreign).err(), Some(Unopened::Foreign));
    assert_eq!(Opened::read(other).err(), Some(Unopened::OtherLayout));
    assert_eq!(Opened::read(damaged).err(), Some(Unopened::Damaged));
}

/// An opened graph gives grimp's graph of the modules of the root packages named, and refuses a root package that is not on the path.
///
/// Scenario: the bytes of a graph of the package `lib` in `src`, whose module `lib.core` imports `lib.util` at import and `lib` for types only, are opened, and grimp's graph is asked of `lib` on the path `src`, the imports for type checking kept and excluded, and of `nothing`.
///
/// Expected behavior:
/// - with them kept, the modules are `lib`, `lib.core` and `lib.util`, and `lib.core` imports `lib` and `lib.util`;
/// - with them excluded, it imports `lib.util` alone;
/// - `nothing` is refused in import-linter's words.
#[test]
fn an_opened_graph_gives_grimp_s_graph_of_the_root_packages_modules() {
    let mut builder = Builder::default();
    for (path, module) in [
        ("src/lib/__init__.py", "lib"),
        ("src/lib/core.py", "lib.core"),
        ("src/lib/util.py", "lib.util"),
    ] {
        builder.file(path, Kind::Source);
        builder.module(path, module);
    }
    let core = "src/lib/core.py";
    let statement = "import statement";
    builder.edge(
        core,
        "src/lib/util.py",
        Certainty::Certain,
        Loads::AtImport,
        statement,
        None,
    );
    builder.edge(
        core,
        "src/lib/__init__.py",
        Certainty::Certain,
        Loads::ForTypes,
        statement,
        None,
    );
    let opened = Opened::read(builder.freeze().unwrap().into_bytes()).unwrap();
    let folders = ["src".to_owned()];
    let imported = |typing| {
        let modules = opened.modules(&folders, &["lib".to_owned()], (Externals::Left, typing));
        modules.map(|graph| {
            let names = graph.modules().join(" ");
            (
                names,
                graph
                    .imported_by("lib.core", Scope::Module)
                    .map(|found| found.join(" ")),
            )
        })
    };
    let missing = opened.modules(
        &folders,
        &["nothing".to_owned()],
        (Externals::Left, TypeChecking::Kept),
    );

    assert_eq!(
        imported(TypeChecking::Kept),
        Ok((
            "lib lib.core lib.util".to_owned(),
            Ok("lib lib.util".to_owned())
        ))
    );
    assert_eq!(
        imported(TypeChecking::Excluded),
        Ok((
            "lib lib.core lib.util".to_owned(),
            Ok("lib.util".to_owned())
        ))
    );
    assert_eq!(missing.err(), Some(Unbuilt::Missing("nothing".to_owned())));
}
