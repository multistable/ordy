// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change to the repository's policy, which no change narrows its own run by: each base's policy against the head's by their values, a refused or absent one among them, every test chosen among where it moves; and the recording's file that the policy names, read from the top and left out of the change (7.2 and 7.6 of `docs/spec/impact.md`).

use std::path::{Path, PathBuf};

use impact::{Actor, Ran, Recording};
use ports::{
    MemoryProjects, MemoryRevisions, RecordingFile, Recordings, RecordingsError, Stamp, Tool, Value,
};

use super::policy::{OWN, asked, entries, projects, table, text};
use super::recorded::recording;
use super::{SHOP, owed, these, with};
use crate::check::tests::{FOLDER, commit, engine};
use crate::engine::{Asked, Engine};
use crate::impact::{Asking, Ground, Impacted, Input};

/// The input of a policy that the change changes, at `file`.
fn moved(file: &str) -> Ground {
    Ground::Input {
        paths: vec![(file.to_owned(), Input::Policy)],
    }
}

/// Returns whether `impacted` holds an input of a policy that the change changes.
fn policy_moved(impacted: &Impacted) -> bool {
    impacted.grounds.iter().any(|ground| match ground {
        Ground::Input { paths } => paths.iter().any(|(_, input)| *input == Input::Policy),
        Ground::Unparsed { .. }
        | Ground::Unread { .. }
        | Ground::Recorded { .. }
        | Ground::Ceiling { .. }
        | Ground::Unrecorded(_) => false,
    })
}

/// A policy that owes `tests/test_alone.py` on every change.
fn owing() -> Tool {
    table(&[(
        "owes",
        entries(&[&[
            ("tests", text("//tests/test_alone.py")),
            ("why", text("It reads everything.")),
        ]]),
    )])
}

/// A base whose policy is refused, or that holds none, differs from a head that holds one, and a head that drops its policy differs from its base: each is the input at the configuration's file, the refused base's own where the head holds none.
///
/// Scenario: the head's `ordy.toml` owes a test; its base's holds an unknown key; then its base holds no configuration; then the head drops a base's policy; then the base's `pyproject.toml` holds `[tool.ordy]` with an unknown key and the head drops it.
///
/// Expected behavior:
/// - the first three hold the input at `ordy.toml`;
/// - the last holds an input at `pyproject.toml` alone, a default input too, and none at an `ordy.toml` that neither tree holds.
#[test]
fn a_refused_or_absent_policy_differs_from_one_that_stands() {
    let refused = "[impact]\nceling = 1\n";
    let unknown = table(&[("celing", Value::Written("1".to_owned()))]);
    let head = with(&SHOP, "ordy.toml", OWN);
    let project = "[tool.ordy]\nlayers = 1\n";
    let keyed = MemoryProjects::new().with_keys(
        project.as_bytes(),
        &["tool", "ordy"],
        Ok(Some(vec!["layers".to_owned()])),
    );

    let from_refused = asked(
        &with(&SHOP, "ordy.toml", refused),
        &head,
        projects(&[(OWN, &owing()), (refused, &unknown)]),
    )
    .unwrap();
    let from_none = asked(&SHOP, &head, projects(&[(OWN, &owing())])).unwrap();
    let dropped = asked(&head, &SHOP, projects(&[(OWN, &owing())])).unwrap();
    let project_dropped = asked(&with(&SHOP, "pyproject.toml", project), &SHOP, keyed).unwrap();

    for impacted in [&from_refused, &from_none, &dropped] {
        assert_eq!(
            impacted.grounds.first(),
            Some(&moved("ordy.toml")),
            "{:?}",
            impacted.grounds
        );
    }
    let inputs = |impacted: &Impacted| -> Vec<String> {
        let Some(Ground::Input { paths }) = impacted.grounds.first() else {
            return Vec::new();
        };
        paths.iter().map(|(path, _)| path.clone()).collect()
    };
    assert_eq!(inputs(&project_dropped), ["pyproject.toml"]);
}

