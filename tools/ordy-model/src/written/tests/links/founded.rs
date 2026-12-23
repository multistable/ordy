// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of which file founds a project, what stands beside a project's file and what stands as text, where a name or a path only comes near, each against a statement of 1.15, 1.18, 1.31 or 1.75 to 1.78 of `docs/spec/graph.md`, on a tree small enough to read by hand.

use super::super::{lists, project};
use super::{file, link};
use crate::written::{Beside, Entry, Root, Source, Stands, States, TOP, held};

/// Only a file named `pyproject.toml`, whole, founds a project or is kept as passed over: a name that ends so does neither (1.15, 1.75, 1.76).
///
/// Scenario: a tree lists `lib/pyproject.toml`, `tools/my-pyproject.toml`, whose name ends as a project's file is named, `conf/pyproject.toml.bak`, whose name begins so, and the link `vend/my-pyproject.toml`, to `../lib/pyproject.toml`. It is read as a codebase.
///
/// Expected behavior:
/// - the projects are the top and `lib`, and no other folder;
/// - nothing is kept as passed over.
#[test]
fn only_a_file_named_pyproject_toml_whole_founds_a_project() {
    let tree = [
        file("lib/pyproject.toml"),
        file("tools/my-pyproject.toml"),
        file("conf/pyproject.toml.bak"),
        link("vend/my-pyproject.toml", "../lib/pyproject.toml"),
    ];

    let read = held(&tree).expect("the entries are a tree's");

    assert_eq!(read.projects, [TOP, "lib"]);
    assert_eq!(read.passed_over, []);
}

/// A link that is left out as leading outside, or as a loop, stands beside a project's file as a link, as one that leads to nothing does (1.31, 1.78).
///
/// Scenario: a tree lists `pyproject.toml` and, at the top, the links `away.cfg`, to `/etc/away.cfg`, outside the tree, `gone.cfg`, to `absent.cfg`, which the tree does not hold, and `round.cfg`, to itself. What stands beside the top's file is asked.
///
/// Expected behavior:
/// - beside the top's file stand the three links, `away.cfg`, `gone.cfg` and `round.cfg`, each as a link, and no file.
#[test]
fn a_link_left_out_as_leading_outside_or_as_a_loop_stands_beside_a_project_s_file_as_a_link() {
    let tree = [
        file("pyproject.toml"),
        link("away.cfg", "/etc/away.cfg"),
        link("gone.cfg", "absent.cfg"),
        link("round.cfg", "round.cfg"),
    ];

    let beside = held(&tree).expect("the entries are a tree's").beside(TOP);

    assert_eq!(
        beside,
        [
            Beside::Link("away.cfg".to_owned()),
            Beside::Link("gone.cfg".to_owned()),
            Beside::Link("round.cfg".to_owned()),
        ]
    );
}

/// A file whose path only begins with the name of a project's folder does not stand beside that project's file (1.31, 1.78).
///
/// Scenario: a tree lists `lib/pyproject.toml` and `lib/setup.py`, and, outside the folder `lib`, the files `lib.cfg`, at the top, and `libx/setup.cfg`, whose paths each begin with `lib`. What stands beside the file of the project `lib` is asked.
///
/// Expected behavior:
/// - beside the file of `lib` stands the file `setup.py` alone.
#[test]
fn a_file_whose_path_only_begins_with_a_project_s_folder_does_not_stand_beside_its_file() {
    let tree = [
        file("lib/pyproject.toml"),
        file("lib/setup.py"),
        file("lib.cfg"),
        file("libx/setup.cfg"),
    ];

    let beside = held(&tree).expect("the entries are a tree's").beside("lib");

    assert_eq!(beside, [Beside::File("setup.py".to_owned())]);
}

/// A file whose path is no text does not stand among the paths that a project's file is read against (1.78).
///
/// Scenario: a tree lists `notes.txt` and a file `odd\xff.txt`, named by a byte that is no UTF-8. It is read as a codebase.
///
/// Expected behavior:
/// - the paths that stand as text are `notes.txt` alone.
#[test]
fn a_path_that_is_no_text_does_not_stand_as_text() {
    let odd = Entry {
        path: b"odd\xff.txt".to_vec(),
        stands: Stands::File,
    };
    let tree = [file("notes.txt"), odd];

    let read = held(&tree).expect("the entries are a tree's");

    assert_eq!(read.standing, ["notes.txt"]);
}

/// A project's folder `src` is inferred as a root after its own folder where that is a link that is read through and a file stands under it, and its own folder alone where the link is left out (1.18, 1.56, 1.78).
///
/// Scenario: a tree lists `lib/core.py` and the link `src`, first to `lib`, which is read through, so that `src/core.py` stands, and then to `/opt/src`, outside the tree. Each time the roots are found for the top, whose file states nothing.
///
/// Expected behavior:
/// - with the link read through, the roots are the top's own folder and then `src`, inferred;
/// - with the link left out, the one root is the top's own folder, inferred.
#[test]
fn a_project_s_inferred_src_at_a_link_is_its_root_only_where_the_link_is_read_through() {
    let rooted = |target: &str| {
        let read =
            held(&[file("lib/core.py"), link("src", target)]).expect("the entries are a tree's");
        lists(&read.files, &[], &[project(TOP, States::Nothing)])
            .expect("the project gives a root")
            .roots
    };
    let inferred = |folder: &str| Root {
        folder: folder.to_owned(),
        source: Source::Inferred,
    };

    let through = rooted("lib");
    let left_out = rooted("/opt/src");

    assert_eq!(through, [inferred(TOP), inferred("src")]);
    assert_eq!(left_out, [inferred(TOP)]);
}
