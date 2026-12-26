// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trees at fixed revisions that a history cannot give: a revision
//! before a history's cut, and one whose objects the repository does not
//! hold, as a clone made with a filter or a folder of objects that lost
//! one does not, and which of two refusals one that also records a path
//! that git refuses is given.

use std::ffi::OsStr;

use ordy_tree_git::Repository;
use ports::{Revisions, Tree, TreeError, TreePath};
use ports_suite::tree::{Folder, Prepared, assert_is_cut};

use super::{recorded, tree_of, written};
use crate::git::{checkout, commit, git};
use crate::room::room;

/// Returns a clone of `folder`, named `name` in its home, made through
/// the protocol of files with `options` and no checkout.
pub(super) fn cloned(folder: &Folder, name: &str, options: &[&str]) -> std::path::PathBuf {
    let into = folder.home().join(name);
    let from = format!("file://{}", folder.path().display());
    let mut words: Vec<&OsStr> = ["clone", "--quiet", "--no-checkout"]
        .map(OsStr::new)
        .to_vec();
    words.extend(options.iter().map(OsStr::new));
    words.extend([OsStr::new(&from), into.as_os_str()]);
    let _ = git(folder.home(), folder.home(), &words);
    into
}

/// Returns the revision that `HEAD` names in `folder`, by its id.
fn head(folder: &Folder) -> String {
    let id = git(folder.home(), folder.path(), &["rev-parse", "HEAD"]);
    String::from_utf8_lossy(&id).trim().to_owned()
}

/// A history cut by a shallow clone gives what it holds, and refuses a revision before the cut as cut.
///
/// Scenario: the suite's base is recorded twice, the second time with a file added, and cloned at a depth of one; the clone is asked for the trees at `HEAD` and at `HEAD~1`.
///
/// Expected behavior:
/// - the tree at `HEAD` is given;
/// - the tree at `HEAD~1` is refused as a cut history refuses, with the name asked.
#[test]
fn a_history_cut_by_a_shallow_clone_refuses_a_revision_before_the_cut_as_cut() {
    let folder = checkout(room(), "revision-cut", &Prepared::base());
    std::fs::write(folder.path().join("added.py"), "added = 1\n").unwrap();
    let _ = commit(folder.home(), folder.path(), "a file added");
    let cut = cloned(&folder, "cut", &["--depth", "1"]);

    let repository = Repository::open(&cut).expect("the clone is a repository");

    assert_is_cut(&repository, "HEAD", "HEAD~1");
}

/// A clone made with no file's bytes refuses its revision as missing objects, naming the least path whose object it lacks, a file's or a link's.
///
/// Scenario: a repository that lets a clone filter its objects records the file `a/x.py` and the links `b/l` and `c/l` to it, and is cloned with no file's bytes and no checkout; the clone is asked for the tree at `HEAD`.
///
/// Expected behavior:
/// - the tree is refused as missing objects, naming the revision by its id and `a/x.py`, the least of the three paths in the tree's order, though the links' targets are read first and the last folder first.
#[test]
fn a_clone_with_no_file_s_bytes_refuses_its_revision_naming_the_least_path_it_lacks() {
    let files = Prepared::new()
        .file("a/x.py", "x = 1\n")
        .link("b/l", "../a/x.py")
        .link("c/l", "../a/x.py");
    let folder = checkout(room(), "revision-thin", &files);
    let _ = git(
        folder.home(),
        folder.path(),
        &["config", "uploadpack.allowFilter", "true"],
    );
    let clone = cloned(&folder, "thin", &["--filter=blob:none"]);

    let refused = Repository::open(clone)
        .expect("the clone is a repository")
        .tree("HEAD")
        .map(|tree| tree.revision());

    assert_eq!(
        refused,
        Err(TreeError::MissingObjects {
            revision: head(&folder),
            path: Some(TreePath::new("a/x.py").unwrap())
        })
    );
}

/// A repository that lost its revision's top tree refuses the revision as missing objects, naming no path.
///
/// Scenario: the suite's base is recorded, and the file that holds the revision's top tree is removed from the repository's objects; the tree at `HEAD` is asked.
///
/// Expected behavior:
/// - it is refused as missing objects, naming the revision by its id and no path.
#[test]
fn a_repository_that_lost_its_top_tree_refuses_the_revision_naming_no_path() {
    let folder = checkout(room(), "revision-lost", &Prepared::base());
    let top = git(folder.home(), folder.path(), &["rev-parse", "HEAD^{tree}"]);
    let top = String::from_utf8_lossy(&top).trim().to_owned();
    let objects = folder.path().join(".git").join("objects");
    let (fanned, file) = top.split_at_checked(2).unwrap();
    std::fs::remove_file(objects.join(fanned).join(file)).unwrap();

    let refused = Repository::open(folder.path())
        .expect("the folder is a repository")
        .tree("HEAD")
        .map(|tree| tree.revision());

    assert_eq!(
        refused,
        Err(TreeError::MissingObjects {
            revision: head(&folder),
            path: None
        })
    );
}

/// A revision that lacks an object and records a path that git refuses is refused for the path, whichever the walk meets first.
///
/// Scenario: a revision written by hand records `a.py`, whose object the repository does not hold, and a folder `z` that holds a folder named `.GIT`; the walk meets `a.py` before `z`. The tree at it is asked; at a second revision that records a file named `.GIT` and `a.py`, the objects of both absent; and at a third that records `a.py` alone.
///
/// Expected behavior:
/// - the first is refused for the path `z/.GIT`, as a repository's own folder, and not as missing objects, though the object of `a.py` is missing too;
/// - the second is refused for the path `.GIT`, whose own object is absent: the path of an entry is judged whether or not the repository holds its object;
/// - the third is refused as missing objects, naming `a.py`.
#[test]
fn a_revision_that_lacks_an_object_and_records_a_refused_path_is_refused_for_the_path() {
    let folder = checkout(room(), "revision-both", &Prepared::base());
    let (home, path) = (folder.home(), folder.path());
    let absent = "0123456789abcdef0123456789abcdef01234567";
    let empty = written(home, path, "tree", &[]);
    let z = written(home, path, "tree", &tree_of(&[("40000", b".GIT", &empty)]));
    let both = written(
        home,
        path,
        "tree",
        &tree_of(&[("100644", b"a.py", absent), ("40000", b"z", &z)]),
    );
    let stray = written(
        home,
        path,
        "tree",
        &tree_of(&[("100644", b".GIT", absent), ("100644", b"a.py", absent)]),
    );
    let lacking = written(home, path, "tree", &tree_of(&[("100644", b"a.py", absent)]));
    let asked = |tree: &str| {
        let revision = recorded(home, path, tree);
        let given = Repository::open(path)
            .expect("the folder is a repository")
            .tree(&revision)
            .map(|tree| tree.revision());
        (revision, given)
    };

    let (revision, refused) = asked(&both);
    assert_eq!(
        refused,
        Err(TreeError::InvalidPath {
            revision,
            path: "z/.GIT".to_owned(),
            why: "a part is named `.git`, a repository's own folder, as some file system reads the name".to_owned(),
        })
    );
    let (revision, refused) = asked(&stray);
    assert_eq!(
        refused,
        Err(TreeError::InvalidPath {
            revision,
            path: ".GIT".to_owned(),
            why: "a part is named `.git`, a repository's own folder, as some file system reads the name".to_owned(),
        })
    );
    let (revision, refused) = asked(&lacking);
    assert_eq!(
        refused,
        Err(TreeError::MissingObjects {
            revision,
            path: Some(TreePath::new("a.py").unwrap())
        })
    );
}