/// A configuration with no table `impact` on either side states no policy, and is no change to one; the same table moved to another file is a change.
///
/// Scenario: the head adds an empty `ordy.toml` to a base with none; then the base's `pyproject.toml` holds `[tool.ordy.impact]` and the head's `ordy.toml` the same table, the project's table gone.
///
/// Expected behavior:
/// - the first holds no input of a policy;
/// - the second holds the input at `ordy.toml`.
#[test]
fn no_policy_on_either_side_is_no_change_and_another_file_is_one() {
    let empty = MemoryProjects::new().with_keys(b"", &[], Ok(Some(Vec::new())));
    let project = "[tool.ordy.impact]\n";
    let both = projects(&[(OWN, &owing())])
        .with_keys(
            project.as_bytes(),
            &["tool", "ordy"],
            Ok(Some(vec!["impact".to_owned()])),
        )
        .with_keys(
            project.as_bytes(),
            &["tool", "ordy", "impact"],
            Ok(Some(vec!["owes".to_owned()])),
        )
        .with_table(project.as_bytes(), &["tool", "ordy", "impact"], owing());

    let added = asked(&SHOP, &with(&SHOP, "ordy.toml", ""), empty).unwrap();
    let moved_file = asked(
        &with(&SHOP, "pyproject.toml", project),
        &with(&SHOP, "ordy.toml", OWN),
        both,
    )
    .unwrap();

    assert!(!policy_moved(&added), "{:?}", added.grounds);
    let moved_at = |file: &str| {
        let policy = (file.to_owned(), Input::Policy);
        matches!(moved_file.grounds.first(), Some(Ground::Input { paths }) if paths.contains(&policy))
    };
    assert!(moved_at("ordy.toml"), "{:?}", moved_file.grounds);
}

/// Where the change moves the policy, every test of the head is chosen among: no suite applies.
///
/// Scenario: the base holds no policy; the head adds one whose suite is `tests/test_orders.py` alone, and edits `tests/test_alone.py`.
///
/// Expected behavior:
/// - the suite is both tests, and `tests/test_alone.py` is owed as changed.
#[test]
fn where_the_policy_moves_every_test_is_chosen_among() {
    let policy = table(&[("suite", text("//tests/test_orders.py"))]);
    let head = with(
        &with(&SHOP, "ordy.toml", OWN),
        "tests/test_alone.py",
        "def test_one():\n    assert 2\n",
    );

    let impacted = asked(&SHOP, &head, projects(&[(OWN, &policy)])).unwrap();

    assert_eq!(
        impacted.suite,
        ["tests/test_alone.py", "tests/test_orders.py"]
    );
    assert_eq!(
        owed(&impacted),
        these(&[("tests/test_alone.py", "changed")])
    );
}

/// Each merge base's policy is held against the head's, not the first alone.
///
/// Scenario: a criss-cross whose merge bases are `c2`, which holds the head's policy, and `c3`, which holds none.
///
/// Expected behavior:
/// - the change holds the input at `ordy.toml`.
#[test]
fn each_merge_base_s_policy_is_held_against_the_head_s() {
    let policed = with(&SHOP, "ordy.toml", OWN);
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &SHOP))
        .with_parents("c2", commit("c2", &policed), &["c1"])
        .with_parents("c3", commit("c3", &SHOP), &["c1"])
        .with_parents("c4", commit("c4", &policed), &["c2", "c3"])
        .with_parents("c5", commit("c5", &policed), &["c3", "c2"])
        .named("HEAD", "c4")
        .named("origin/main", "c5")
        .with_default("origin/main");

    let impacted = engine(&policed, history, projects(&[(OWN, &owing())]))
        .impact(&Asked::at(FOLDER), &Asking::of(None, None))
        .unwrap();

    assert_eq!(impacted.base.commits.len(), 2);
    assert!(policy_moved(&impacted), "{:?}", impacted.grounds);
}

/// Gives the recording at one path alone, as a file there would.
struct At(PathBuf, Recording);

impl Recordings for At {
    fn stamp(&self, _: &Path) -> Option<Stamp> {
        None
    }

    fn read(&self, file: &Path) -> Result<RecordingFile, RecordingsError> {
        if file == self.0 {
            return Ok(self.1.clone().into());
        }
        Err(RecordingsError::Absent { file: file.into() })
    }

