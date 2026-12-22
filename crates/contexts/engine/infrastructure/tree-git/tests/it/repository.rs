// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is opened as a repository, and what is refused, each in the way
//! that says what to give.

use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

use ordy_tree_git::{Repositories, Repository};
use ports::{Tree as _, TreeError, WorkingTrees as _};
use ports_suite::tree::{
    Folder, Prepared, assert_history_holds_from, assert_holds, assert_holds_from,
    assert_refuses_folders, assert_refuses_past_the_limit, assert_stands_at,
};

use crate::git::{SETTINGS, checkout, commit, git, repository, states};
use crate::room::{Locked, opened, past_the_limit, room, spelled, wide};

/// Returns how the working tree at `folder` is refused.
fn refusal(folder: &Path) -> Result<(), TreeError> {
    Repositories::default().working_tree(folder).map(|_| ())
}

/// The working tree at a folder is given, and what is no folder that can be read is refused, each in its own way.
///
/// Scenario: the suite's head is recorded in a repository; beside it stands a folder at the mode `000`. The working trees at the repository's folder, at a place where nothing stands, at the repository's file `README.md`, beneath that file, and at the folder at the mode `000` are asked, and the working tree and the history that hold the repository's folder and its folder `pkg/sub`.
///
/// Expected behavior:
/// - the folder at the mode `000` is one that the test's user cannot list;
/// - the working tree at the repository's folder is given, says that it is the working tree, and holds what the suite's head holds;
/// - the same tree holds the repository's folder, with an empty path from the top, and `pkg/sub`, with `pkg/sub`;
/// - the repository's history holds both, with the same paths, and gives at `HEAD` what the suite's head holds;
/// - the place where nothing stands is refused as no such folder, with the folder asked;
/// - the file is refused as not a folder, with the folder asked;
/// - the place beneath the file is refused as no such folder, with the folder asked;
/// - the folder at the mode `000` is refused as unreadable.
#[test]
fn the_working_tree_at_a_folder_is_given_and_what_is_no_readable_folder_is_refused() {
    let folder = checkout(room(), "folders-held", &Prepared::head());
    let other = Folder::fresh(room(), "folders-locked");
    let _locked = Locked::at(other.path(), 0o000).expect("the folder's mode is set");
    let trees = Repositories::default();

    assert!(std::fs::read_dir(other.path()).is_err());
    assert_stands_at(&trees, folder.path(), &Prepared::head());
    assert_holds_from(&trees, folder.path(), "pkg/sub", &Prepared::head());
    assert_history_holds_from(
        &trees,
        (folder.path(), "pkg/sub"),
        "HEAD",
        &Prepared::head(),
    );
    assert_refuses_folders(
        &trees,
        &room().join("folders-absent"),
        &folder.path().join("README.md"),
        other.path(),
    );
}

/// A path that the system refuses as too long is a folder that cannot be read, whatever stands there; a name that the system takes, where nothing stands, is no folder.
///
/// Scenario: in a folder made empty, the system is asked what stands at a name of 300 letters, at a name of 200 characters U+0085, 400 bytes, and at a path of 2,100 folders of one letter beneath the folder, each name of which is within the limit; then the suite's check of the limit is asked there of the working trees, told which names the system refuses as too long, and the working tree at the long path is asked for.
///
/// Expected behavior:
/// - the system refuses the name of 300 letters and the long path as too long, and the name of 400 bytes where it counts a name's bytes, and finds nothing there where it counts its UTF-16 units, as macOS does;
/// - each name that the system refuses as too long is refused as unreadable, and the name of 400 bytes, where the system finds nothing there, as no such folder;
/// - the long path is refused as unreadable, by the folder asked, in the words in which the system refuses the test.
#[test]
fn a_path_that_the_system_refuses_as_too_long_is_a_folder_that_cannot_be_read() {
    let folder = Folder::fresh(room(), "folders-past-the-limit");
    let long = folder.path().join("a/".repeat(2_100));
    let said = |at: &Path| std::fs::metadata(at).map(|_| ());
    let bytes = if cfg!(target_os = "macos") {
        std::io::ErrorKind::NotFound
    } else {
        std::io::ErrorKind::InvalidFilename
    };
    let too_long = |at: &Path| {
        said(at).is_err_and(|error| error.kind() == std::io::ErrorKind::InvalidFilename)
    };

    let told = [
        said(&folder.path().join("n".repeat(300))),
        said(&folder.path().join("\u{85}".repeat(200))),
        said(&long),
    ];
    let whole = refusal(&long);

    let kinds = told
        .each_ref()
        .map(|said| said.as_ref().map_err(std::io::Error::kind).copied());
    let refused = Err(std::io::ErrorKind::InvalidFilename);
    assert_eq!(kinds, [refused, Err(bytes), refused]);
    assert_refuses_past_the_limit(&Repositories::default(), folder.path(), &too_long);
    let why = told[2]
        .as_ref()
        .map_or_else(ToString::to_string, |()| String::new());
    let what = format!("The folder `{}`", long.display());
    assert_eq!(whole, Err(TreeError::Unreadable { what, why }));
}

