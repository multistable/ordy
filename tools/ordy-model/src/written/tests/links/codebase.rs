// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what a codebase holds through its tree's links, each against a statement of 1.13, 1.14, 1.31 or 1.67 to 1.78 of `docs/spec/graph.md`, on a tree small enough to read by hand.
//!
//! Python 3.15.2 was asked, isolated, for a tree with a file and a link to it in another folder, as it stands on a disk: it loads the file by each of the two paths, as two modules.

use std::collections::BTreeMap;

use super::super::{codebase, itself, lists, owned, project, stated};
use super::{file, link, nested};
use crate::graph::Kind;
use crate::written::{
    Beside, Codebase, Dropped, Entry, Held, Left, NotATree, NotThrough, Reading, Root, Source,
    Stands, StatedRoot, States, TOP, Unfounded, Value, held, kind, module_name, package, roots,
};

/// Returns `entries` read as a codebase; a test that calls it gives a
/// tree's entries.
fn read(entries: &[Entry]) -> Held {
    held(entries).expect("the entries are a tree's")
}

/// Returns each path with what is left out there, as bytes.
fn left(out: &[(&str, Left)]) -> Vec<(Vec<u8>, Left)> {
    let bytes = |(path, left): &(&str, Left)| (path.as_bytes().to_vec(), *left);
    out.iter().map(bytes).collect()
}

/// Returns each file with the path of the file whose bytes it holds.
fn bytes_of(files: &[(&str, &str)]) -> Vec<(String, Vec<u8>)> {
    let made = |(path, of): &(&str, &str)| ((*path).to_owned(), of.as_bytes().to_vec());
    files.iter().map(made).collect()
}

/// Returns the root `folder`, inferred.
fn inferred(folder: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Inferred,
    }
}

/// A file at a path through a link is a file of the codebase by that path, where its name there ends in `.py`, and is kept with the path of the file whose bytes it holds (1.13, 1.67, 1.69, 1.71).
///
/// Scenario: a tree lists the files `lib/core.py` and `lib/data.txt`; in `app`, the links `alias.py` to `../lib/core.py`, `notes.py` to `../lib/data.txt` and `text` to `../lib/core.py`; and at the top the link `vendored` to `lib`. Each link leads inside the tree and is read through: a file stands at the path of each of the three, and under `vendored` the two files of `lib`.
///
/// Expected behavior:
/// - the codebase's files are `app/alias.py`, `app/notes.py`, whose name ends in `.py` though the file whose bytes it holds is named otherwise, `lib/core.py` and `vendored/core.py`; `app/text`, `lib/data.txt` and `vendored/data.txt` are none, by their names;
/// - each file is kept with the path of the file whose bytes it holds: `lib/core.py` its own, `app/alias.py` and `vendored/core.py` that of `lib/core.py`, and `app/notes.py` that of `lib/data.txt`;
/// - nothing is left out: no link that is read through is;
/// - the reading is not cut at the bound.
#[test]
fn a_file_at_a_path_through_a_link_is_a_file_of_the_codebase_by_that_path() {
    let entries = [
        file("lib/core.py"),
        file("lib/data.txt"),
        link("app/alias.py", "../lib/core.py"),
        link("app/notes.py", "../lib/data.txt"),
        link("app/text", "../lib/core.py"),
        link("vendored", "lib"),
    ];

    let read = read(&entries);

    assert_eq!(
        read.files,
        owned(&[
            "app/alias.py",
            "app/notes.py",
            "lib/core.py",
            "vendored/core.py"
        ])
    );
    assert_eq!(
        read.bytes_of,
        bytes_of(&[
            ("app/alias.py", "lib/core.py"),
            ("app/notes.py", "lib/data.txt"),
            ("lib/core.py", "lib/core.py"),
            ("vendored/core.py", "lib/core.py"),
        ])
    );
    assert_eq!(read.left_out, []);
    assert!(!read.cut);
}

