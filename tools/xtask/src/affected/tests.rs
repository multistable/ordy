// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what a change affects: by the crate that holds a changed
//! file, by the crates that read it, and by the files that every crate's
//! build reads. What a file's source names is in `tests/follow.rs`.

mod follow;

use std::path::PathBuf;

use super::reads::{Read, Reads, said};
use super::{Scope, packages, scope};
use crate::changed::{Change, Changed};
use crate::context::{Context, Package};

/// The workspace of the tool alone, as `cargo metadata` describes it.
const METADATA: &str = r#"{"packages":[{"name":"xtask","manifest_path":"/r/tools/xtask/Cargo.toml"}],
    "workspace_root":"/r","target_directory":"/r/target","version":1}"#;

/// A workspace of the tool, two crates whose folders begin alike,
/// `crates/graph` and `crates/graphs`, and `inner`, a crate in the folder
/// of `graph`, with `paths` changed, each with whether the change deletes
/// it.
fn context(paths: &[(&str, bool)]) -> Context {
    let package = |name: &str, manifest: &str| Package {
        name: name.to_owned(),
        manifest: manifest.to_owned(),
        built: Vec::new(),
        needs: Vec::new(),
    };
    Context {
        root: PathBuf::from("/r"),
        target: PathBuf::from("/r/target"),
        cargo: "cargo".to_owned(),
        packages: vec![
            package("xtask", "tools/xtask/Cargo.toml"),
            package("graph", "crates/graph/Cargo.toml"),
            package("inner", "crates/graph/inner/Cargo.toml"),
            package("graphs", "crates/graphs/Cargo.toml"),
        ],
        pins: Vec::new(),
        home: "tools/xtask".to_owned(),
        change: Change::Known {
            base: "main".to_owned(),
            from: "abc".to_owned(),
            paths: paths
                .iter()
                .map(|(path, deleted)| Changed {
                    path: (*path).to_owned(),
                    deleted: *deleted,
                })
                .collect(),
        },
        measured: None,
        reads: Reads::Known(Vec::new()),
    }
}

/// The same workspace with `paths` changed, where `reads` says what each
/// crate's source reads from outside its folder, as `(path, crate)`.
fn reading(paths: &[&str], reads: &[(&str, &str)]) -> Context {
    let changed: Vec<(&str, bool)> = paths.iter().map(|path| (*path, false)).collect();
    let mut context = context(&changed);
    context.reads = Reads::Known(
        reads
            .iter()
            .map(|(path, package)| Read {
                path: (*path).to_owned(),
                package: (*package).to_owned(),
                unfollowed: None,
                at: ("crates/reader.rs".to_owned(), 1),
            })
            .collect(),
    );
    context
}

fn crates(names: &[&str]) -> Scope {
    Scope::Crates(names.iter().map(|name| (*name).to_owned()).collect())
}

/// Any file of a crate affects the crate, and so every test of it.
///
/// Scenario: each kind of file under the folder of `xtask` is the one
/// changed path: the crate's root, a source file in a folder, the
/// folder's shared tests, a deleted source file, a file under `tests/`,
/// a recorded case, an example, a bench, the manifest, a build script
/// and a document.
///
/// Expected behavior:
/// - each affects `xtask` alone;
/// - cargo is given `-p xtask`, with no narrower choice.
#[test]
fn any_file_of_a_crate_affects_the_crate() {
    for (path, deleted) in [
        ("tools/xtask/src/lib.rs", false),
        ("tools/xtask/src/stages/format.rs", false),
        ("tools/xtask/src/stages/tests.rs", false),
        ("tools/xtask/src/old/gone.rs", true),
        ("tools/xtask/tests/verify/selection.rs", false),
        ("tools/xtask/tests/verify/cases/planted.txt", false),
        ("tools/xtask/examples/schemas.rs", false),
        ("tools/xtask/benches/read.rs", false),
        ("tools/xtask/Cargo.toml", false),
        ("tools/xtask/build.rs", false),
        ("tools/xtask/ORIGIN.md", false),
    ] {
        let scope = scope(&context(&[(path, deleted)]));

        assert_eq!(scope, crates(&["xtask"]), "{path}");
        assert_eq!(packages(&scope, "--workspace"), ["-p", "xtask"], "{path}");
    }
}

/// A change to some crates affects each once, and no other crate.
///
/// Scenario: two files of `graphs`, one of `xtask` and a document outside
/// every crate change; `graph`, whose folder's name begins that of
/// `graphs`, does not.
///
/// Expected behavior:
/// - `graphs` and `xtask` are affected, in the order of the changed set;
/// - `graph` is not, and cargo is given no `-p graph`.
#[test]
fn a_change_to_some_crates_affects_each_once_and_no_other() {
    let scope = scope(&context(&[
        ("README.md", false),
        ("crates/graphs/src/lib.rs", false),
        ("crates/graphs/tests/walk.rs", false),
        ("tools/xtask/src/junit.rs", false),
    ]));

    assert_eq!(scope, crates(&["graphs", "xtask"]));
    assert_eq!(
        packages(&scope, "--workspace"),
        ["-p", "graphs", "-p", "xtask"]
    );
}