/// A repository whose whole path, through a wide name that stands, passes the system's limit is read by a short way to it, and refused as unreadable by its whole path, never as a folder where nothing stands.
///
/// Scenario: the suite's head is recorded in a repository, which is moved to the end of a chain of folders under a wide name, as many letters `é` as a name of the system holds, each named with 250 letters, until its path through them passes what the system reads as one path. The working tree is asked by the short way to it, through a link in each folder of the chain, and by its whole path; the system is asked what stands at the wide name and at the whole path.
///
/// Expected behavior:
/// - the wide name stands, a folder, and the system says that the whole path is too long;
/// - by the short way, the working tree is given, and holds what the suite's head holds;
/// - by the whole path, it is refused as unreadable, by the folder asked, in the words in which the system refuses the test.
#[test]
fn a_repository_past_the_limit_through_a_wide_name_is_read_by_a_short_way_and_refused_by_its_whole_path()
 {
    let shop = checkout(room(), "folders-wide-shop", &Prepared::head());
    let room_of_it = Folder::fresh(room(), "folders-wide");
    let named = room_of_it.path().join(wide());
    std::fs::create_dir(&named).expect("the folder is made");
    let short = past_the_limit(&named, shop.path()).expect("the repository is moved");
    let whole = spelled(&short);
    let told = std::fs::metadata(&whole).map(|_| ());

    let by_its_whole_path = refusal(&whole);

    assert!(named.is_dir(), "{}", named.display());
    let too_long = told.expect_err("the system reads no path that long");
    assert_eq!(too_long.kind(), std::io::ErrorKind::InvalidFilename);
    assert_stands_at(&Repositories::default(), &short, &Prepared::head());
    let what = format!("The folder `{}`", whole.display());
    let why = too_long.to_string();
    assert_eq!(by_its_whole_path, Err(TreeError::Unreadable { what, why }));
}

/// A folder inside no repository is refused as such.
///
/// Scenario: the root folder of the disk, which holds no repository and has no folder above it, is asked for its working tree.
///
/// Expected behavior:
/// - it is refused as a folder inside no repository, with the folder that was given.
#[test]
fn a_folder_inside_no_repository_is_refused_as_such() {
    let refused = refusal(Path::new("/"));

    assert_eq!(
        refused,
        Err(TreeError::NoRepository {
            folder: "/".to_owned()
        })
    );
}

/// A folder inside a repository that is not its top is refused with the top.
///
/// Scenario: the suite's head is recorded in a repository. The members are three folders inside it: `pkg/sub`, two folders beneath the top; `.git`, the repository's own folder; and `.git/objects`, a folder inside that one.
///
/// Expected behavior:
/// - each is refused as inside a repository, with the folder that was given and the repository's top folder.
#[test]
fn a_folder_inside_a_repository_that_is_not_its_top_is_refused_with_the_top() {
    let folder = checkout(room(), "repository-inside", &Prepared::head());
    for inside in ["pkg/sub", ".git", ".git/objects"] {
        let given = folder.path().join(inside);

        let refused = refusal(&given);

        assert_eq!(
            refused,
            Err(TreeError::InsideRepository {
                folder: given.display().to_string(),
                top: folder.path().display().to_string(),
                resolved: true,
            }),
            "{inside}"
        );
    }
}