/// A file at a path through a link has the kind, the module name and the package that its own path gives (1.68).
///
/// Scenario: a tree lists `pkg/__init__.py` and `pkg/m.py`, and at the top the link `tests` to `pkg`, so that the two files stand under `tests` too. The codebase's files are read under the top as its one root.
///
/// Expected behavior:
/// - the codebase's files are the two of `pkg` and the two under `tests`;
/// - `pkg/m.py` is a source file and `tests/m.py` a test file, a folder on its own path being named `tests`;
/// - `pkg/m.py` bears `pkg.m` and `tests/m.py` bears `tests.m`;
/// - the package of `tests/m.py`, from which a name with a level is read, is `tests`, and that of `pkg/m.py` is `pkg`.
#[test]
fn a_file_at_a_path_through_a_link_has_the_kind_and_the_module_name_of_that_path() {
    let entries = [
        file("pkg/__init__.py"),
        file("pkg/m.py"),
        link("tests", "pkg"),
    ];

    let read = read(&entries);
    let files: Vec<&str> = read.files.iter().map(String::as_str).collect();
    let named = codebase(&files, &[TOP]);

    assert_eq!(
        files,
        [
            "pkg/__init__.py",
            "pkg/m.py",
            "tests/__init__.py",
            "tests/m.py"
        ]
    );
    assert_eq!(
        (kind("pkg/m.py"), kind("tests/m.py")),
        (Kind::Source, Kind::Test)
    );
    assert_eq!(module_name("pkg/m.py", &named).as_deref(), Some("pkg.m"));
    assert_eq!(
        module_name("tests/m.py", &named).as_deref(),
        Some("tests.m")
    );
    assert_eq!(package("tests/m.py", &named).as_deref(), Some("tests"));
    assert_eq!(package("pkg/m.py", &named).as_deref(), Some("pkg"));
}

/// A link that is left out is kept at each path at which it stands, with why, and a link that is read through is not left out (1.14, 1.70, 1.71).
///
/// Scenario: a tree lists the file `d/x.py`; the link `d/here` to `.`, the folder in which the tree lists it, which is a loop wherever it stands (1.54); the link `out.py` to `/srv/x.py`, written from a system's root (1.41); the link `gone.py` to `absent.py`, which the tree does not hold (1.44); and the link `a` to `d`, which is read through, so that `d/x.py` and the link `d/here` stand under `a` too.
///
/// Expected behavior:
/// - the codebase's files are `a/x.py` and `d/x.py`;
/// - left out are the link at `a/here` and at `d/here`, each as a loop, `gone.py`, as leading to nothing, and `out.py`, as leading outside, in the order of their paths;
/// - the link `a`, which is read through, is not left out.
#[test]
fn a_link_that_is_left_out_is_kept_at_each_path_with_why_and_one_read_through_is_not() {
    let entries = [
        file("d/x.py"),
        link("d/here", "."),
        link("out.py", "/srv/x.py"),
        link("gone.py", "absent.py"),
        link("a", "d"),
    ];

    let read = read(&entries);

    assert_eq!(read.files, owned(&["a/x.py", "d/x.py"]));
    assert_eq!(
        read.left_out,
        left(&[
            ("a/here", Left::Link(NotThrough::Loop)),
            ("d/here", Left::Link(NotThrough::Loop)),
            ("gone.py", Left::Link(NotThrough::Nothing)),
            ("out.py", Left::Link(NotThrough::Outside)),
        ])
    );
    assert!(!read.left_out.iter().any(|(path, _)| path == b"a"));
}

/// A nested tree at a path through a link is left out at that path, as a nested tree, and is not entered there (1.72).
///
/// Scenario: a tree lists the file `vendor/v.py` and the nested tree `vendor/kept`, and at the top the link `l` to `vendor`, which is read through.
///
/// Expected behavior:
/// - the codebase's files are `l/v.py` and `vendor/v.py`, and none stands under either path of the nested tree;
/// - left out are the nested tree at `l/kept` and at `vendor/kept`, each as a nested tree.
#[test]
fn a_nested_tree_at_a_path_through_a_link_is_left_out_there_and_not_entered() {
    let entries = [
        file("vendor/v.py"),
        nested("vendor/kept"),
        link("l", "vendor"),
    ];

    let read = read(&entries);

    assert_eq!(read.files, owned(&["l/v.py", "vendor/v.py"]));
    assert_eq!(
        read.left_out,
        left(&[("l/kept", Left::Nested), ("vendor/kept", Left::Nested)])
    );
}

