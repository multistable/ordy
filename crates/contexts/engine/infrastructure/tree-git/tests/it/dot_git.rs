// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stands as a folder's `.git`, decided by what git reads of it, and
//! how the folder, and a folder beneath it, is then answered.

use std::path::{Path, PathBuf};

use ordy_tree_git::Repositories;
use ports::{TreeError, WorkingTrees as _};
use ports_suite::tree::{Folder, Prepared};

use crate::git::{checkout, git, repository};
use crate::room::{Locked, room};

/// Names one way in which a `.git` stands in a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// No entry of that name.
    Nothing,
    /// A link that leads to a place where nothing stands.
    LeadsNowhere,
    /// A link that leads to a name of 300 letters, which every system says
    /// is too long, and which the folder holds as its `.git`.
    LeadsPastTheLimit,
    /// A link that leads to the folder above, which holds no repository's
    /// own folder: inside a repository, its top.
    LeadsAbove,
    /// A repository's own folder at the mode `100`: git reads what it
    /// holds, and its names cannot be listed.
    ReadAndNotListed,
    /// A repository's own folder at the mode `000`.
    Closed,
    /// A repository's own folder at the mode `600`, which can be listed
    /// and not entered.
    ListedAndNotEntered,
    /// A repository's own folder at the mode `400`.
    ReadByItsOwner,
    /// A repository's own folder at the mode `644`.
    ReadByAll,
    /// A repository's own folder whose `HEAD` is at the mode `000`.
    HeadClosed,
    /// A file that names a folder at the mode `000`, as a linked working
    /// tree's does.
    NamesAClosedFolder,
    /// A repository's own folder whose `objects` is at the mode `000`.
    ObjectsClosed,
    /// A file that names a linked working tree's own folder, whose
    /// `commondir` is at the mode `000`.
    CommonClosed,
    /// An empty folder.
    Empty,
    /// A folder that holds a `HEAD` and nothing else of a repository.
    HeadAlone,
    /// A file that names a folder that is not there.
    NamesNothing,
    /// A file that names a folder of 300 letters, longer than any system
    /// names, which names nothing.
    NamesPastTheLimit,
    /// A file that names a file.
    NamesAFile,
    /// A file that names nothing, in no form that git reads.
    NotAGitFile,
}

/// Names how a folder is answered, by what stands as its `.git`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    /// It is the top of no repository: what stands above it answers.
    Above,
    /// It is a repository's top.
    ATop,
    /// Whether it is a repository's top is not known.
    NotKnown,
    /// It is the top of a repository that the library cannot open: the
    /// folder is unreadable, and a folder beneath it lies inside it.
    Unopened,
    /// Whether it is a repository's top is not known, since the system
    /// will not say what its `.git`, which it holds, leads to: the folder
    /// is unreadable, by its own name, and so is each folder beneath it.
    Unreached,
}