/// A repository with no working tree gives none, and says so.
///
/// Scenario: a repository in which the suite's head is recorded is cloned bare. The clone is opened and asked for its working tree, and the working trees at the clone's folder and at its folder `objects` are asked.
///
/// Expected behavior:
/// - the clone opens, and its working tree is refused as a repository with no working tree, with the clone's folder;
/// - the working tree at the clone's folder is refused in the same way;
/// - the working tree at its folder `objects` is refused in the same way, with that folder.
#[test]
fn a_repository_with_no_working_tree_gives_none_and_says_so() {
    let folder = checkout(room(), "repository-bare-origin", &Prepared::head());
    let clone = Folder::fresh(room(), "repository-bare-clone");
    let origin = format!("file://{}", folder.path().display());
    let _ = git(
        folder.home(),
        room(),
        &[
            "clone",
            "--quiet",
            "--bare",
            &origin,
            "repository-bare-clone",
        ],
    );
    let none = |given: &Path| TreeError::NoWorkingTree {
        folder: given.display().to_string(),
    };

    let of_the_clone = opened(&clone)
        .expect("the clone is a repository")
        .working_tree()
        .map(|tree| tree.revision());

    assert_eq!(of_the_clone, Err(none(clone.path())));
    assert_eq!(refusal(clone.path()), Err(none(clone.path())));
    let objects = clone.path().join("objects");
    assert_eq!(refusal(&objects), Err(none(&objects)));
}

/// A repository that cannot be read is refused as unreadable, and never as no repository.
///
/// Scenario: the members are two folders. In the first, one file is recorded in a repository, whose own folder, `.git`, is set to the mode `000`. The second holds a file `.git`, as a linked working tree does, at the mode `000`.
///
/// Expected behavior:
/// - the first's own folder is one that the test's user cannot list, and the second's file one that it cannot read;
/// - each is refused as unreadable, and the refusal names the repository by the folder that was given.
#[test]
fn a_repository_that_cannot_be_read_is_refused_as_unreadable() {
    let one_file = Prepared::new().file("a.py", "a = 1\n");
    let closed = checkout(room(), "repository-closed", &one_file);
    let own = closed.path().join(".git");
    let _locked = Locked::at(&own, 0o000).expect("the folder's mode is set");
    let filed = Folder::fresh(room(), "repository-closed-file");
    let file = filed.path().join(".git");
    std::fs::write(&file, "gitdir: elsewhere\n").expect("the file is written");
    let _closed = Locked::at(&file, 0o000).expect("the file's mode is set");

    assert!(std::fs::read_dir(&own).is_err());
    assert!(std::fs::read(&file).is_err());
    for folder in [&closed, &filed] {
        let refused = refusal(folder.path());

        let named = format!("The repository `{}`", folder.path().display());
        assert!(
            matches!(&refused, Err(TreeError::Unreadable { what, .. }) if *what == named),
            "{refused:?}"
        );
    }
}

/// A folder beneath a repository that cannot be read is refused as unreadable, by the repository's name.
///
/// Scenario: the suite's head is recorded in a repository, whose own folder, `.git`, is then set to the mode `000`. The working tree at its folder `pkg/sub`, two folders beneath the top, is asked.
///
/// Expected behavior:
/// - the repository's own folder is one that the test's user cannot list;
/// - the folder is refused as unreadable, and the refusal names the repository by its top folder: it is never refused as inside no repository, nor as inside one that stands further above.
#[test]
fn a_folder_beneath_a_repository_that_cannot_be_read_is_refused_as_unreadable() {
    let folder = checkout(room(), "repository-closed-above", &Prepared::head());
    let own = folder.path().join(".git");
    let _locked = Locked::at(&own, 0o000).expect("the folder's mode is set");

    let refused = refusal(&folder.path().join("pkg/sub"));

    assert!(std::fs::read_dir(&own).is_err());
    let named = format!("The repository `{}`", folder.path().display());
    assert!(
        matches!(&refused, Err(TreeError::Unreadable { what, .. }) if *what == named),
        "{refused:?}"
    );
}

