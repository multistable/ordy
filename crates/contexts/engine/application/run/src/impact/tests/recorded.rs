// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a recording given by its file does to the answer: narrowed where it is whole and fresh and explains every path that the change touches; each reason that it is not read a ground of its own; and the grounds of a default input and of the run as a whole (sections 6 and 7 of `docs/spec/impact.md`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use impact::{Actor, Ran, Recorded, Recording};
use parse_ruff::Ruff;
use ports::{
    Deprecated, MemoryCaches, MemoryFolders, MemoryProjects, MemoryRevisions, MemoryTree, Place,
    RecordingFile, Recordings, RecordingsError, Revision, Stamp, TreePath,
};

use super::{SHOP, owed, these, with};
use crate::build::Threads;
use crate::check::tests::{FOLDER, commit, engine, engine_of, tree};
use crate::engine::{Asked, Building, Engine, Outside};
use crate::impact::answer::RecordingRead;
use crate::impact::{
    Asking, Deprecation, Ground, Impacted, Impacting, Input, Unimpacted, Unrecorded,
};

/// How many seconds an hour holds.
pub(super) const HOUR: i64 = 3600;

/// Gives one file that reads as it holds, whatever its path.
pub(super) struct Given(pub(super) Result<Recording, RecordingsError>);

impl Recordings for Given {
    fn stamp(&self, _: &Path) -> Option<Stamp> {
        Some(stamp(1))
    }

    fn read(&self, _: &Path) -> Result<RecordingFile, RecordingsError> {
        self.0.clone().map(RecordingFile::from)
    }

    fn reader(&self) -> u32 {
        1
    }
}

/// Gives one file of the size that it holds, written at the epoch, read by the reader of the number that it holds, and counts how many times it is read.
#[derive(Clone)]
struct Counted(RecordingFile, Arc<AtomicUsize>, u64, u32);

impl Recordings for Counted {
    fn stamp(&self, _: &Path) -> Option<Stamp> {
        Some(stamp(self.2))
    }

    fn read(&self, _: &Path) -> Result<RecordingFile, RecordingsError> {
        self.1.fetch_add(1, Ordering::SeqCst);
        Ok(self.0.clone())
    }

    fn reader(&self) -> u32 {
        self.3
    }
}

/// Returns the stamp of a file of `size` bytes, written at the epoch.
const fn stamp(size: u64) -> Stamp {
    Stamp {
        size,
        modified: 0,
        changed: 0,
        device: 1,
        record: 1,
        mode: 0,
    }
}

/// Returns a recording at `revision`, of the run `ran`, which names the shop's two tests, in which `actor` opened `shop/rates.yaml`.
pub(super) fn recording(revision: &str, ran: Ran, actor: Actor) -> Recording {
    let tests = ["tests/test_alone.py", "tests/test_orders.py"];
    let named = tests.map(|test| Actor::Test(test.to_owned()));
    let recorded = Recorded {
        name: "r7".to_owned(),
        revision: revision.to_owned(),
        ran,
        actors: [actor].into_iter().chain(named).collect(),
    };
    Recording::new(
        recorded,
        [(
            "shop/rates.yaml".to_owned(),
            [vec![0], vec![], vec![], vec![]],
        )],
    )
}

/// Returns what the working tree `head` owes against `origin/main`, `c1`, which holds `base`, given `read` as the recording; `c1`'s parent `c0` holds `base` too, `c1` was made `hours` after it, and `c2`, which `HEAD` names, after both.
fn asked(
    base: &[(&str, &str)],
    head: &[(&str, &str)],
    hours: i64,
    read: Option<Result<Recording, RecordingsError>>,
) -> Impacted {
    asked_of(base, tree(Revision::Working, head), hours, read)
}

/// Returns what [`asked`] does, the working tree being `head`.
fn asked_of(
    base: &[(&str, &str)],
    head: MemoryTree,
    hours: i64,
    read: Option<Result<Recording, RecordingsError>>,
) -> Impacted {
    let history = MemoryRevisions::new()
        .with("c0", commit("c0", base))
        .with_parents("c1", commit("c1", base), &["c0"])
        .with_parents("c2", commit("c2", base), &["c1"])
        .named("HEAD", "c2")
        .named("origin/main", "c1")
        .with_default("origin/main")
        .with_time("c0", 1_000)
        .with_time("c1", 1_000 + hours * HOUR);
    let given = read.is_some();
    let engine = engine_of(head, history, MemoryProjects::new()).recorded_by(Given(
        read.unwrap_or(Err(RecordingsError::Absent {
            file: "run.jsonl".into(),
        })),
    ));
    let asking = Asking {
        recording: given.then(|| Path::new("run.jsonl")),
        ..Asking::of(None, None)
    };
    engine.impact(&Asked::at(FOLDER), &asking).unwrap()
}

