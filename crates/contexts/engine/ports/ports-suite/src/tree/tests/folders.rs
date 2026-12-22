// SPDX-License-Identifier: MIT OR Apache-2.0
//! The disk that lies, a disk in memory behind one lie at a time, and the
//! lies that the checks of folders, of what holds a folder and of a name
//! past a disk's limit must find. Each disk holds the suite's
//! head at `/srv/code`, and in its history as the revision `HEAD`, a file
//! at `/srv/code/README.md`, and a folder `/srv/locked` that cannot be
//! read.

use std::path::Path;

use ports::{MemoryFolders, MemoryRevisions, MemoryTree, Revision, TreeError, WorkingTrees};

use crate::tree::{
    Prepared, assert_history_holds_from, assert_holds_from, assert_refuses_folders,
    assert_refuses_past_the_limit, assert_stands_at,
};

/// Names the one way in which a planted disk lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    /// It lies in no way.
    None,
    /// It refuses a place where nothing stands as unreadable.
    AbsentAsUnreadable,
    /// It refuses a place where a file stands as no such folder.
    FileAsNoSuchFolder,
    /// It refuses a place beneath a file as not a folder.
    BeneathAFileAsNotAFolder,
    /// It refuses a folder that cannot be read as no such folder.
    UnreadableAsNoSuchFolder,
    /// It refuses a folder at which a tree stands as no such folder.
    RefusesWhatStands,
    /// Its trees say that they are a fixed revision.
    SaysAFixedRevision,
    /// It gives a tree that holds nothing, where one stands that holds
    /// files.
    AnEmptyTree,
    /// It gives the tree, and the history, that hold a folder beneath its
    /// top with an empty path from the top.
    HomeAtTheTop,
    /// It refuses a folder beneath a top, for its tree and for its history,
    /// as an adapter that finds no top does.
    TopOnly,
    /// It refuses a place whose name holds more than 255 bytes as
    /// unreadable, as a system that counts a name's bytes refuses it as too
    /// long: a lie only where its disk is said to take such a name.
    LongNameAsUnreadable,
}

/// A disk in memory that lies in one way.
struct Planted(MemoryFolders, Lie);

/// Returns the disk that every test here is given, lying as `lie` says.
fn planted(lie: Lie) -> Planted {
    let head = Prepared::head()
        .in_memory(Revision::Working)
        .expect("a prepared tree stands in memory");
    let history = MemoryRevisions::new().with(
        "HEAD",
        Prepared::head()
            .in_memory(Revision::Fixed("r2".to_owned()))
            .expect("a prepared tree stands in memory"),
    );
    let honest = MemoryFolders::new()
        .with("/srv/code", head)
        .with_history("/srv/code", history)
        .with_file("/srv/code/README.md")
        .with_unreadable("/srv/locked");
    Planted(honest, lie)
}

impl WorkingTrees for Planted {
    type Tree = MemoryTree;
    type History = ports::MemoryRevisions;

    fn working_tree(&self, folder: &Path) -> Result<MemoryTree, TreeError> {
        let named = folder.display().to_string();
        let unreadable = || TreeError::Unreadable {
            what: named.clone(),
            why: "a lie".to_owned(),
        };
        let bytes = folder.file_name().map_or(0, std::ffi::OsStr::len);
        let above_is_a_file = folder.parent().is_some_and(|above| {
            matches!(
                self.0.working_tree(above),
                Err(TreeError::NotAFolder { .. })
            )
        });
        match (self.0.working_tree(folder), self.1) {
            (Err(TreeError::NoSuchFolder { .. }), Lie::BeneathAFileAsNotAFolder)
                if above_is_a_file =>
            {
                Err(TreeError::NotAFolder { folder: named })
            }
            (Err(TreeError::NoSuchFolder { .. }), Lie::AbsentAsUnreadable) => Err(unreadable()),
            (Err(TreeError::NoSuchFolder { .. }), Lie::LongNameAsUnreadable) if bytes > 255 => {
                Err(unreadable())
            }
            (Err(TreeError::NotAFolder { .. }), Lie::FileAsNoSuchFolder)
            | (Ok(_), Lie::RefusesWhatStands) => Err(TreeError::NoSuchFolder { folder: named }),
            (Err(TreeError::Unreadable { .. }), Lie::UnreadableAsNoSuchFolder) => {
                Err(TreeError::NoSuchFolder { folder: named })
            }
            (Ok(tree), Lie::SaysAFixedRevision) => Ok(tree.at(Revision::Fixed("r2".to_owned()))),
            (Ok(_), Lie::AnEmptyTree) => Ok(MemoryTree::new(Revision::Working)),
            (answer, _) => answer,
        }
    }