/// A `.git` that cannot be read above a repository does not refuse what lies inside the repository.
///
/// Scenario: a folder holds a `.git` at the mode `000`, and beneath it stand a repository in which the suite's head is recorded, and a bare clone of it. The working trees at the repository's folder `pkg/sub` and at the bare clone's folder `objects` are asked.
///
/// Expected behavior:
/// - the outer `.git` is one that the test's user cannot list;
/// - the first folder is refused as inside a repository, with the folder that was given and the top of the repository that it lies in;
/// - the second is refused as a repository with no working tree, with the folder that was given: the search for a `.git` that cannot be read ends at the nearest repository, whichever kind it is.
#[test]
fn a_git_that_cannot_be_read_above_a_repository_does_not_refuse_what_lies_inside_it() {
    let outer = Folder::fresh(room(), "repository-closed-outer");
    let own = outer.path().join(".git");
    std::fs::create_dir(&own).expect("the folder is made");
    let inner = checkout(outer.path(), "inner", &Prepared::head());
    let origin = format!("file://{}", inner.path().display());
    let words = ["clone", "--quiet", "--bare", &origin, "bare"];
    let _ = git(inner.home(), outer.path(), &words);
    let _locked = Locked::at(&own, 0o000).expect("the folder's mode is set");
    let (in_the_tree, in_the_bare) = (
        inner.path().join("pkg/sub"),
        outer.path().join("bare/objects"),
    );

    let (first, second) = (refusal(&in_the_tree), refusal(&in_the_bare));

    assert!(std::fs::read_dir(&own).is_err());
    assert_eq!(
        first,
        Err(TreeError::InsideRepository {
            folder: in_the_tree.display().to_string(),
            top: inner.path().display().to_string(),
            resolved: true,
        })
    );
    assert_eq!(
        second,
        Err(TreeError::NoWorkingTree {
            folder: in_the_bare.display().to_string(),
        })
    );
}

/// A folder whose `.git` is no repository is refused by what stands above it.
///
/// Scenario: one file is recorded in a repository. The members are two folders inside it, each with a `.git` that git takes for no repository: `stray/sub`, whose `.git` is an empty folder, and `other`, whose `.git` is a file that names a folder which is not there.
///
/// Expected behavior:
/// - each is refused as inside a repository, with the folder that was given and the top folder of the repository that it lies in: neither is taken for a repository that cannot be read.
#[test]
fn a_folder_whose_git_is_no_repository_is_refused_by_what_stands_above_it() {
    let one_file = Prepared::new().file("a.py", "a = 1\n");
    let folder = checkout(room(), "repository-stray", &one_file);
    let top = folder.path();
    std::fs::create_dir_all(top.join("stray/sub/.git")).expect("the empty folder is made");
    std::fs::create_dir(top.join("other")).expect("the folder is made");
    std::fs::write(top.join("other/.git"), "gitdir: /no/such/folder\n")
        .expect("the file is written");

    for inside in ["stray/sub", "other"] {
        let given = top.join(inside);

        let refused = refusal(&given);

        assert_eq!(
            refused,
            Err(TreeError::InsideRepository {
                folder: given.display().to_string(),
                top: top.display().to_string(),
                resolved: true,
            }),
            "{inside}"
        );
    }
}

/// A folder and the top of the repository that it lies in are written as the tree writes a path: a backslash of a name as two, and a byte that is no UTF-8 as `\x` and its two hexadecimal digits.
///
/// Scenario: the members are two repositories, each with one file recorded in its folder `pkg`: one whose folder is named `back\slash`, and one whose folder's name is the bytes of `odd` and then `0xff`, which no UTF-8 reads, made only where the disk takes such a name (macOS's refuses it). The folder `pkg` of each is opened.
///
/// Expected behavior:
/// - each is refused as inside a repository, with the folder that was given and the top as the system gives it, the name written `back\\slash` and `odd\xff` in each.
#[test]
fn a_folder_and_its_repository_s_top_are_written_as_the_tree_writes_a_path() {
    use std::os::unix::ffi::OsStrExt as _;
    let room = Folder::fresh(room(), "repository-written");
    let home = room.home();
    let resolved = std::fs::canonicalize(room.path()).expect("the room resolves");
    let members: [(&[u8], &str); 2] = [(b"back\\slash", "back\\\\slash"), (b"odd\xff", "odd\\xff")];

    for (name, written) in members {
        let top = room.path().join(OsStr::from_bytes(name));
        match std::fs::create_dir(&top) {
            Ok(()) => {}
            // A disk whose names are text, as macOS's, refuses a name that is no UTF-8.
            Err(_) if std::str::from_utf8(name).is_err() => continue,
            Err(error) => panic!("the folder is made: {error}"),
        }
        std::fs::create_dir(top.join("pkg")).expect("the folder is made");
        std::fs::write(top.join("pkg/a.py"), "a = 1\n").expect("the file is written");
        repository(home, &top);
        let _ = commit(home, &top, "one file");

        let refused = refusal(&top.join("pkg"));

        assert_eq!(
            refused,
            Err(TreeError::InsideRepository {
                folder: format!("{}/{written}/pkg", room.path().display()),
                top: format!("{}/{written}", resolved.display()),
                resolved: true,
            }),
            "{written}"
        );
    }
}

