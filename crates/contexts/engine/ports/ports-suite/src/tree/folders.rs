// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks of the working trees that stand at folders: what is given
//! at a folder, the working tree and the history that hold a folder, and
//! what is refused where no folder can be read.

use std::path::Path;

use ports::{Revision, Tree, TreeError, WorkingTrees};
use written::Written;

use super::listing::assert_holds;
use super::prepared::Prepared;
use super::revisions::assert_gives;

/// Asserts that `trees` gives, at `folder`, the working tree that
/// `prepared` says. It checks that:
///
/// - the working tree at `folder` is given;
/// - the tree says that it is the working tree;
/// - the tree holds exactly what `prepared` says, in each thing that
///   [`assert_holds`] checks: the order of its entries, the entries
///   themselves, the bytes of its files, and their tokens.
///
/// # Panics
///
/// Where the folder is refused, or the tree fails one of these.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
pub fn assert_stands_at<W: WorkingTrees>(trees: &W, folder: &Path, prepared: &Prepared) {
    let tree = match trees.working_tree(folder) {
        Ok(tree) => tree,
        Err(error) => panic!("the working tree at {} is given: {error}", folder.display()),
    };
    assert_eq!(
        tree.revision(),
        Revision::Working,
        "the tree says that it is the working tree"
    );
    assert_holds(&tree, prepared);
}

/// Asserts that `trees` gives, from `top` and from the folder `beneath`
/// it, the working tree of the repository whose top `top` is, as
/// `prepared` says it. It checks that:
///
/// - from `top`, the tree is given with an empty path from the top;
/// - from the folder at `beneath`, a path from `top` of names joined by
///   `/`, the same tree is given with `beneath` as its path from the top;
/// - each tree says that it is the working tree and holds exactly what
///   `prepared` says, in each thing that [`assert_holds`] checks.
///
/// # Panics
///
/// Where a folder is refused, or a tree or a path fails one of these.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
pub fn assert_holds_from<W: WorkingTrees>(
    trees: &W,
    top: &Path,
    beneath: &str,
    prepared: &Prepared,
) {
    for (folder, home) in [(top.to_path_buf(), ""), (top.join(beneath), beneath)] {
        let (tree, from_top) = match trees.holding(&folder) {
            Ok(held) => held,
            Err(error) => panic!(
                "the working tree that holds {} is given: {error}",
                folder.display()
            ),
        };
        assert_eq!(from_top, home, "the folder's path from the top is given");
        assert_eq!(
            tree.revision(),
            Revision::Working,
            "the tree says that it is the working tree"
        );
        assert_holds(&tree, prepared);
    }
}

/// Asserts that `trees` gives, from `top` and from the folder `beneath`
/// it, the history of the repository whose top `top` is, which gives under
/// `name` the tree that `prepared` says. It checks that:
///
/// - from `top`, the history is given with an empty path from the top;
/// - from the folder at `beneath`, a path from `top` of names joined by
///   `/`, the same history is given with `beneath` as its path from the
///   top;
/// - each history gives the tree at `name`, which holds exactly what
///   `prepared` says, in each thing that [`assert_holds`] checks.
///
/// # Panics
///
/// Where a folder or the name is refused, or a tree or a path fails one of
/// these.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
pub fn assert_history_holds_from<W: WorkingTrees>(
    trees: &W,
    (top, beneath): (&Path, &str),
    name: &str,
    prepared: &Prepared,
) {
    for (folder, home) in [(top.to_path_buf(), ""), (top.join(beneath), beneath)] {
        let (history, from_top) = match trees.history_holding(&folder) {
            Ok(held) => held,
            Err(error) => panic!(
                "the history that holds {} is given: {error}",
                folder.display()
            ),
        };
        assert_eq!(from_top, home, "the folder's path from the top is given");
        assert_gives(&history, name, prepared);
    }
}

/// Asserts that `trees` refuses, each in its own way, what is no folder
/// that it can read. It checks that:
///
/// - the working tree at `absent`, where nothing stands, is refused as no
///   such folder, with the folder asked;
/// - at `file`, where a file stands, it is refused as not a folder, with
///   the folder asked;
/// - at the place `beneath` under `file`, where nothing can stand, it is
///   refused as no such folder, with the folder asked;
/// - at `unreadable`, a folder that is there and that the adapter cannot
///   read, it is refused as unreadable, and in no other way.
///
/// # Panics
///
/// Where a tree is given, or a refusal is another.
pub fn assert_refuses_folders<W: WorkingTrees>(
    trees: &W,
    absent: &Path,
    file: &Path,
    unreadable: &Path,
) {
    let refusal = |folder: &Path| trees.working_tree(folder).map(|tree| tree.revision());
    let named = |folder: &Path| Written(folder.as_os_str().as_encoded_bytes()).to_string();
    assert_eq!(
        refusal(absent),
        Err(TreeError::NoSuchFolder {
            folder: named(absent)
        }),
        "where nothing stands"
    );
    assert_eq!(
        refusal(file),
        Err(TreeError::NotAFolder {
            folder: named(file)
        }),
        "where a file stands"
    );
    let beneath = file.join("beneath");
    assert_eq!(
        refusal(&beneath),
        Err(TreeError::NoSuchFolder {
            folder: named(&beneath)
        }),
        "beneath a file"
    );
    let refused = refusal(unreadable);
    assert!(
        matches!(refused, Err(TreeError::Unreadable { .. })),
        "where a folder cannot be read: {refused:?}"
    );
}

/// Asserts that `trees` refuses a name in `room`, a folder that stands and
/// holds none of them, as unreadable where its disk refuses the name as
/// too long, and never as no such folder, since what stands at a name that
/// the disk will not take is not known; and as no such folder, with the
/// folder asked, where the disk takes the name and nothing stands there.
/// `too_long` says of a place whether its disk refuses it as too long, as
/// the system that the adapter reads says. It checks two names:
///
/// - a name of 300 letters, which every system refuses as too long;
/// - a name of 200 characters U+0085, 400 bytes, which a system that
///   counts a name's bytes, 255 at most, refuses as too long, as Linux
///   does, and which one that counts its UTF-16 units looks up, as macOS
///   does.
///
/// A path too long only as a whole is no member: a system's limit of a
/// whole path is its own to reach, and a disk with none has nothing to
/// refuse.
///
/// # Panics
///
/// Where a tree is given, or a refusal is another.
pub fn assert_refuses_past_the_limit<W: WorkingTrees>(
    trees: &W,
    room: &Path,
    too_long: &dyn Fn(&Path) -> bool,
) {
    let refusal = |folder: &Path| trees.working_tree(folder).map(|tree| tree.revision());
    let named = |folder: &Path| Written(folder.as_os_str().as_encoded_bytes()).to_string();
    let members = [
        ("n".repeat(300), "a name of 300 letters"),
        ("\u{85}".repeat(200), "a name of 400 bytes"),
    ];
    for (name, what) in members {
        let folder = room.join(name);
        let refused = refusal(&folder);
        if too_long(&folder) {
            assert!(
                matches!(refused, Err(TreeError::Unreadable { .. })),
                "{what}, past the disk's limit, is refused as unreadable, never as absent: {refused:?}"
            );
        } else {
            let absent = Err(TreeError::NoSuchFolder {
                folder: named(&folder),
            });
            assert_eq!(
                refused, absent,
                "{what}, within the disk's limit, names nothing"
            );
        }
    }
}