/// What stands at a path through a link is taken or left out as its own path says: a file there whose path is no text is left out, and one whose path is text is a file of the codebase whatever the path of the file whose bytes it holds (1.14, 1.69, 1.71).
///
/// Scenario: a tree lists the file `d/x.py` and a file in `d` whose name, `caf`, the byte `0xE9` and `.py`, is no UTF-8; a link whose own name is `l`, the byte `0xFF` and `.py`, to `d/x.py`; and the link `ok.py` to the file whose name is no text.
///
/// Expected behavior:
/// - the codebase's files are `d/x.py` and `ok.py`, which is kept with the path of the file whose bytes it holds, as bytes that are no text;
/// - left out, each as a file whose path is no text, are the file in `d` and the file that stands at the path of the link whose own name is no text.
#[test]
fn what_stands_at_a_path_through_a_link_is_taken_or_left_out_as_its_own_path_says() {
    let entries = [
        file("d/x.py"),
        Entry {
            path: b"d/caf\xe9.py".to_vec(),
            stands: Stands::File,
        },
        Entry {
            path: b"l\xff.py".to_vec(),
            stands: Stands::Link(b"d/x.py".to_vec()),
        },
        Entry {
            path: b"ok.py".to_vec(),
            stands: Stands::Link(b"d/caf\xe9.py".to_vec()),
        },
    ];

    let read = read(&entries);

    assert_eq!(read.files, owned(&["d/x.py", "ok.py"]));
    assert_eq!(
        read.bytes_of,
        [
            ("d/x.py".to_owned(), b"d/x.py".to_vec()),
            ("ok.py".to_owned(), b"d/caf\xe9.py".to_vec()),
        ]
    );
    assert_eq!(
        read.left_out,
        [
            (b"d/caf\xe9.py".to_vec(), Left::NotText),
            (b"l\xff.py".to_vec(), Left::NotText),
        ]
    );
}

/// The codebase says that the reading of its tree is cut at the bound where a link is left out as past it, and only there (1.70, 1.73).
///
/// Scenario: a tree lists 6,000 files in `big`, `f0000.py` on, the file `one/f.py`, and the links `m` and `n` to `big`: 6,003 entries, so that its links may add 10,000 paths (1.60). In the order of their paths, `m` adds 6,000, and `n` would add 6,000 more. The same tree is read without `n`.
///
/// Expected behavior:
/// - with both links, the codebase's files are 12,001, those of `big` once more under `m`, and none stands under `n`;
/// - `n` alone is left out, as past the bound, and the codebase says that the reading is cut at the bound;
/// - without `n`, the codebase's files are the same 12,001, nothing is left out, and the reading is not cut.
#[test]
fn the_codebase_says_that_the_reading_of_its_tree_is_cut_at_the_bound() {
    let mut entries: Vec<Entry> = (0..6000)
        .map(|at| file(&format!("big/f{at:04}.py")))
        .collect();
    entries.extend([file("one/f.py"), link("m", "big"), link("n", "big")]);

    let cut = read(&entries);
    entries.pop();
    let whole = read(&entries);

    assert_eq!(cut.files.len(), 12_001);
    assert!(!cut.files.iter().any(|file| file.starts_with("n/")));
    assert_eq!(cut.left_out, left(&[("n", Left::Link(NotThrough::Bound))]));
    assert!(cut.cut);
    assert_eq!(whole.files, cut.files);
    assert_eq!(whole.left_out, []);
    assert!(!whole.cut);
}

/// Entries that are no tree's give no codebase, and the refusal names the path (1.74).
///
/// Scenario: two lists of entries are read as a codebase: the file `a.py` with the file `a.py/b.py`, which lies beneath a path at which an entry stands; and the file `a.py` given twice, beside `b.py`.
///
/// Expected behavior:
/// - the first gives no codebase, and names `a.py/b.py` as beneath an entry;
/// - the second gives no codebase, and names `a.py` as given twice.
#[test]
fn entries_that_are_no_tree_s_give_no_codebase_and_the_refusal_names_the_path() {
    let beneath = [file("a.py"), file("a.py/b.py")];
    let twice = [file("a.py"), file("b.py"), file("a.py")];

    assert_eq!(
        held(&beneath),
        Err(NotATree::Beneath(b"a.py/b.py".to_vec()))
    );
    assert_eq!(held(&twice), Err(NotATree::Twice(b"a.py".to_vec())));
}