/// A folder above whose `.git` cannot be read is named as the tree writes a path, a backslash of its name as two.
///
/// Scenario: in a folder named `back\slash`, one file is recorded in a repository, whose own folder, `.git`, is then set to the mode `000`. The working tree at its folder `pkg`, beneath the top, is asked.
///
/// Expected behavior:
/// - the repository's own folder is one that the test's user cannot list;
/// - the folder is refused as unreadable, and the refusal names the repository by its top, the name written `back\\slash`.
#[test]
fn a_folder_above_whose_git_cannot_be_read_is_named_as_the_tree_writes_a_path() {
    let room = Folder::fresh(room(), "repository-written-above");
    let home = room.home();
    let top = room.path().join("back\\slash");
    std::fs::create_dir_all(top.join("pkg")).expect("the folders are made");
    std::fs::write(top.join("pkg/a.py"), "a = 1\n").expect("the file is written");
    repository(home, &top);
    let _ = commit(home, &top, "one file");
    let own = top.join(".git");
    let _locked = Locked::at(&own, 0o000).expect("the folder's mode is set");

    let refused = refusal(&top.join("pkg"));

    assert!(std::fs::read_dir(&own).is_err());
    let named = format!("The repository `{}/back\\\\slash`", room.path().display());
    assert!(
        matches!(&refused, Err(TreeError::Unreadable { what, .. }) if *what == named),
        "{refused:?}"
    );
}

/// A repository of another object format is refused by the name of its format, from a linked working tree too.
///
/// Scenario: a repository that git made to name its objects by SHA-256 holds one empty revision, and a second working tree of it is linked in another folder, whose `.git` is a file that names a folder inside the first's. Both folders are opened.
///
/// Expected behavior:
/// - each is refused as unreadable, and the refusal names the repository by the folder that was given, and says `sha256`, and that `sha1` alone is read.
#[test]
fn a_repository_of_another_object_format_is_refused_by_the_name_of_its_format() {
    let folder = Folder::fresh(room(), "repository-sha256");
    let linked = Folder::fresh(room(), "repository-sha256-linked");
    let home = folder.home();
    let _ = git(
        home,
        folder.path(),
        &["init", "--quiet", "--object-format=sha256"],
    );
    states(folder.path(), SETTINGS);
    let _ = commit(home, folder.path(), "one revision");
    let words = [
        OsStr::new("worktree"),
        OsStr::new("add"),
        OsStr::new("--quiet"),
        linked.path().as_os_str(),
    ];
    let _ = git(home, folder.path(), &words);

    for given in [folder.path(), linked.path()] {
        let refused = refusal(given);

        assert_eq!(
            refused,
            Err(TreeError::Unreadable {
                what: format!("The repository `{}`", given.display()),
                why: "its objects are named by `sha256`, and a repository of `sha1` alone is read"
                    .to_owned(),
            })
        );
    }
}

/// A folder that is not absolute is read from where the process stood when it was opened.
///
/// Scenario: the suite's head is recorded in a repository, which is opened by a path that is not absolute: as many climbs as the folder in which the test's process stands has folders above it, and then the repository's path from the root. Its working tree is made, and then the process moves to a folder that lies deeper than the one it stood in, from which the same path names no folder.
///
/// Expected behavior:
/// - the tree holds what the suite's head holds, read after the process moved.
#[test]
fn a_folder_that_is_not_absolute_is_read_from_where_the_process_stood_when_it_was_opened() {
    let folder = checkout(room(), "repository-relative", &Prepared::head());
    let stood = std::env::current_dir().expect("the process stands in a folder");
    let depth = stood
        .components()
        .filter(|part| matches!(part, Component::Normal(_)))
        .count();
    let climb: PathBuf = std::iter::repeat_n("..", depth).collect();
    let deeper: PathBuf = std::iter::repeat_n("deeper", depth).collect();
    let elsewhere = folder.home().join(deeper);
    std::fs::create_dir_all(&elsewhere).expect("the deeper folder is made");
    let from_the_root = folder
        .path()
        .strip_prefix("/")
        .expect("the room's path is absolute");
    let tree = Repository::open(climb.join(from_the_root))
        .expect("the folder is a repository")
        .working_tree()
        .expect("the repository has a working tree");

    std::env::set_current_dir(&elsewhere).expect("the process moves");

    assert_holds(&tree, &Prepared::head());
    std::env::set_current_dir(stood).expect("the process moves back");
}