    fn reader(&self) -> u32 {
        1
    }
}

/// The recording's file that the policy names is read from the repository's top, and the change leaves it out wherever it stands.
///
/// Scenario: a policy whose `recording` is `rec/run.jsonl`; the working tree adds that file beside the base's, and a recording that stands only at the top's `rec/run.jsonl`, of a whole run at the base, whose tests used nothing; nothing else changes.
///
/// Expected behavior:
/// - the recording is read and named, and the change is empty: no path changed, no ground.
#[test]
fn the_recording_s_file_is_read_from_the_top_and_left_out_of_the_change() {
    let base = with(&SHOP, "ordy.toml", OWN);
    let head = with(&base, "rec/run.jsonl", "{}\n");
    let policy = table(&[("recording", text("rec/run.jsonl"))]);
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &base))
        .named("HEAD", "c1")
        .named("origin/main", "c1")
        .with_default("origin/main");
    let made = recording(
        "c1",
        Ran::Whole,
        Actor::Test("tests/test_alone.py".to_owned()),
    );
    let at = At(Path::new(FOLDER).join("rec/run.jsonl"), made);

    let impacted = engine(&head, history, projects(&[(OWN, &policy)]))
        .recorded_by(at)
        .impact(&Asked::at(FOLDER), &Asking::of(None, None))
        .unwrap();

    assert_eq!(
        impacted.recording.as_ref().map(|read| read.name.as_str()),
        Some("r7")
    );
    assert_eq!(
        (
            impacted.changed.len(),
            impacted.grounds.len(),
            impacted.untouched
        ),
        (0, 0, true),
        "{:?}",
        impacted.grounds
    );
}

/// The recording's file is left out of the change however its path is written: given by `--recording` from the system's root, or named by the policy with `./` and a doubled `/` in it.
///
/// Scenario: the working tree adds `rec.jsonl` beside the base's, and `--recording` names it by its whole path, from the system's root; then the working tree adds `rec/run.jsonl` instead, which the policy's `recording` names as `./rec//run.jsonl`; each a recording of a whole run at the base whose tests used nothing; nothing else changes.
///
/// Expected behavior:
/// - each recording is read and named, and the change is empty: no path changed, no ground.
#[test]
fn the_recording_s_file_is_left_out_however_its_path_is_written() {
    let own = "[impact]\nrecording = \"./rec//run.jsonl\"\n";
    let base = with(&SHOP, "ordy.toml", OWN);
    let kept = with(&SHOP, "ordy.toml", own);
    let history = |base: &[(&str, &str)]| {
        MemoryRevisions::new()
            .with("c1", commit("c1", base))
            .named("HEAD", "c1")
            .named("origin/main", "c1")
            .with_default("origin/main")
    };
    let made = || {
        recording(
            "c1",
            Ran::Whole,
            Actor::Test("tests/test_alone.py".to_owned()),
        )
    };
    let whole = std::path::absolute(Path::new(FOLDER).join("rec.jsonl")).unwrap();
    let policy = table(&[("recording", text("./rec//run.jsonl"))]);

    let given = engine(
        &with(&base, "rec.jsonl", "{}\n"),
        history(&base),
        projects(&[(OWN, &table(&[]))]),
    )
    .recorded_by(At(whole.clone(), made()))
    .impact(
        &Asked::at(FOLDER),
        &Asking {
            recording: Some(&whole),
            ..Asking::of(None, None)
        },
    )
    .unwrap();
    let named = engine(
        &with(&kept, "rec/run.jsonl", "{}\n"),
        history(&kept),
        projects(&[(own, &policy)]),
    )
    .recorded_by(At(Path::new(FOLDER).join("rec/run.jsonl"), made()))
    .impact(&Asked::at(FOLDER), &Asking::of(None, None))
    .unwrap();

    for impacted in [given, named] {
        assert_eq!(
            impacted.recording.as_ref().map(|read| read.name.as_str()),
            Some("r7")
        );
        assert_eq!(
            (
                impacted.changed.len(),
                impacted.grounds.len(),
                impacted.untouched
            ),
            (0, 0, true),
            "{:?}",
            impacted.grounds
        );
    }
}
