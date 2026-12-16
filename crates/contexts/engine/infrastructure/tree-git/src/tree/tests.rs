// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is held with no disk: the exclude rules of a listing, as the walk
//! hands them over and asks them, which a disk that folds case cannot be
//! made to show; when a listing opens the repository's objects; the
//! words in which a failure of the library's is said; those of a read
//! that fails once its file is open; and the threads that a listing reads
//! ahead on.

use gix::error::ResultExt as _;
use gix::ignore::Search;

use std::num::NonZeroUsize;

use super::disk::What;
use super::failure::{in_no_words_of_a_file, unreadable};
use super::fold::Fold;
use super::handle::{AHEAD, started};
use super::rules::{Excludes, read_left_off};
use super::walk::Rules;

/// The rules of a folder that the walk has left are asked no longer.
///
/// Scenario: rules that match a name in any case, as a repository that ignores case has them, with none outside the folders and none in the index, are handed the top's rules, which state nothing; then those of the folder `dir`, which name `*.log`; and then those of its sibling `Dir`, which state nothing, as a disk that keeps case apart holds the two. `dir/x.log` is asked while the walk is at `dir`, and `Dir/x.log` once it is at `Dir`.
///
/// Expected behavior:
/// - each folder's rules are taken;
/// - `dir/x.log` is ignored while the walk is at `dir`;
/// - `Dir/x.log` is not ignored once the walk is at `Dir`: the rules of `dir` went when the walk left it.
#[test]
fn the_rules_of_a_folder_that_the_walk_has_left_are_asked_no_longer() {
    let none_in_the_index = |_: &[u8]| Ok(None);
    let any_case = Fold {
        case: true,
        composed: false,
    };
    let mut rules = Excludes::over(&none_in_the_index, &Search::default(), any_case);

    let at_the_top = rules.enter(0, b"", None);
    let at_dir = rules.enter(1, b"dir", Some(b"*.log\n"));
    let in_dir = rules.ignores(b"dir/x.log", What::File);
    let at_its_sibling = rules.enter(1, b"Dir", None);
    let in_its_sibling = rules.ignores(b"Dir/x.log", What::File);

    assert_eq!(
        (at_the_top, at_dir, at_its_sibling),
        (Ok(()), Ok(()), Ok(()))
    );
    assert!(in_dir);
    assert!(!in_its_sibling);
}

/// A failure of the library's is said in the system's own words where the system refused the library something, and otherwise in the adapter's words alone.
///
/// Scenario: the members are three failures as the library gives them, each said with the adapter's words `the library does not read it` for where the system refused nothing. The first carries an error of the system's with its code, that of a permission denied. The second carries an input and output error that has no code of the system's and whose text is a line as a file might hold it. The third is the library's own, of a `.git` file whose text is no `gitdir:` line, and carries no error of the system's.
///
/// Expected behavior:
/// - the first is said in the words that the system has for its code;
/// - the second and the third are said in the adapter's words alone, with nothing of the line.
#[test]
fn a_failure_of_the_library_s_is_said_in_the_system_s_words_or_in_the_adapter_s_alone() {
    let denied = || std::io::Error::from_raw_os_error(13);
    let by_the_system = Err::<(), _>(denied()).or_error();
    let with_no_code = Err::<(), _>(std::io::Error::other("token = a line of a file")).or_error();
    let of_the_library = gix::discover::parse::gitdir(b"token = a line of a file").map(|_| ());
    let otherwise = "the library does not read it";

    let said = [by_the_system, with_no_code, of_the_library].map(|failed| {
        failed
            .err()
            .map(|error| in_no_words_of_a_file(&error, otherwise))
    });

    assert_eq!(
        said,
        [
            Some(denied().to_string()),
            Some(otherwise.to_owned()),
            Some(otherwise.to_owned()),
        ]
    );
}