/// A recording that is whole and fresh, and explains the one data file that the change edits, narrows the answer; each reason that a recording is not read is a ground of its own beside `unread`, and refuses nothing.
///
/// Scenario: the shop beside `shop/rates.yaml`, which the change edits; a recording of a whole run at `c0`, whose test `tests/test_alone.py` opened it, given as such, at 72 hours before the base `c1`, and at 73; given as a part of the suite; at `c2`, the head's commit, which comes after the base; at `c9`, which the history does not hold; as a file that does not read; and not given.
///
/// Expected behavior:
/// - at 72 hours the answer is narrowed, names `r7` of `c0` with no unmodelled load, and owes `tests/test_alone.py` by the recording, its chain one hop to the data file;
/// - each other answer is everything, by `unread`, which names the data file, and `unrecorded`, as stale at 73 hours, of part of the suite, of two commits that are no ancestor, not read and not given, in turn.
#[test]
fn a_fresh_whole_recording_narrows_and_each_reason_that_one_is_not_read_is_a_ground() {
    let base = with(&SHOP, "shop/rates.yaml", "rate: 1\n");
    let head = with(&base, "shop/rates.yaml", "rate: 2\n");
    let test = || Actor::Test("tests/test_alone.py".to_owned());
    let whole = |revision: &str| Ok(recording(revision, Ran::Whole, test()));
    let not_read = RecordingsError::NotRead {
        file: "run.jsonl".into(),
        said: "no line".to_owned(),
    };

    let fresh = asked(&base, &head, 72, Some(whole("c0")));
    let unread: Vec<Vec<Ground>> = [
        asked(&base, &head, 73, Some(whole("c0"))),
        asked(
            &base,
            &head,
            1,
            Some(Ok(recording("c0", Ran::Part, test()))),
        ),
        asked(&base, &head, 1, Some(whole("c2"))),
        asked(&base, &head, 1, Some(whole("c9"))),
        asked(&base, &head, 1, Some(Err(not_read.clone()))),
        asked(&base, &head, 1, None),
    ]
    .map(|impacted| impacted.grounds)
    .into();

    assert_eq!(
        (fresh.grounds.as_slice(), fresh.recording.as_ref()),
        (
            &[][..],
            Some(&RecordingRead {
                name: "r7".to_owned(),
                commit: "c0".to_owned(),
                unmodelled: Some(0),
            })
        )
    );
    assert_eq!(
        owed(&fresh),
        these(&[("tests/test_alone.py", "recorded 1 shop/rates.yaml")])
    );
    let chain = fresh.tests[0].chain.clone();
    assert_eq!(chain, None, "no chain is asked for without `--out`");
    let paths = vec!["shop/rates.yaml".to_owned()];
    let why = [
        Unrecorded::Stale {
            base: "c1".to_owned(),
            hours: 73,
            bound: 72,
        },
        Unrecorded::Part,
        Unrecorded::NoAncestor {
            commit: "c2".to_owned(),
            base: "c1".to_owned(),
        },
        Unrecorded::NoAncestor {
            commit: "c9".to_owned(),
            base: "c1".to_owned(),
        },
        Unrecorded::NotRead(not_read.to_string()),
        Unrecorded::NotGiven,
    ];
    let expected: Vec<Vec<Ground>> = why
        .into_iter()
        .map(|why| {
            vec![
                Ground::Unread {
                    paths: paths.clone(),
                },
                Ground::Unrecorded(why),
            ]
        })
        .collect();
    assert_eq!(unread, expected);
}