/// A `pyproject.toml` founds a project only where the tree lists it as a file, and one at a path through a link is kept as passed over, with the path at which the tree lists the file whose bytes it holds (1.75, 1.76).
///
/// Scenario: a tree lists the files `shared/pyproject.toml`, `shared/m.py` and `sub/n.py`; the link `sub/pyproject.toml` to `../shared/pyproject.toml`; the link `v` to `shared`, under which `pyproject.toml` and `m.py` stand too; a link `pyproject.toml` at the top to `shared/pyproject.toml`; and the link `other/pyproject.toml` to `absent.toml`, which leads to nothing.
///
/// Expected behavior:
/// - the projects are the top and `shared`, the one folder in which the tree lists a `pyproject.toml` as a file;
/// - kept as passed over, each with the path `shared/pyproject.toml`, are the `pyproject.toml` at the top, at `sub` and under `v`, in the order of their paths;
/// - the link in `other` is left out, as leading to nothing, and is not kept as passed over.
#[test]
fn a_pyproject_toml_at_a_path_through_a_link_founds_no_project_and_is_kept_as_passed_over() {
    let entries = [
        file("shared/pyproject.toml"),
        file("shared/m.py"),
        file("sub/n.py"),
        link("sub/pyproject.toml", "../shared/pyproject.toml"),
        link("v", "shared"),
        link("pyproject.toml", "shared/pyproject.toml"),
        link("other/pyproject.toml", "absent.toml"),
    ];
    let passed = |path: &str| Unfounded {
        path: path.as_bytes().to_vec(),
        stands_at: b"shared/pyproject.toml".to_vec(),
    };

    let read = read(&entries);

    assert_eq!(read.projects, owned(&[TOP, "shared"]));
    assert_eq!(
        read.passed_over,
        [
            passed("pyproject.toml"),
            passed("sub/pyproject.toml"),
            passed("v/pyproject.toml"),
        ]
    );
    assert_eq!(
        read.left_out,
        left(&[("other/pyproject.toml", Left::Link(NotThrough::Nothing))])
    );
}

/// A file under a link is of the project whose folder holds the link, and takes its module name from that project's root (1.77).
///
/// Scenario: a tree lists `lib/pyproject.toml`, `lib/src/core/m.py` and `app/pyproject.toml`, and the link `app/vendored` to `../lib`, under which the two files of `lib` stand too. The roots are found for the projects that the codebase gives, none of which states a root, and the files are named under them.
///
/// Expected behavior:
/// - the projects are the top, `app` and `lib`, and `app/vendored` is none;
/// - each project's roots are inferred: the top's own folder, `app`'s own folder alone, since no file of it stands under `app/src`, and `lib` and then `lib/src`; no root stands under `app/vendored`;
/// - `lib/src/core/m.py` bears `core.m`, under its own project's root, and `app/vendored/src/core/m.py` bears `vendored.src.core.m`, under the root of `app`.
#[test]
fn a_file_under_a_link_is_of_the_project_whose_folder_holds_the_link() {
    let entries = [
        file("lib/pyproject.toml"),
        file("lib/src/core/m.py"),
        file("app/pyproject.toml"),
        link("app/vendored", "../lib"),
    ];

    let read = read(&entries);
    let projects: Vec<_> = read
        .projects
        .iter()
        .map(|folder| project(folder, States::Nothing))
        .collect();
    let found = roots(&read.files, &[], &projects).expect("each project gives a root");
    let named = Codebase {
        files: read.files.clone(),
        found: found.clone(),
        imports: Vec::new(),
        binds: Vec::new(),
        installs: Vec::new(),
    };

    assert_eq!(read.projects, owned(&[TOP, "app", "lib"]));
    assert_eq!(
        found.roots(),
        [
            inferred(TOP),
            inferred("app"),
            inferred("lib"),
            inferred("lib/src")
        ]
    );
    assert_eq!(
        module_name("lib/src/core/m.py", &named).as_deref(),
        Some("core.m")
    );
    assert_eq!(
        module_name("app/vendored/src/core/m.py", &named).as_deref(),
        Some("vendored.src.core.m")
    );
}