impl Stands {
    /// Every way, with a name for its folder.
    const ALL: [(Self, &'static str); 19] = [
        (Self::Nothing, "nothing"),
        (Self::LeadsNowhere, "leads-nowhere"),
        (Self::LeadsPastTheLimit, "leads-past-the-limit"),
        (Self::LeadsAbove, "leads-above"),
        (Self::ReadAndNotListed, "read-and-not-listed"),
        (Self::Closed, "closed"),
        (Self::ListedAndNotEntered, "listed-and-not-entered"),
        (Self::ReadByItsOwner, "read-by-its-owner"),
        (Self::ReadByAll, "read-by-all"),
        (Self::HeadClosed, "head-closed"),
        (Self::NamesAClosedFolder, "names-a-closed-folder"),
        (Self::ObjectsClosed, "objects-closed"),
        (Self::CommonClosed, "common-closed"),
        (Self::Empty, "empty"),
        (Self::HeadAlone, "head-alone"),
        (Self::NamesNothing, "names-nothing"),
        (Self::NamesPastTheLimit, "names-past-the-limit"),
        (Self::NamesAFile, "names-a-file"),
        (Self::NotAGitFile, "not-a-git-file"),
    ];

    /// Returns how a folder whose `.git` stands so is answered: by what
    /// git reads of it, but where its `commondir` cannot be read, which
    /// git refuses and the library takes for no repository.
    const fn answer(self) -> Answer {
        match self {
            Self::Nothing
            | Self::LeadsNowhere
            | Self::LeadsAbove
            | Self::Empty
            | Self::HeadAlone
            | Self::NamesNothing
            | Self::NamesPastTheLimit
            | Self::NamesAFile
            | Self::NotAGitFile
            | Self::CommonClosed => Answer::Above,
            Self::ReadAndNotListed => Answer::ATop,
            Self::Closed
            | Self::ListedAndNotEntered
            | Self::ReadByItsOwner
            | Self::ReadByAll
            | Self::HeadClosed
            | Self::NamesAClosedFolder => Answer::NotKnown,
            Self::ObjectsClosed => Answer::Unopened,
            Self::LeadsPastTheLimit => Answer::Unreached,
        }
    }

    /// Makes the `.git` of `subject` stand in this way, as the user whose
    /// home is `home`, and returns the place whose mode is then to refuse
    /// the test's user, with that mode, where the way has one.
    fn made(self, home: &Path, subject: &Path) -> std::io::Result<Option<(PathBuf, u32)>> {
        let own = subject.join(".git");
        let of_a_repository = |place: PathBuf, mode: u32| {
            repository(home, subject);
            Ok(Some((place, mode)))
        };
        match self {
            Self::Nothing => Ok(None),
            Self::LeadsNowhere => std::os::unix::fs::symlink("/no/such/place", own).map(|()| None),
            Self::LeadsPastTheLimit => {
                std::os::unix::fs::symlink("n".repeat(300), own).map(|()| None)
            }
            Self::LeadsAbove => std::os::unix::fs::symlink("..", own).map(|()| None),
            Self::ReadAndNotListed => of_a_repository(own, 0o100),
            Self::Closed => of_a_repository(own, 0o000),
            Self::ListedAndNotEntered => of_a_repository(own, 0o600),
            Self::ReadByItsOwner => of_a_repository(own, 0o400),
            Self::ReadByAll => of_a_repository(own, 0o644),
            Self::HeadClosed => of_a_repository(own.join("HEAD"), 0o000),
            Self::NamesAClosedFolder => {
                let named = subject.join("named");
                std::fs::create_dir(&named)?;
                std::fs::write(own, format!("gitdir: {}\n", named.display()))?;
                Ok(Some((named, 0o000)))
            }
            Self::ObjectsClosed => of_a_repository(own.join("objects"), 0o000),
            Self::CommonClosed => {
                let words = [
                    "init",
                    "--quiet",
                    "--bare",
                    "--initial-branch",
                    "main",
                    "common",
                ];
                let _ = git(home, subject, &words);
                let named = subject.join("named");
                std::fs::create_dir(&named)?;
                std::fs::write(named.join("HEAD"), "ref: refs/heads/main\n")?;
                std::fs::write(named.join("commondir"), "../common\n")?;
                std::fs::write(named.join("gitdir"), format!("{}\n", own.display()))?;
                std::fs::write(own, format!("gitdir: {}\n", named.display()))?;
                Ok(Some((named.join("commondir"), 0o000)))
            }
            Self::Empty => std::fs::create_dir(own).map(|()| None),
            Self::HeadAlone => {
                std::fs::create_dir(&own)?;
                std::fs::write(own.join("HEAD"), "ref: refs/heads/main\n").map(|()| None)
            }
            Self::NamesNothing => std::fs::write(own, "gitdir: /no/such/folder\n").map(|()| None),
            Self::NamesPastTheLimit => {
                let named = subject.join("n".repeat(300));
                std::fs::write(own, format!("gitdir: {}\n", named.display())).map(|()| None)
            }
            Self::NamesAFile => {
                let named = subject.join("named");
                std::fs::write(&named, "a file\n")?;
                std::fs::write(own, format!("gitdir: {}\n", named.display())).map(|()| None)
            }
            Self::NotAGitFile => std::fs::write(own, "no folder is named here\n").map(|()| None),
        }
    }
}

/// Says how a folder was answered, with the system's own words left out.
#[derive(Debug, PartialEq, Eq)]
enum Told {
    /// Its working tree was given.
    Given,
    /// It lies inside the repository whose top this is.
    Inside(String),
    /// It lies inside no repository.
    InsideNone,
    /// This could not be read.
    Unreadable(String),
    /// Anything else, or another folder than the one given.
    Other(String),
}

/// Returns how the working tree at `given` is answered.
fn told(given: &Path) -> Told {
    let asked = given.display().to_string();
    match Repositories.working_tree(given) {
        Ok(_) => Told::Given,
        Err(TreeError::InsideRepository { folder, top, .. }) if folder == asked => {
            Told::Inside(top)
        }
        Err(TreeError::NoRepository { folder }) if folder == asked => Told::InsideNone,
        Err(TreeError::Unreadable { what, .. }) => Told::Unreadable(what),
        Err(other) => Told::Other(other.to_string()),
    }
}

/// Returns how a folder is answered that is the top of no repository and
/// stands beneath `above`, the top of the nearest repository above it,
/// where there is one.
fn by_what_stands_above(above: Option<&Path>) -> Told {
    above.map_or(Told::InsideNone, |top| {
        Told::Inside(top.display().to_string())
    })
}

/// A folder is answered by what git reads of its `.git`, at the folder and beneath it, inside a repository and inside none that the test made.
///
/// Scenario: the members are nineteen ways in which a `.git` stands in a folder, each made twice: in a folder inside a repository that the test made, and in a folder inside none that it made, above which stands whatever holds cargo's folder for a test's files, the checkout that the tests run in where there is one. The ways: no `.git`; a link that leads nowhere; a link that leads to a name of 300 letters, which every system says is too long; a link to the folder above, which is the top of the repository that the test made where the folder stands inside it; a repository's own folder at the mode `100`, which git reads and which cannot be listed; one at the mode `000`; one at each of the modes `600`, `400` and `644`, which can be listed and not entered; one whose `HEAD` is at the mode `000`; a file that names a folder at the mode `000`; a repository's own folder whose `objects` is at the mode `000`; a file that names a linked working tree's own folder, whose `commondir` is at the mode `000`; an empty folder; a folder that holds a `HEAD` and nothing else of a repository; a file that names a folder that is not there; a file that names a folder of 300 letters, longer than any system names; a file that names a file; and a file that names nothing in a form that git reads. Each folder is asked for its working tree, and so are the folder one beneath it and the folder two beneath it.
///
/// Expected behavior:
/// - a folder at the mode `000` is one that the test's user cannot list;
/// - with no `.git`, a link that leads nowhere, a link to the folder above, an empty folder, a folder with a `HEAD` alone, a file that names nothing or a folder of 300 letters, a file or no folder in git's form, or a file that names a linked working tree's folder whose `commondir` cannot be read, which git refuses, the folder and the two beneath it are answered by what stands above: as inside the repository that the test made, with its top, or, in the folder inside none, as inside the nearest repository above cargo's folder, or as inside no repository where none stands there;
/// - with the folder at the mode `100`, the folder's working tree is given, and the two beneath it are refused as inside a repository, with that folder as its top;
/// - with the folder at the mode `000`, `600`, `400` or `644`, the `HEAD` at the mode `000`, or the file that names a folder at the mode `000`, the folder and the two beneath it are refused as unreadable, and the refusal names the repository by that folder;
/// - with `objects` at the mode `000`, the folder is refused as unreadable, and the refusal names the repository by that folder, and the two beneath it are refused as inside a repository, with that folder as its top;
/// - with the link to a name of 300 letters, which the folder holds, the folder and the two beneath it are refused as unreadable, and the refusal names that folder, where git, which takes the link for no repository, answers by what stands above.
#[test]
fn a_folder_is_answered_by_what_git_reads_of_its_git_at_the_folder_and_beneath_it() {
    let outer = checkout(
        room(),
        "dot-git-inside",
        &Prepared::new().file("a.py", "a = 1\n"),
    );
    let free = Folder::fresh(room(), "dot-git-inside-none");
    let above_the_room = room().ancestors().find(|place| place.join(".git").exists());
    let placed = [
        (outer.path(), Some(outer.path())),
        (free.path(), above_the_room),
    ];

    for (base, above) in placed {
        for (stands, name) in Stands::ALL {
            let subject = base.join(name);
            std::fs::create_dir_all(subject.join("a/b")).expect("the folders are made");
            let refusing = stands
                .made(outer.home(), &subject)
                .expect("the `.git` is made");
            let _locked = refusing
                .as_ref()
                .map(|(place, mode)| Locked::at(place, *mode).expect("the mode is set"));
            let named = format!("The repository `{}`", subject.display());
            let listed = std::fs::read_dir(subject.join(".git")).is_ok();
            let given = [subject.clone(), subject.join("a"), subject.join("a/b")];

            let answers = given.each_ref().map(|given| told(given));

            assert!(stands != Stands::Closed || !listed, "{name}");
            for (depth, answer) in answers.into_iter().enumerate() {
                let expected = match (stands.answer(), depth) {
                    (Answer::Above, _) => by_what_stands_above(above),
                    (Answer::ATop, 0) => Told::Given,
                    (Answer::NotKnown, _) | (Answer::Unopened, 0) => {
                        Told::Unreadable(named.clone())
                    }
                    (Answer::ATop | Answer::Unopened, _) => {
                        Told::Inside(subject.display().to_string())
                    }
                    (Answer::Unreached, _) => {
                        Told::Unreadable(format!("The folder `{}`", subject.display()))
                    }
                };
                assert_eq!(answer, expected, "{name}, {depth} beneath");
            }
        }
    }
}
