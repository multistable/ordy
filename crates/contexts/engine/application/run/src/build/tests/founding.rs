// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which `pyproject.toml` founds a project where links stand: one is taken by its name at the path at which it stands, one at a path through a link is listed only where its path and the path that lists its file are text, and a project's inferred `src` may be a link (1.18, 1.75, 1.76 and 1.78 of `docs/spec/graph.md`; 9.10 and 9.11 of `docs/spec/profile.md`).

use ports::{MemoryParser, MemoryProjects, MemoryTree, Reading, Revision};

use super::{NO_CACHE, at, blank, profile_of};
use crate::build::{Threads, read};
use crate::profile::{Project, Root, Source};

/// Returns the roots `folders`, each inferred.
fn inferred(folders: &[&str]) -> Vec<Root> {
    folders
        .iter()
        .map(|folder| Root {
            folder: (*folder).to_owned(),
            source: Source::Inferred,
        })
        .collect()
}

/// A `pyproject.toml` is taken by its name at the path at which it stands, whatever the file whose bytes it holds is named.
///
/// Scenario: a tree holds `app.py`, `conf/other.toml` and `lib/pyproject.toml`, and the links `pyproject.toml`, to `conf/other.toml`, and `lib/conf.toml`, to `pyproject.toml` beside it.
///
/// Expected behavior:
/// - the one file kept as standing at a path through a link is `pyproject.toml`, with `conf/other.toml`, and `lib/conf.toml`, which holds the bytes of a `pyproject.toml`, is not kept;
/// - the one project read is `lib`, and no link is left out.
#[test]
fn a_pyproject_toml_is_taken_by_its_name_at_the_link_and_not_by_its_file_s() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"app.py"), "x = 1\n")
        .and_then(|tree| tree.with_file(at(b"conf/other.toml"), "[other]\n"))
        .and_then(|tree| tree.with_file(at(b"lib/pyproject.toml"), "[lib]\n"))
        .and_then(|tree| tree.with_link(at(b"pyproject.toml"), "conf/other.toml"))
        .and_then(|tree| tree.with_link(at(b"lib/conf.toml"), "pyproject.toml"))
        .unwrap();
    let projects = MemoryProjects::new().with(b"[lib]\n", Reading::Nothing);

    let read = read(
        &tree,
        &MemoryParser::new(blank()),
        &projects,
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    assert_eq!(
        read.unfounded,
        [(at(b"pyproject.toml"), at(b"conf/other.toml"))]
    );
    let folders: Vec<&str> = read
        .projects
        .iter()
        .map(|project| project.folder.as_str())
        .collect();
    assert_eq!(folders, ["lib"]);
    assert_eq!(read.left_out.links(), []);
}

/// A `pyproject.toml` at a path through a link is listed nowhere in the profile where its own path, or the path at which the tree lists its file, is no text.
///
/// Scenario: a tree holds `app.py`, `conf/pyproject.toml`, and `odd\xfe/pyproject.toml`, in a folder named by a byte that is no UTF-8; and the links `l\xff`, named by such a byte, to the folder `conf`, and `vend`, to the folder `odd\xfe`. It is read and profiled under the roots inferred.
///
/// Expected behavior:
/// - the codebase as read keeps two files at paths through links: `l\xff/pyproject.toml`, with `conf/pyproject.toml`, and `vend/pyproject.toml`, with `odd\xfe/pyproject.toml`;
/// - the profile names nothing as passed over;
/// - its list by project holds the top, with no file, and `conf/pyproject.toml`, each with its inferred root, and no other entry.
#[test]
fn a_pyproject_toml_through_a_link_is_listed_nowhere_where_a_path_of_it_is_no_text() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"app.py"), "x = 1\n")
        .and_then(|tree| tree.with_file(at(b"conf/pyproject.toml"), "[conf]\n"))
        .and_then(|tree| tree.with_file(at(b"odd\xfe/pyproject.toml"), "[odd]\n"))
        .and_then(|tree| tree.with_link(at(b"l\xff"), "conf"))
        .and_then(|tree| tree.with_link(at(b"vend"), &b"odd\xfe"[..]))
        .unwrap();
    let projects = MemoryProjects::new().with(b"[conf]\n", Reading::Nothing);

    let read = read(
        &tree,
        &MemoryParser::new(blank()),
        &projects,
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();
    let profile = profile_of(&read, &[]).unwrap();

    assert_eq!(
        read.unfounded,
        [
            (at(b"l\xff/pyproject.toml"), at(b"conf/pyproject.toml")),
            (at(b"vend/pyproject.toml"), at(b"odd\xfe/pyproject.toml"))
        ]
    );
    assert_eq!(profile.roots().passed(), []);
    let entry = |file: Option<&str>, folder: &str| Project {
        file: file.map(str::to_owned),
        used: inferred(&[folder]),
        dropped: Vec::new(),
        why: None,
    };
    assert_eq!(
        profile.roots().by_project(),
        [entry(None, "."), entry(Some("conf/pyproject.toml"), "conf")]
    );
}

/// A project's inferred roots are its own folder, then its folder `src` where that is a link that is read through and a file stands under it; its own folder alone where the link is left out.
///
/// Scenario: a tree holds `lib/core.py` and the link `src`: once to the folder `lib`, and once to `/opt/src`, outside the tree. Each is read and profiled under the roots inferred.
///
/// Expected behavior:
/// - where the link is read through, the roots are the top and `src`, inferred, and the codebase's files are `lib/core.py` and `src/core.py`;
/// - where it is left out, the one root is the top, inferred, and the one file is `lib/core.py`.
#[test]
fn a_project_s_inferred_src_at_a_link_is_a_root_only_where_the_link_is_read_through() {
    let rooted = |target: &str| {
        let tree = MemoryTree::new(Revision::Working)
            .with_file(at(b"lib/core.py"), "x = 1\n")
            .and_then(|tree| tree.with_link(at(b"src"), target))
            .unwrap();
        let read = read(
            &tree,
            &MemoryParser::new(blank()),
            &MemoryProjects::new(),
            Threads::ONE,
            NO_CACHE,
        )
        .unwrap();
        let profile = profile_of(&read, &[]).unwrap();
        let files: Vec<String> = read.files.iter().map(|(path, _)| path.clone()).collect();
        (profile.roots().used().to_vec(), files)
    };

    let through = rooted("lib");
    let left = rooted("/opt/src");

    assert_eq!(
        through,
        (
            inferred(&[".", "src"]),
            vec!["lib/core.py".to_owned(), "src/core.py".to_owned()]
        )
    );
    assert_eq!(left, (inferred(&["."]), vec!["lib/core.py".to_owned()]));
}