/// A default input that the change touches is the ground `input`, and a path that the run as a whole used the ground `recorded`, whatever the recording explains; each test owed is still listed, at least.
///
/// Scenario: a fresh recording whose run as a whole opened `shop/rates.yaml`; one change edits that file; another edits `uv.lock` and `shop/rates.py`, asked with chains.
///
/// Expected behavior:
/// - the first is everything by `recorded`, which names the data file, and owes no test;
/// - the second is everything by `input`, which names `uv.lock` in the group `lock`, owes `tests/test_orders.py` by its chain of two hops, and gives that chain.
#[test]
fn a_default_input_and_a_path_that_the_run_used_are_grounds_and_the_tests_owed_are_still_listed() {
    let base = with(&SHOP, "shop/rates.yaml", "rate: 1\n");
    let base = with(&base, "uv.lock", "version = 1\n");
    let data = with(&base, "shop/rates.yaml", "rate: 2\n");
    let lock = with(
        &with(&base, "uv.lock", "version = 2\n"),
        "shop/rates.py",
        "RATE = 2\n",
    );
    let run = || Some(Ok(recording("c0", Ran::Whole, Actor::Run)));

    let used = asked(&base, &data, 1, run());
    let locked = {
        let history = MemoryRevisions::new()
            .with("c0", commit("c0", &base))
            .with_parents("c1", commit("c1", &base), &["c0"])
            .named("HEAD", "c1")
            .named("origin/main", "c1")
            .with_default("origin/main");
        let engine = engine(&lock, history, MemoryProjects::new())
            .recorded_by(Given(Ok(recording("c0", Ran::Whole, Actor::Run))));
        let asking = Asking {
            recording: Some(Path::new("run.jsonl")),
            chained: true,
            ..Asking::of(None, None)
        };
        engine.impact(&Asked::at(FOLDER), &asking).unwrap()
    };

    assert_eq!(
        used.grounds,
        [Ground::Recorded {
            paths: vec!["shop/rates.yaml".to_owned()]
        }]
    );
    assert_eq!(owed(&used), these(&[]));
    assert_eq!(
        locked.grounds,
        [Ground::Input {
            paths: vec![("uv.lock".to_owned(), Input::Default("lock"))]
        }]
    );
    assert_eq!(
        owed(&locked),
        these(&[("tests/test_orders.py", "2 shop/rates.py")])
    );
    assert_eq!(locked.tests[0].chain.as_ref().map(Vec::len), Some(2));
}

/// A recording is read once for each stamp of its file and taken from where it was kept after that; a file whose stamp moved is read again, and the answer is the same each time.
///
/// Scenario: caches in memory, begun a day after the epoch, and a tree that stands at a place; the shop beside `shop/rates.yaml`, which the change edits; a fresh recording whose test `tests/test_alone.py` opened it, its file written at the epoch. The change is answered twice, and once more with the file's size moved.
///
/// Expected behavior:
/// - the file is read once for the first two answers, and once more for the third;
/// - the three answers are narrowed, and the same.
#[test]
fn a_recording_is_read_once_for_each_stamp_of_its_file() {
    let read = Arc::new(AtomicUsize::new(0));
    let (answering, file) = (answering(&read), opened().into());
    let answer = |size| answering(&file, (size, 1), None).outcome.unwrap();

    let first = answer(1);
    let second = answer(1);
    let read_twice = read.load(Ordering::SeqCst);
    let third = answer(2);

    assert_eq!((read_twice, read.load(Ordering::SeqCst)), (1, 2));
    assert_eq!((first.grounds.as_slice(), &first), (&[][..], &second));
    assert_eq!(second, third);
}

/// A recording whose file states a deprecated version is read at each run, never taken from where a run keeps one, and the run names it beside its outcome, an answer or a refusal met after the read.
///
/// Scenario: caches in memory, begun a day after the epoch, and a tree that stands at a place; the shop beside `shop/rates.yaml`, which the change edits; a fresh recording `r7` whose test `tests/test_alone.py` opened it, its file written at the epoch with one stamp, and stating version 0, deprecated, which 0.2.0 removes. The change is answered twice, and asked once more about `tests/test_none.py`, which names no test.
///
/// Expected behavior:
/// - the file is read at each run, three times;
/// - each answer is narrowed and names `r7` of `c1` with no unmodelled load, and the two are the same;
/// - the third is refused as naming no test;
/// - each of the three names `r7`, of version 0, which 0.2.0 removes, as the deprecation.
#[test]
fn a_recording_of_a_deprecated_version_is_read_at_each_run_and_named_whatever_the_outcome() {
    let read = Arc::new(AtomicUsize::new(0));
    let file = RecordingFile {
        recording: opened(),
        deprecated: Some(version_0()),
    };
    let answer = answering(&read);

    let (first, second) = (answer(&file, (1, 2), None), answer(&file, (1, 2), None));
    let refused = answer(&file, (1, 2), Some("tests/test_none.py"));

    assert_eq!(read.load(Ordering::SeqCst), 3);
    let read_as = RecordingRead {
        name: "r7".to_owned(),
        commit: "c1".to_owned(),
        unmodelled: Some(0),
    };
    let answered = first.outcome.as_ref().unwrap();
    assert_eq!(
        (answered.grounds.as_slice(), answered.recording.as_ref()),
        (&[][..], Some(&read_as))
    );
    assert_eq!(first, second);
    assert!(
        matches!(refused.outcome, Err(Unimpacted::NoTest { .. })),
        "{refused:?}"
    );
    let named = Some(Deprecation {
        recording: "r7".to_owned(),
        version: version_0(),
    });
    assert_eq!(
        [first.deprecation, refused.deprecation],
        [named.clone(), named]
    );
}