    fn holding(&self, folder: &Path) -> Result<(MemoryTree, String), TreeError> {
        match self.1 {
            Lie::HomeAtTheTop => self
                .0
                .holding(folder)
                .map(|(tree, _)| (tree, String::new())),
            Lie::TopOnly => self.working_tree(folder).map(|tree| (tree, String::new())),
            Lie::None
            | Lie::AbsentAsUnreadable
            | Lie::FileAsNoSuchFolder
            | Lie::BeneathAFileAsNotAFolder
            | Lie::UnreadableAsNoSuchFolder
            | Lie::RefusesWhatStands
            | Lie::SaysAFixedRevision
            | Lie::AnEmptyTree
            | Lie::LongNameAsUnreadable => self.0.holding(folder),
        }
    }

    fn history(&self, folder: &Path) -> Result<MemoryRevisions, TreeError> {
        self.0.history(folder)
    }

    fn history_holding(&self, folder: &Path) -> Result<(MemoryRevisions, String), TreeError> {
        match self.1 {
            Lie::HomeAtTheTop => self
                .0
                .history_holding(folder)
                .map(|(history, _)| (history, String::new())),
            Lie::TopOnly => self.history(folder).map(|history| (history, String::new())),
            Lie::None
            | Lie::AbsentAsUnreadable
            | Lie::FileAsNoSuchFolder
            | Lie::BeneathAFileAsNotAFolder
            | Lie::UnreadableAsNoSuchFolder
            | Lie::RefusesWhatStands
            | Lie::SaysAFixedRevision
            | Lie::AnEmptyTree
            | Lie::LongNameAsUnreadable => self.0.history_holding(folder),
        }
    }
}

/// Holds the planted disk to the refusals of what is no readable folder.
fn assert_refused(lie: Lie) {
    assert_refuses_folders(
        &planted(lie),
        Path::new("/srv/absent"),
        Path::new("/srv/code/README.md"),
        Path::new("/srv/locked"),
    );
}

/// A disk that refuses an absent folder as unreadable fails the check of the refusals.
///
/// Scenario: a disk that answers a place where nothing stands as it answers a folder that cannot be read is held to the four refusals.
///
/// Expected behavior:
/// - the check panics where nothing stands.
#[test]
#[should_panic(expected = "where nothing stands")]
fn a_disk_that_refuses_an_absent_folder_as_unreadable_fails_the_check_of_the_refusals() {
    assert_refused(Lie::AbsentAsUnreadable);
}

/// Returns whether the last name of `place` holds more than 255 bytes, which a system that counts a name's bytes refuses as too long.
fn past_255_bytes(place: &Path) -> bool {
    place.file_name().is_some_and(|name| name.len() > 255)
}

/// A disk that answers a name past its limit as absent fails the check of the limit.
///
/// Scenario: a disk that answers a place where nothing stands as no such folder, whatever its name, is held to the check of the limit, in `/srv`, as a disk that refuses a name of more than 255 bytes as too long.
///
/// Expected behavior:
/// - the check panics at the name of 300 letters, which it answers as absent.
#[test]
#[should_panic(expected = "a name of 300 letters, past the disk's limit, is refused as unreadable")]
fn a_disk_that_answers_a_name_past_its_limit_as_absent_fails_the_check_of_the_limit() {
    assert_refuses_past_the_limit(&planted(Lie::None), Path::new("/srv"), &past_255_bytes);
}

/// A disk that refuses a name within its limit as unreadable fails the check of the limit.
///
/// Scenario: a disk that answers a place whose name holds more than 255 bytes as it answers a folder that cannot be read is held to the check of the limit, in `/srv`, as a disk that takes every name.
///
/// Expected behavior:
/// - the check panics at the name of 300 letters, which it refuses as unreadable.
#[test]
#[should_panic(expected = "a name of 300 letters, within the disk's limit, names nothing")]
fn a_disk_that_refuses_a_name_within_its_limit_as_unreadable_fails_the_check_of_the_limit() {
    assert_refuses_past_the_limit(
        &planted(Lie::LongNameAsUnreadable),
        Path::new("/srv"),
        &|_| false,
    );
}

