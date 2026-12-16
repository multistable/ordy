// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the look ahead goes, by hand: which names of a folder it looks
//! at, and which folders it goes down into, by what the folder's read or a
//! memory says stands at each name and by the folders that the index holds
//! paths beneath.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::{At, Held, Reach};
use crate::tree::disk::What;
use crate::tree::fold::Fold;

/// Returns the folder `pkg` as the look ahead is at it, in a tree whose
/// top is `/top`.
fn pkg() -> At {
    At {
        path: b"pkg".to_vec(),
        key: b"pkg".to_vec(),
        place: PathBuf::from("/top/pkg"),
    }
}

/// Returns the names of `pkg`: `.git`, a folder `sub` that the index holds
/// paths beneath, a folder `venv` that it holds none beneath, a file
/// `a.py` and a link `l`.
fn names() -> BTreeMap<Vec<u8>, What> {
    [
        (".git", What::Folder),
        ("sub", What::Folder),
        ("venv", What::Folder),
        ("a.py", What::File),
        ("l", What::Link),
    ]
    .into_iter()
    .map(|(name, what)| (name.as_bytes().to_vec(), what))
    .collect()
}

/// Returns the paths of `at`, as text.
fn paths(at: &[At]) -> Vec<String> {
    at.iter()
        .map(|at| String::from_utf8_lossy(&at.path).into_owned())
        .collect()
}

/// The look ahead looks at every name of a folder that was read, `.git` save, and goes down into none before its look.
///
/// Scenario: the folder `pkg`, read, lists `.git`, `sub`, which the index holds paths beneath, `venv`, `a.py` and `l`; the reach of a repository that folds no name is asked of its names.
///
/// Expected behavior:
/// - the names looked at are `pkg/a.py`, `pkg/l`, `pkg/sub` and `pkg/venv`, in the order of their names;
/// - no folder is gone down into before its look.
#[test]
fn the_look_ahead_looks_at_every_name_of_a_folder_read_save_git() {
    let tracked = BTreeSet::from([b"pkg".to_vec(), b"pkg/sub".to_vec()]);
    let reach = Reach {
        fold: Fold::default(),
        tracked: &tracked,
    };

    let (looked_at, below) = reach.names(&pkg(), &names(), Held::Read);

    assert_eq!(
        paths(&looked_at),
        ["pkg/a.py", "pkg/l", "pkg/sub", "pkg/venv"]
    );
    assert!(below.is_empty());
}

/// The look ahead looks at no name of a folder taken from a memory, and goes down into each of its folders that the index holds paths beneath.
///
/// Scenario: the folder `pkg`, taken from a memory, lists the same names; the reach of a repository that folds no name is asked of them.
///
/// Expected behavior:
/// - no name is looked at;
/// - `pkg/sub` alone is gone down into: not `venv`, which the index holds nothing beneath, nor `.git`.
#[test]
fn the_look_ahead_looks_at_no_name_of_a_remembered_folder_and_goes_down_its_folders_of_the_index() {
    let tracked = BTreeSet::from([b"pkg".to_vec(), b"pkg/sub".to_vec(), b"pkg/.git".to_vec()]);
    let reach = Reach {
        fold: Fold::default(),
        tracked: &tracked,
    };

    let (looked_at, below) = reach.names(&pkg(), &names(), Held::Remembered);

    assert!(looked_at.is_empty());
    assert_eq!(paths(&below), ["pkg/sub"]);
}

/// The look ahead goes down into a name that it looked at only where a folder stands there and the index holds paths beneath it, by the path folded.
///
/// Scenario: in a repository that folds case, whose index holds paths beneath `pkg/sub`, the names `Sub` and `venv` of the read folder `pkg` are asked of, each where the look found a folder and where it found a link or a file.
///
/// Expected behavior:
/// - `pkg/Sub` is gone down into where a folder stands there, and not where a link does;
/// - `pkg/venv` is gone down into in neither case.
#[test]
fn the_look_ahead_goes_down_a_folder_looked_at_where_the_index_holds_paths_beneath_its_folded_path()
{
    let tracked = BTreeSet::from([b"pkg".to_vec(), b"pkg/sub".to_vec()]);
    let reach = Reach {
        fold: Fold {
            case: true,
            composed: false,
        },
        tracked: &tracked,
    };
    let at = |name: &str| reach.at(&pkg(), name.as_bytes()).unwrap();

    assert!(reach.goes_down(&at("Sub"), What::Folder));
    assert!(!reach.goes_down(&at("Sub"), What::Link));
    assert!(!reach.goes_down(&at("venv"), What::Folder));
    assert!(!reach.goes_down(&at("venv"), What::File));
}