/// A listing opens the repository's objects only for a folder's rules that a sparse checkout left off the disk, and once however many it asks.
///
/// Scenario: an index holds `a.py` and `pkg/.gitignore` on the disk, and `deep/.gitignore` and `out/.gitignore`, which a sparse checkout left off; the rules of `.gitignore`, `a.py`, `pkg/.gitignore`, `out/.gitignore` and `deep/.gitignore` are asked in turn, of objects whose opening is counted and fails as a folder moved aside does.
///
/// Expected behavior:
/// - the rules of `.gitignore`, `a.py` and `pkg/.gitignore` are none, and no opening is asked for them;
/// - those of `out/.gitignore` and `deep/.gitignore` are each refused, in the system's words for the failed opening;
/// - the objects are asked to open once in all.
#[test]
fn a_listing_opens_the_objects_once_and_only_for_rules_left_off_the_disk() {
    use gix::bstr::ByteSlice as _;
    use gix::index::entry::{Flags, Mode, Stat};

    let kind = gix::hash::Kind::Sha1;
    let mut index = gix::index::State::new(kind);
    for (path, flags) in [
        ("a.py", Flags::empty()),
        ("deep/.gitignore", Flags::SKIP_WORKTREE),
        ("out/.gitignore", Flags::SKIP_WORKTREE),
        ("pkg/.gitignore", Flags::empty()),
    ] {
        let id = gix::ObjectId::null(kind);
        index.dangerously_push_entry(
            Stat::default(),
            id,
            flags,
            Mode::FILE,
            path.as_bytes().as_bstr(),
        );
    }
    index.sort_entries();
    let moved_aside = || std::io::Error::from_raw_os_error(2);
    let opened = std::cell::OnceCell::new();
    let asked = std::cell::Cell::new(0_usize);
    let open = || {
        asked.set(asked.get() + 1);
        Err::<gix::odb::Handle, _>(moved_aside())
    };

    let on_disk = [".gitignore", "a.py", "pkg/.gitignore"]
        .map(|rules| read_left_off(&index, rules.as_bytes(), &opened, open));
    let asked_on_disk = asked.get();
    let left = ["out/.gitignore", "deep/.gitignore"]
        .map(|rules| read_left_off(&index, rules.as_bytes(), &opened, open));

    assert_eq!(on_disk, [Ok(None), Ok(None), Ok(None)]);
    assert_eq!(asked_on_disk, 0, "no opening for rules on the disk");
    let refused = Err(unreadable(
        "The rules of a folder that a sparse checkout left off the disk",
        &moved_aside(),
    ));
    assert_eq!(left, [refused.clone(), refused]);
    assert_eq!(asked.get(), 1, "the objects are asked to open once");
}

/// A read that fails once the file is open is refused in the words of a read of the working tree's file, with none of its bytes.
///
/// Scenario: a file at `pkg/a.py` gives `x = 1` and then fails, for the words `the disk went away`; its whole bytes are asked.
///
/// Expected behavior:
/// - the read is refused as unreadable, what being the file `pkg/a.py` of the working tree and why those words, and no byte is given.
#[cfg(unix)]
#[test]
fn a_read_that_fails_once_the_file_is_open_is_refused_in_the_words_of_a_read() {
    /// Gives `x = 1` once, and then fails.
    struct Failing(bool);
    impl std::io::Read for Failing {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            if self.0 {
                return Err(std::io::Error::other("the disk went away"));
            }
            self.0 = true;
            let given = b"x = 1\n";
            let count = given.len().min(buffer.len());
            buffer[..count].copy_from_slice(&given[..count]);
            Ok(count)
        }
    }
    let path = ports::TreePath::new("pkg/a.py").expect("the path is a path");

    let read = super::working::whole(Failing(false), &path);

    assert_eq!(
        read,
        Err(ports::TreeError::Unreadable {
            what: "The file `pkg/a.py` of the working tree".to_owned(),
            why: "the disk went away".to_owned(),
        })
    );
}

/// A listing reads ahead on no thread of its own at one thread, and otherwise on as many as the tree was made with, [`AHEAD`] at most.
///
/// Scenario: the threads that a listing reads ahead on are started for trees made with 1, 2 and 3 threads, with [`AHEAD`] and with one more.
///
/// Expected behavior:
/// - none is started for one thread;
/// - 2 and 3 are started for 2 and 3;
/// - [`AHEAD`] are started for [`AHEAD`] and for one more.
#[test]
fn a_listing_reads_ahead_on_no_thread_at_one_and_on_at_most_ahead_otherwise() {
    let started_for = |threads: usize| {
        started(NonZeroUsize::new(threads).unwrap()).map(|pool| pool.current_num_threads())
    };

    assert_eq!(started_for(1), None);
    assert_eq!(started_for(2), Some(2));
    assert_eq!(started_for(3), Some(3));
    assert_eq!(started_for(AHEAD), Some(AHEAD));
    assert_eq!(started_for(AHEAD + 1), Some(AHEAD));
}