/// A disk that refuses each name past its limit as unreadable passes the check of the limit, and so does one with no limit that answers each as absent.
///
/// Scenario: a disk that answers a place whose name holds more than 255 bytes as it answers a folder that cannot be read is held to the check of the limit, in `/srv`, as a disk that refuses such a name as too long; and the disk with no lie, as a disk that takes every name.
///
/// Expected behavior:
/// - the first refuses the name of 300 letters and the name of 400 bytes as unreadable;
/// - the second refuses each as no such folder, with the folder asked.
#[test]
fn a_disk_that_refuses_each_name_past_its_limit_as_unreadable_passes_the_check_of_the_limit() {
    assert_refuses_past_the_limit(
        &planted(Lie::LongNameAsUnreadable),
        Path::new("/srv"),
        &past_255_bytes,
    );
    assert_refuses_past_the_limit(&planted(Lie::None), Path::new("/srv"), &|_| false);
}

/// A disk that refuses a file as no such folder fails the check of the refusals.
///
/// Scenario: a disk that answers a place where a file stands as it answers one where nothing stands is held to the four refusals.
///
/// Expected behavior:
/// - the check panics where a file stands.
#[test]
#[should_panic(expected = "where a file stands")]
fn a_disk_that_refuses_a_file_as_no_such_folder_fails_the_check_of_the_refusals() {
    assert_refused(Lie::FileAsNoSuchFolder);
}

/// A disk that refuses a place beneath a file as not a folder fails the check of the refusals.
///
/// Scenario: a disk that answers a place beneath a file as it answers the file is held to the four refusals.
///
/// Expected behavior:
/// - the check panics beneath a file.
#[test]
#[should_panic(expected = "beneath a file")]
fn a_disk_that_refuses_a_place_beneath_a_file_as_not_a_folder_fails_the_check_of_the_refusals() {
    assert_refused(Lie::BeneathAFileAsNotAFolder);
}

/// A disk that refuses an unreadable folder as no such folder fails the check of the refusals.
///
/// Scenario: a disk that answers a folder that cannot be read as it answers a place where nothing stands is held to the four refusals.
///
/// Expected behavior:
/// - the check panics where a folder cannot be read.
#[test]
#[should_panic(expected = "where a folder cannot be read")]
fn a_disk_that_refuses_an_unreadable_folder_as_no_such_folder_fails_the_check_of_the_refusals() {
    assert_refused(Lie::UnreadableAsNoSuchFolder);
}

/// A disk that refuses a folder at which a tree stands fails the check of what stands there.
///
/// Scenario: a disk that refuses `/srv/code`, at which the suite's head stands, is held to give it.
///
/// Expected behavior:
/// - the check panics, saying that the working tree at `/srv/code` is given.
#[test]
#[should_panic(expected = "the working tree at /srv/code is given")]
fn a_disk_that_refuses_a_folder_at_which_a_tree_stands_fails_the_check_of_what_stands_there() {
    assert_stands_at(
        &planted(Lie::RefusesWhatStands),
        Path::new("/srv/code"),
        &Prepared::head(),
    );
}

/// A disk whose trees say a fixed revision fails the check of what stands at a folder.
///
/// Scenario: a disk whose tree at `/srv/code` says that it is the fixed revision `r2` is held to give the working tree there.
///
/// Expected behavior:
/// - the check panics, saying that the tree says that it is the working tree.
#[test]
#[should_panic(expected = "the tree says that it is the working tree")]
fn a_disk_whose_trees_say_a_fixed_revision_fails_the_check_of_what_stands_at_a_folder() {
    assert_stands_at(
        &planted(Lie::SaysAFixedRevision),
        Path::new("/srv/code"),
        &Prepared::head(),
    );
}

/// A disk that gives an empty tree where files stand fails the check of what stands at a folder.
///
/// Scenario: a disk that gives, at `/srv/code`, a working tree that holds nothing is held to give the suite's head there.
///
/// Expected behavior:
/// - the check panics, saying that the entries are the prepared ones.
#[test]
#[should_panic(expected = "the entries are the prepared ones")]
fn a_disk_that_gives_an_empty_tree_where_files_stand_fails_the_check_of_what_stands_at_a_folder() {
    assert_stands_at(
        &planted(Lie::AnEmptyTree),
        Path::new("/srv/code"),
        &Prepared::head(),
    );
}