/// A file that two crates' folders hold belongs to the inner crate, and
/// a path that only opens with a crate's folder belongs to neither.
///
/// Scenario: `inner` lies in the folder of `graph`. A file of `inner`, a
/// file of `graph` outside it, a file of `graph` whose name opens with
/// `inner`, nextest's configuration in the folder of a crate that is not
/// the tool, and three documents whose names open with a crate's folder
/// are each the one changed path; then a file of each of the two crates
/// change together.
///
/// Expected behavior:
/// - a file of `inner` affects `inner` alone, and a file of `graph`
///   outside it `graph` alone;
/// - a document beside a crate's folder affects no crate;
/// - the two files together affect `inner` and `graph`, each once.
#[test]
fn a_file_belongs_to_the_innermost_crate_whose_folder_holds_it() {
    for (path, owner) in [
        ("crates/graph/inner/src/lib.rs", Some("inner")),
        ("crates/graph/inner/Cargo.toml", Some("inner")),
        ("crates/graph/src/lib.rs", Some("graph")),
        ("crates/graph/innermost.rs", Some("graph")),
        ("crates/graph/nextest.toml", Some("graph")),
        ("crates/graph.md", None),
        ("crates/graphs.md", None),
        ("tools/xtask.md", None),
    ] {
        let expected = owner.map_or(Scope::Nothing, |name| crates(&[name]));

        assert_eq!(scope(&context(&[(path, false)])), expected, "{path}");
    }

    let both = scope(&context(&[
        ("crates/graph/inner/src/lib.rs", false),
        ("crates/graph/src/lib.rs", false),
    ]));

    assert_eq!(both, crates(&["inner", "graph"]));
}

/// A file of the workspace's build affects every crate.
///
/// Scenario: each of the eleven files outside every crate that the build,
/// the lints or the run of every crate's tests read, and the tool's
/// configuration of nextest, which lies in the tool's folder, is changed
/// beside one file of `graph`.
///
/// Expected behavior:
/// - the scope is the workspace, whatever else changed;
/// - cargo is given the word for the whole workspace, and no `-p`.
#[test]
fn a_file_of_the_workspace_s_build_runs_everything() {
    for path in [
        "Cargo.toml",
        "Cargo.lock",
        ".cargo/config.toml",
        ".cargo/config",
        "rust-toolchain.toml",
        "rust-toolchain",
        "clippy.toml",
        ".clippy.toml",
        "rustfmt.toml",
        ".rustfmt.toml",
        ".config/nextest.toml",
        "tools/xtask/nextest.toml",
    ] {
        let scope = scope(&context(&[
            (path, false),
            ("crates/graph/src/lib.rs", false),
        ]));

        assert_eq!(scope, Scope::Workspace, "{path}");
        assert_eq!(packages(&scope, "--workspace"), ["--workspace"]);
    }
}

/// A file that belongs to no crate, and that the build does not read,
/// affects no crate.
///
/// Scenario: two documents at the root and a workflow change, and no
/// other file.
///
/// Expected behavior:
/// - the scope is nothing;
/// - cargo is given no argument that chooses a crate.
#[test]
fn a_change_outside_every_crate_affects_no_crate() {
    let scope = scope(&context(&[
        ("README.md", false),
        ("AGENTS.md", false),
        (".github/workflows/ci.yml", false),
    ]));

    assert_eq!(scope, Scope::Nothing);
    assert_eq!(packages(&scope, "--workspace"), Vec::<String>::new());
}

/// A changed set that cannot be read affects every crate.
///
/// Scenario: the changed set is unknown, as outside a git repository.
///
/// Expected behavior:
/// - the scope is the workspace: more than a change needs, never less.
#[test]
fn an_unknown_change_affects_the_whole_workspace() {
    let mut context = context(&[]);
    context.change = Change::Unknown("Not a repository.".to_owned());

    assert_eq!(scope(&context), Scope::Workspace);
}

/// A file that a crate's source reads affects that crate, and a folder that
/// it reads is every file under it.
///
/// Scenario: the tool reads the map, a file, and `docs/spec`, a folder;
/// `graphs` reads one file of that folder. In turn the one changed path is:
/// the map; a file under the folder; the file of the folder that `graphs`
/// reads too; the folder's own path; and three paths that only open like
/// what is read.
///
/// Expected behavior:
/// - the map affects the tool alone, and cargo is given `-p xtask`;
/// - a file under the folder, and the folder's own path, affect the tool;
/// - the file that both read affects both, in the order of the reads;
/// - a path that opens like a file or a folder that is read, and is neither
///   it nor under it, affects no crate.
#[test]
fn a_file_that_a_crate_reads_affects_that_crate_and_a_folder_is_every_file_under_it() {
    let reads = [
        ("crates/map.toml", "xtask"),
        ("docs/spec", "xtask"),
        ("docs/spec/output.md", "graphs"),
    ];
    let affected = |path: &str| scope(&reading(&[path], &reads));

    assert_eq!(affected("crates/map.toml"), crates(&["xtask"]));
    assert_eq!(
        packages(&affected("crates/map.toml"), "--workspace"),
        ["-p", "xtask"]
    );
    assert_eq!(affected("docs/spec/deep/page.md"), crates(&["xtask"]));
    assert_eq!(affected("docs/spec"), crates(&["xtask"]));
    assert_eq!(
        affected("docs/spec/output.md"),
        crates(&["xtask", "graphs"])
    );
    for path in ["crates/map.toml.orig", "docs/specs/x.md", "docs/spec.md"] {
        assert_eq!(affected(path), Scope::Nothing, "{path}");
    }
}