/// A stated root whose folder is a path at which a link is read through is a root as any other, and one whose folder is a path at which a link is left out is dropped (1.78).
///
/// Scenario: a tree lists `proj/pyproject.toml` and `shared/pkg/__init__.py`, and the link `proj/src`, first to `../shared`, which is read through, so that `proj/src/pkg/__init__.py` stands, and then to `../absent`, which leads to nothing. Each time the roots are found for the top and for `proj`, whose file states the root `proj/src`.
///
/// Expected behavior:
/// - with the link read through, the roots are the top's own folder, inferred, and `proj/src`, stated by `proj/pyproject.toml`, and nothing is dropped;
/// - with the link left out, `proj/src` is dropped, as a root of `proj` judged by itself, and the roots are the top's and `proj`'s own folders, each inferred.
#[test]
fn a_stated_root_at_a_path_through_a_link_is_a_root_and_one_at_a_link_left_out_is_dropped() {
    let tree = |target: &str| {
        [
            file("proj/pyproject.toml"),
            file("shared/pkg/__init__.py"),
            link("proj/src", target),
        ]
    };
    let projects = [
        project(TOP, States::Nothing),
        project("proj", States::Roots(itself(&["proj/src"]))),
    ];

    let through = read(&tree("../shared"));
    let left_out = read(&tree("../absent"));
    let through = lists(&through.files, &[], &projects).expect("the projects give roots");
    let left_out = lists(&left_out.files, &[], &projects).expect("the projects give roots");

    assert_eq!(
        through.roots,
        [inferred(TOP), stated("proj/src", "proj/pyproject.toml")]
    );
    assert_eq!(through.dropped, []);
    assert_eq!(
        left_out.dropped,
        [Dropped {
            project: "proj".to_owned(),
            root: "proj/src".to_owned(),
            judged: "proj/src".to_owned(),
        }]
    );
    assert_eq!(left_out.roots, [inferred(TOP), inferred("proj")]);
}

/// What stands beside a project's file is read after the links: a link that is read through to a file is a file there, a link that is left out is a link, and a link that is read through to a folder is neither (1.31, 1.78).
///
/// Scenario: a tree lists `pyproject.toml`, `README.md` and `tools/build.py` and `lib/mod.py`, and at the top the links `setup.py` to `tools/build.py`, `setup.cfg` to `absent.cfg`, `docs` to `tools`, and `mod.py`, first to `lib/mod.py` and then to `absent.py`. What stands beside the top's file is asked, and a project of `flit_core.buildapi` at the top whose module is `mod` is read against what stands.
///
/// Expected behavior:
/// - beside the top's file stand the files `README.md`, `mod.py` and `setup.py`, each at its own path or at the path of a link that is read through to a file, and the link `setup.cfg`, which is left out; `docs`, a link read through to a folder, and the project's own file are not among them;
/// - with `mod.py` read through, flit-core's module stands in the project's folder, which is stated;
/// - with `mod.py` left out, the link is no file, the module stands nowhere, and the file is of a form that is not read.
#[test]
fn what_stands_beside_a_project_s_file_is_read_after_the_links() {
    let tree = |target: &str| {
        [
            file("pyproject.toml"),
            file("README.md"),
            file("tools/build.py"),
            file("lib/mod.py"),
            link("setup.py", "tools/build.py"),
            link("setup.cfg", "absent.cfg"),
            link("docs", "tools"),
            link("mod.py", target),
        ]
    };
    let table = |key: &str, value: Value| Value::Table(BTreeMap::from([(key.to_owned(), value)]));
    let text = |text: &str| Value::Text(text.to_owned());
    let flit = Value::Table(BTreeMap::from([
        (
            "build-system".to_owned(),
            table("build-backend", text("flit_core.buildapi")),
        ),
        (
            "tool".to_owned(),
            table("flit", table("module", table("name", text("mod")))),
        ),
    ]));

    let through = read(&tree("lib/mod.py"));
    let left_out = read(&tree("absent.py"));
    let beside = through.beside(TOP);
    let stands = crate::written::stated(TOP, Some(&flit), &through.standing, &beside);
    let nowhere =
        crate::written::stated(TOP, Some(&flit), &left_out.standing, &left_out.beside(TOP));

    assert_eq!(
        beside,
        [
            Beside::File("README.md".to_owned()),
            Beside::File("mod.py".to_owned()),
            Beside::File("setup.py".to_owned()),
            Beside::Link("setup.cfg".to_owned()),
        ]
    );
    assert_eq!(stands, Reading::Roots(vec![StatedRoot::itself(TOP)]));
    assert_eq!(nowhere, Reading::NotRead);
}