/// A disk that gives a folder beneath a top with an empty path from the top fails the check of what holds a folder.
///
/// Scenario: a disk that gives, from `/srv/code/pkg/sub`, the tree at `/srv/code` with an empty path is held to give it with `pkg/sub`.
///
/// Expected behavior:
/// - the check panics, saying that the folder's path from the top is given.
#[test]
#[should_panic(expected = "the folder's path from the top is given")]
fn a_disk_that_gives_a_folder_beneath_a_top_from_the_top_fails_the_check_of_what_holds_it() {
    assert_holds_from(
        &planted(Lie::HomeAtTheTop),
        Path::new("/srv/code"),
        "pkg/sub",
        &Prepared::head(),
    );
}

/// A disk that finds no top above a folder fails the check of what holds a folder.
///
/// Scenario: a disk that gives only the tree at a folder at which one stands is held to give, from `/srv/code/pkg/sub`, the tree at `/srv/code`.
///
/// Expected behavior:
/// - the check panics, saying that the working tree that holds `/srv/code/pkg/sub` is given.
#[test]
#[should_panic(expected = "the working tree that holds /srv/code/pkg/sub is given")]
fn a_disk_that_finds_no_top_above_a_folder_fails_the_check_of_what_holds_it() {
    assert_holds_from(
        &planted(Lie::TopOnly),
        Path::new("/srv/code"),
        "pkg/sub",
        &Prepared::head(),
    );
}

/// A disk that gives the history that holds a folder beneath a top with an empty path from the top fails the check of the history that holds a folder.
///
/// Scenario: a disk that gives, from `/srv/code/pkg/sub`, the history of the repository at `/srv/code` with an empty path is held to give it with `pkg/sub`.
///
/// Expected behavior:
/// - the check panics, saying that the folder's path from the top is given.
#[test]
#[should_panic(expected = "the folder's path from the top is given")]
fn a_disk_that_gives_a_history_beneath_a_top_from_the_top_fails_the_check_of_what_holds_it() {
    assert_history_holds_from(
        &planted(Lie::HomeAtTheTop),
        (Path::new("/srv/code"), "pkg/sub"),
        "HEAD",
        &Prepared::head(),
    );
}

/// A disk that finds no top above a folder fails the check of the history that holds a folder.
///
/// Scenario: a disk that gives only the history at a folder at which one stands is held to give, from `/srv/code/pkg/sub`, the history at `/srv/code`.
///
/// Expected behavior:
/// - the check panics, saying that the history that holds `/srv/code/pkg/sub` is given.
#[test]
#[should_panic(expected = "the history that holds /srv/code/pkg/sub is given")]
fn a_disk_that_finds_no_top_above_a_folder_fails_the_check_of_the_history_that_holds_it() {
    assert_history_holds_from(
        &planted(Lie::TopOnly),
        (Path::new("/srv/code"), "pkg/sub"),
        "HEAD",
        &Prepared::head(),
    );
}

/// A disk that does not lie gives the history that holds a folder, from its top and from beneath it.
///
/// Scenario: the disk, with no lie, is held to give, from `/srv/code` and from `/srv/code/pkg/sub`, the history whose revision `HEAD` holds the suite's head.
///
/// Expected behavior:
/// - from `/srv/code` the history is given with an empty path from the top, and from `/srv/code/pkg/sub` with `pkg/sub`;
/// - each gives, at `HEAD`, what the suite's head holds.
#[test]
fn a_disk_that_does_not_lie_gives_the_history_that_holds_a_folder() {
    assert_history_holds_from(
        &planted(Lie::None),
        (Path::new("/srv/code"), "pkg/sub"),
        "HEAD",
        &Prepared::head(),
    );
}

/// A disk that does not lie passes the three checks of folders.
///
/// Scenario: the same disk, with no lie, is held to give the suite's head at `/srv/code`, to give it from `/srv/code` and from `/srv/code/pkg/sub`, and to the four refusals.
///
/// Expected behavior:
/// - the working tree at `/srv/code` is given, says that it is the working tree, and holds what the suite's head holds;
/// - from `/srv/code` it is given with an empty path from the top, and from `/srv/code/pkg/sub` with `pkg/sub`;
/// - `/srv/absent` is refused as no such folder, `/srv/code/README.md` as not a folder, `/srv/code/README.md/beneath` as no such folder, and `/srv/locked` as unreadable.
#[test]
fn a_disk_that_does_not_lie_passes_the_three_checks_of_folders() {
    assert_stands_at(
        &planted(Lie::None),
        Path::new("/srv/code"),
        &Prepared::head(),
    );
    assert_holds_from(
        &planted(Lie::None),
        Path::new("/srv/code"),
        "pkg/sub",
        &Prepared::head(),
    );
    assert_refused(Lie::None);
}