/// A recording that a reader of another number kept is not taken: the file is read again, so that a deprecation that the earlier reader did not give is named.
///
/// Scenario: caches in memory, begun a day after the epoch, and a tree that stands at a place; the shop beside `shop/rates.yaml`, which the change edits; a fresh recording `r7`, its file of version 0 written at the epoch with one stamp. Reader 1 reads it first and gives no deprecation, as the reader of `v0.1.0-alpha.8` did, and the run keeps its recording under the file's stamp; then the same file, of the same stamp, is asked of reader 2, which gives the deprecation; and again of reader 1.
///
/// Expected behavior:
/// - reader 1's first run reads the file and names no deprecation;
/// - reader 2 reads the file again, and names `r7`, of version 0, which 0.2.0 removes;
/// - reader 1 again takes what it kept, reads nothing, and names none.
#[test]
fn a_recording_kept_by_an_earlier_reader_is_read_again_and_its_deprecation_named() {
    let read = Arc::new(AtomicUsize::new(0));
    let earlier = RecordingFile::from(opened());
    let now = RecordingFile {
        recording: opened(),
        deprecated: Some(version_0()),
    };
    let answer = answering(&read);

    let first = answer(&earlier, (1, 1), None);
    let after_first = read.load(Ordering::SeqCst);
    let second = answer(&now, (1, 2), None);
    let after_second = read.load(Ordering::SeqCst);
    let again = answer(&now, (1, 1), None);

    assert_eq!(
        (after_first, after_second, read.load(Ordering::SeqCst)),
        (1, 2, 2)
    );
    let named = Deprecation {
        recording: "r7".to_owned(),
        version: version_0(),
    };
    assert_eq!(
        [first.deprecation, second.deprecation, again.deprecation],
        [None, Some(named), None]
    );
}

/// Returns version 0 of a recording's format, deprecated, which 0.2.0 removes.
fn version_0() -> Deprecated {
    Deprecated {
        version: 0,
        removed_in: "0.2.0".to_owned(),
    }
}

/// Returns the fresh recording at `c1` of a whole run, whose test `tests/test_alone.py` opened `shop/rates.yaml`.
fn opened() -> Recording {
    recording(
        "c1",
        Ran::Whole,
        Actor::Test("tests/test_alone.py".to_owned()),
    )
}

/// Returns what runs the change that edits `shop/rates.yaml`, in a tree that stands at a place, over caches in memory begun a day after the epoch that each run shares: given a file of a recording, written at the epoch, the size of its file and the number of the reader that reads it, and the test asked about, where one is; `read` counts each time that a file is read.
fn answering(
    read: &Arc<AtomicUsize>,
) -> impl Fn(&RecordingFile, (u64, u32), Option<&str>) -> Impacting + use<> {
    let base = with(&SHOP, "shop/rates.yaml", "rate: 1\n");
    let head = with(&base, "shop/rates.yaml", "rate: 2\n");
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &base))
        .named("HEAD", "c1")
        .named("origin/main", "c1")
        .with_default("origin/main");
    let place = Place {
        repository: PathBuf::from("/r"),
        tree: PathBuf::from("/r"),
    };
    let working = tree(Revision::Working, &head).standing_at(place);
    let caches = MemoryCaches::new().begun_at(UNIX_EPOCH + Duration::from_hours(24));
    let read = Arc::clone(read);
    move |file: &RecordingFile, (size, reader): (u64, u32), test: Option<&str>| {
        let outside = Outside {
            trees: MemoryFolders::new()
                .with(FOLDER, working.clone())
                .with_history(FOLDER, history.clone()),
            parser: Ruff,
            projects: MemoryProjects::new(),
            caches: caches.clone(),
            threads: Threads::ONE,
        };
        let counted = Counted(file.clone(), Arc::clone(&read), size, reader);
        let engine = Building::new(outside).recorded_by(counted);
        let asking = Asking {
            recording: Some(Path::new("run.jsonl")),
            ..Asking::of(None, test)
        };
        engine.impacting(&Asked::at(FOLDER), &asking)
    }
}