/// A file of one crate that another reads affects both, and a crate that
/// reads the repository's top is affected by every changed file.
///
/// Scenario: the tool reads a file of `graph`; `graphs` reads the top, the
/// empty path. A file of `graph` that the tool reads changes; then a file of
/// `graph` that it does not read; then a document outside every crate.
///
/// Expected behavior:
/// - the file that the tool reads affects `graph`, which holds it, then
///   `graphs` and the tool, which read it, each once;
/// - the other file of `graph` affects `graph` and `graphs`, and not the
///   tool;
/// - the document affects `graphs` alone.
#[test]
fn a_file_of_one_crate_that_another_reads_affects_both_and_the_top_is_every_file() {
    let reads = [("", "graphs"), ("crates/graph/tests/golden.json", "xtask")];
    let affected = |path: &str| scope(&reading(&[path], &reads));

    assert_eq!(
        affected("crates/graph/tests/golden.json"),
        crates(&["graph", "graphs", "xtask"])
    );
    assert_eq!(
        affected("crates/graph/src/lib.rs"),
        crates(&["graph", "graphs"])
    );
    assert_eq!(affected("README.md"), crates(&["graphs"]));
}

/// A crate that reads its own folder is affected by a file of a crate that
/// lies inside that folder.
///
/// Scenario: `graph` reads its own folder, `crates/graph`, in which the
/// crate `inner` lies. A file of `inner` changes.
///
/// Expected behavior:
/// - the file affects `inner`, which holds it, and then `graph`, which
///   reads the folder that it lies under.
#[test]
fn a_crate_that_reads_its_own_folder_is_affected_by_a_crate_inside_it() {
    let reads = [("crates/graph", "graph")];

    let scope = scope(&reading(&["crates/graph/inner/src/lib.rs"], &reads));

    assert_eq!(scope, crates(&["inner", "graph"]));
}

/// When which crate reads a file is unknown, a change affects every crate,
/// and no change affects none.
///
/// Scenario: the crates' sources could not be read. A document outside
/// every crate changes; then nothing does.
///
/// Expected behavior:
/// - the document affects the whole workspace: more than a change needs,
///   never less;
/// - with nothing changed, no crate is affected.
#[test]
fn when_the_reads_are_unknown_a_change_affects_every_crate() {
    let mut changed = context(&[("README.md", false)]);
    changed.reads = Reads::Unknown("The sources were not read.".to_owned());
    let mut unchanged = context(&[]);
    unchanged.reads = Reads::Unknown("The sources were not read.".to_owned());

    assert_eq!(scope(&changed), Scope::Workspace);
    assert_eq!(scope(&unchanged), Scope::Nothing);
}

/// A context that is given its change by hand has read no source, and that
/// change affects every crate.
///
/// Scenario: a context is read from the workspace's description, and no
/// change is measured for it. It is given a change of one file of the tool
/// by hand; then a change of no file.
///
/// Expected behavior:
/// - what the crates read is unknown, for the reason that it was not read,
///   which names the function that reads it, `Context::measure`;
/// - the change of one file affects the whole workspace, and not the tool
///   alone: a caller that reads no source judges more, never less;
/// - the note of the tests' stage says that reason, and that the change
///   affects every crate;
/// - the change of no file affects no crate.
#[test]
fn a_context_that_is_given_its_change_by_hand_affects_every_crate() {
    let by_hand = |paths: &[&str]| -> Context {
        let changed: Vec<(&str, bool)> = paths.iter().map(|path| (*path, false)).collect();
        let mut loaded = Context::from_metadata(METADATA, "cargo").expect("the metadata is whole");
        loaded.change = context(&changed).change;
        loaded
    };

    let unread = "What each crate's source reads was not read: the context was given its change by hand, and `Context::measure` reads the two together.";
    assert_eq!(by_hand(&[]).reads, Reads::Unknown(unread.to_owned()));
    assert_eq!(
        said(&by_hand(&["tools/xtask/src/lib.rs"])),
        Some(format!(
            "{unread} So which crate reads a changed file is unknown, and the change affects every crate."
        ))
    );
    assert_eq!(
        scope(&by_hand(&["tools/xtask/src/lib.rs"])),
        Scope::Workspace
    );
    assert_eq!(scope(&by_hand(&[])), Scope::Nothing);
}
