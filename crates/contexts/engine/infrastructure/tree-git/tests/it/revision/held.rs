// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tree at a fixed revision holds, whatever stands on disk, and
//! the ids by which it names its files and itself.

use ordy_tree_git::Repositories;
use ports::{Place, Revision, Revisions, Stamp, Tree, TreePath, WorkingTrees};
use ports_suite::tree::{
    Folder, Prepared, assert_gives, assert_gives_bytes_to_threads, assert_holds, assert_knows_no,
    assert_names_one_revision, assert_refuses,
};

use crate::git::{commit, git};
use crate::room::{opened, room};

/// Returns what `git` says, as text with no line end.
fn said(folder: &Folder, words: &[&str]) -> String {
    String::from_utf8_lossy(&git(folder.home(), folder.path(), words))
        .trim()
        .to_owned()
}

/// Returns the bytes that the hexadecimal `id` spells.
fn bytes_of(id: &str) -> Vec<u8> {
    id.as_bytes()
        .chunks(2)
        .filter_map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect()
}

/// The tree at a revision holds what was recorded, whatever stands on disk or in the index.
///
/// Scenario: the suite's head, eighteen files, four links and two nested repositories, is recorded; then a file that was never recorded is written beside it and every path is taken out of the index; the tree at `HEAD` is asked.
///
/// Expected behavior:
/// - the tree says that it is the revision, by the history's own id, and that its files are held under the id that git gives the revision's tree;
/// - it stands at the repository's own folder, as the system writes it, as its repository and as its tree;
/// - it holds exactly the head, in each thing that the suite checks, and gives the head's bytes to many threads at once;
/// - it refuses each path that it does not hold as no such file, and each link and nested tree as no file.
#[test]
fn the_tree_at_a_revision_holds_what_was_recorded_whatever_stands_on_disk() {
    let folder = crate::git::checkout(room(), "revision-head", &Prepared::head());
    let (id, files) = (
        said(&folder, &["rev-parse", "HEAD"]),
        said(&folder, &["rev-parse", "HEAD^{tree}"]),
    );
    std::fs::write(folder.path().join("never_recorded.py"), "x = 1\n").unwrap();
    let _ = git(
        folder.home(),
        folder.path(),
        &["rm", "-r", "--cached", "--quiet", "."],
    );
    let own = std::fs::canonicalize(folder.path().join(".git")).unwrap();

    let repository = opened(&folder).expect("the folder is a repository");
    let tree = repository.tree("HEAD").expect("the history holds HEAD");

    assert_eq!(tree.revision(), Revision::Fixed(id));
    assert_eq!(tree.files_id(), Some(files));
    assert_eq!(
        tree.place(),
        Some(Place {
            repository: own.clone(),
            tree: own
        })
    );
    assert_gives(&repository, "HEAD", &Prepared::head());
    assert_gives_bytes_to_threads(&tree, &Prepared::head());
    assert_refuses(&tree, &Prepared::head());
}

/// Every name of one revision gives one tree, and a name that names nothing is refused as such.
///
/// Scenario: the suite's base is recorded and tagged `first`; a file is added and recorded again; the tree is asked at `HEAD`, `main`, the second revision's id and its first twelve digits, at `HEAD~1` and `first`, and at `nope`.
///
/// Expected behavior:
/// - the four names of the second revision give one id, one listing and the same bytes, and `HEAD~1` another id;
/// - the tree at `first` holds the base, and the tree at `HEAD~1` says the same id as it;
/// - `nope` is refused as no such revision, with the name asked.
#[test]
fn every_name_of_one_revision_gives_one_tree_and_a_name_of_nothing_is_refused() {
    let folder = crate::git::checkout(room(), "revision-names", &Prepared::base());
    let _ = git(folder.home(), folder.path(), &["tag", "first"]);
    std::fs::write(folder.path().join("added.py"), "added = 1\n").unwrap();
    let second = commit(folder.home(), folder.path(), "a file added");

    let repository = opened(&folder).expect("the folder is a repository");

    assert_names_one_revision(
        &repository,
        &["HEAD", "main", &second, second.get(..12).unwrap()],
        "HEAD~1",
    );
    assert_gives(&repository, "first", &Prepared::base());
    assert_eq!(
        repository.tree("first").map(|tree| tree.revision()),
        repository.tree("HEAD~1").map(|tree| tree.revision())
    );
    assert_knows_no(&repository, "nope");
}

/// A file's token and stamp are the id under which the history holds its bytes, and two revisions of one tree hold their files under one id.
///
/// Scenario: the suite's base is recorded, then recorded again with nothing changed; the trees at `HEAD` and `HEAD~1` are asked for the id of their files, and for the token and the stamp of `pkg/kept.py`; git is asked for the id of that file at `HEAD`.
///
/// Expected behavior:
/// - the two revisions are two, and hold their files under one id;
/// - the token of `pkg/kept.py` is the bytes of the id that git gives it, at each revision;
/// - its stamp is the one that that id makes, at each revision, and is settled at any time.
#[test]
fn a_file_s_token_and_stamp_are_its_id_and_one_tree_holds_its_files_under_one_id() {
    let folder = crate::git::checkout(room(), "revision-ids", &Prepared::base());
    let _ = commit(folder.home(), folder.path(), "nothing changed");
    let id = bytes_of(&said(&folder, &["rev-parse", "HEAD:pkg/kept.py"]));
    let kept = TreePath::new("pkg/kept.py").unwrap();

    let repository = opened(&folder).expect("the folder is a repository");
    let (head, before) = (
        repository.tree("HEAD").unwrap(),
        repository.tree("HEAD~1").unwrap(),
    );

    assert_ne!(head.revision(), before.revision());
    assert_eq!(head.files_id(), before.files_id());
    for tree in [&head, &before] {
        let token = tree.tokens(std::slice::from_ref(&kept)).unwrap();
        assert_eq!(
            token.first().map(|token| token.as_bytes().to_vec()),
            Some(id.clone())
        );
        let stamp = tree.stamp(&kept);
        assert_eq!(stamp, Stamp::held(&id));
        assert!(stamp.is_some_and(|stamp| stamp.settled(i128::MIN + 1, i128::MAX)));
    }
}

/// A repository with no working tree gives the trees of its history.
///
/// Scenario: the suite's head is recorded and cloned with no working tree; the folder of the clone is asked for its history, and its history for the tree at `HEAD`.
///
/// Expected behavior:
/// - the folder gives its history, though it has no working tree;
/// - the tree at `HEAD` holds exactly the head.
#[test]
fn a_repository_with_no_working_tree_gives_the_trees_of_its_history() {
    let folder = crate::git::checkout(room(), "revision-bare-source", &Prepared::head());
    let bare = folder.home().join("bare.git");
    let words = ["clone", "--bare", "--quiet"].map(std::ffi::OsStr::new);
    let words = [&words[..], &[folder.path().as_os_str(), bare.as_os_str()]].concat();
    let _ = git(folder.home(), folder.home(), &words);

    let history = Repositories::default().history(&bare);

    let tree = history.as_ref().map(|history| history.tree("HEAD"));
    assert!(history.is_ok(), "the folder gives its history");
    assert_holds(&tree.unwrap().unwrap(), &Prepared::head());
}