/// A recording that reads is named in the answer whatever its freshness, its count of unmodelled loads given only where it explains the change; one whose commit is a name of a commit, and not its full id, explains nothing.
///
/// Scenario: the shop beside `shop/rates.yaml`, which the change edits; a recording `r7` whose test `tests/test_alone.py` opened it, given at `c0` 73 hours before the base `c1`; of part of the suite; at `origin/main`, the base's name; and as a file that does not read.
///
/// Expected behavior:
/// - the first three are named, each with the commit that it names and no count, beside the ground `unrecorded`: stale, of part of the suite, and naming `origin/main`, which is no full commit id;
/// - the last is named nowhere.
#[test]
fn a_recording_that_reads_is_named_whatever_its_freshness_and_its_commit_is_a_full_id() {
    let base = with(&SHOP, "shop/rates.yaml", "rate: 1\n");
    let head = with(&base, "shop/rates.yaml", "rate: 2\n");
    let test = || Actor::Test("tests/test_alone.py".to_owned());
    let not_read = RecordingsError::NotRead {
        file: "run.jsonl".into(),
        said: "no line".to_owned(),
    };
    let named = |impacted: Impacted| {
        let unrecorded = impacted.grounds.into_iter().find_map(|ground| {
            let Ground::Unrecorded(why) = ground else {
                return None;
            };
            Some(why)
        });
        (impacted.recording, unrecorded)
    };
    let read = |commit: &str| {
        Some(RecordingRead {
            name: "r7".to_owned(),
            commit: commit.to_owned(),
            unmodelled: None,
        })
    };

    let stale = asked(
        &base,
        &head,
        73,
        Some(Ok(recording("c0", Ran::Whole, test()))),
    );
    let part = asked(
        &base,
        &head,
        1,
        Some(Ok(recording("c0", Ran::Part, test()))),
    );
    let branch = Some(Ok(recording("origin/main", Ran::Whole, test())));
    let branch = asked(&base, &head, 1, branch);
    let unread = asked(&base, &head, 1, Some(Err(not_read.clone())));

    let stale_why = Unrecorded::Stale {
        base: "c1".to_owned(),
        hours: 73,
        bound: 72,
    };
    assert_eq!(named(stale), (read("c0"), Some(stale_why)));
    assert_eq!(named(part), (read("c0"), Some(Unrecorded::Part)));
    let no_commit = Unrecorded::NoCommit("origin/main".to_owned());
    assert_eq!(named(branch), (read("origin/main"), Some(no_commit)));
    let not_read = Unrecorded::NotRead(not_read.to_string());
    assert_eq!(named(unread), (None, Some(not_read)));
}

/// A path that the change touches and that is no text is the ground `unread`, spelled as the tree escapes it, and stands in `changed`, whatever a fresh recording explains.
///
/// Scenario: the shop beside `shop/rates.yaml`; a fresh recording whose test `tests/test_alone.py` opened it; one change edits it and adds `shop/` and the byte `0xff` and `.json`, which is no text; another adds that path alone.
///
/// Expected behavior:
/// - each is everything by `unread` alone, which names `shop/\\xff.json`;
/// - the first owes `tests/test_alone.py` at least, and `changed` holds both paths; the second owes no test, and `changed` holds the one path.
#[test]
fn a_path_that_is_no_text_is_unread_and_stands_in_changed() {
    let base = with(&SHOP, "shop/rates.yaml", "rate: 1\n");
    let edited = with(&base, "shop/rates.yaml", "rate: 2\n");
    let fresh = || {
        Some(Ok(recording(
            "c0",
            Ran::Whole,
            Actor::Test("tests/test_alone.py".to_owned()),
        )))
    };
    let beside = |files: &[(&str, &str)]| {
        let path = TreePath::new(b"shop/\xff.json".to_vec()).unwrap();
        tree(Revision::Working, files)
            .with_file(path, "{}")
            .unwrap()
    };

    let both = asked_of(&base, beside(&edited), 1, fresh());
    let alone = asked_of(&base, beside(&base), 1, fresh());

    let escaped = "shop/\\xff.json".to_owned();
    let unread = vec![Ground::Unread {
        paths: vec![escaped.clone()],
    }];
    assert_eq!(
        (both.grounds.clone(), both.changed.clone()),
        (
            unread.clone(),
            vec![escaped.clone(), "shop/rates.yaml".to_owned()]
        )
    );
    assert_eq!(
        owed(&both),
        these(&[("tests/test_alone.py", "recorded 1 shop/rates.yaml")])
    );
    assert_eq!(owed(&alone), these(&[]));
    assert_eq!((alone.grounds, alone.changed), (unread, vec![escaped]));
}
