// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seventh reason, on the recorded answers of pull request 83 made by
//! hand one commit nearer `main`, so that its held paths,
//! `.claude/hooks/hook.sh` and `GOVERNANCE.md`, are all that can hold it:
//! which record lines its `## Review` holds, of which kinds, in which order
//! and of which heads; and the pull request that may land, which touches no
//! held path. The pull request's commits include `bade2bf132`,
//! `9f16a8886c`, `ee08f38cc3` and its head `afe4349ab4`.

use xtask::finding::Exit;

use super::{MESSAGE, OPEN_BEHIND, answering, assert_edited, assert_may_land};
use crate::fake::{Run, run};

/// The changes that every finding of a held path names.
const CHANGES: &str = "[land] pull/83:1: The pull request changes the held path(s) `.claude/hooks/hook.sh` and `GOVERNANCE.md`";

/// The two record lines of pull request 83 as the description's JSON
/// writes them: a `first` of `9f16a8886c` and a `follow-up` of
/// `ee08f38cc3`.
const RECORDED: &str = "- first · xhigh · cap 12 · 1434 lines · head 9f16a8886c · 24 min · 7 findings: fixed 7, declined 0, deferred 0\\n- follow-up · xhigh · cap 12 · 2987 lines · head ee08f38cc3 · 29 min · 6 findings: fixed 6, declined 0, deferred 0";

/// The finding of a held path with no `first` or `second`.
const NO_FIRST: &str = "[land] pull/83:1: The pull request changes the held path(s) `.claude/hooks/hook.sh` and `GOVERNANCE.md`, and the section `## Review` holds no `first` or `second` record line of a commit of the pull request: a change to a held path waits for a read of the whole change. — fix: Have the whole change read against `REVIEW.md` by an agent that wrote none of it, and add the `first` line that the read leaves after the others, then run `cargo xtask land --check 83` again.";

/// Runs `land --check 83` over `case`.
fn checked(case: &str) -> Run {
    run("land --check 83", &answering(case))
}

/// Pull request 83 made by hand one commit nearer `main`; holds that the
/// text changed stands once.
fn assert_nearer() -> String {
    assert_edited(OPEN_BEHIND, "\"behindBy\":1", "\"behindBy\":0")
}

/// Returns the record line of `kind` and `head`, as it renders.
fn line(kind: &str, head: &str) -> String {
    format!(
        "{kind} · xhigh · cap 12 · 100 lines · head {head} · 5 min · 0 findings: fixed 0, declined 0, deferred 0"
    )
}

/// Returns `case` with its two record lines made `lines`, each written as
/// an item of the list; holds that the recorded two stand once.
fn assert_reviewed(case: &str, lines: &[String]) -> String {
    let written: Vec<String> = lines.iter().map(|line| format!("- {line}")).collect();
    assert_edited(case, RECORDED, &written.join("\\n"))
}

/// Returns the finding of the record line `line`, which is of
/// `0123456789`, no commit of the pull request.
fn of_no_commit(line: &str) -> String {
    format!(
        "{CHANGES}, and the record line `{line}` of the section `## Review` is of `0123456789`, which is no commit of the pull request, so it is no read. — fix: Name in its `head` the commit of the pull request that the review read, or take the line out, then run `cargo xtask land --check 83` again."
    )
}

/// Returns the finding of a held path whose last record line is of the
/// head `read`.
fn last_of(read: &str) -> String {
    format!(
        "{CHANGES}, and the last record line of the section `## Review` is of the head `{read}`, where `land` judges the head `afe4349ab4`: no read of this head is recorded. — fix: Have the commits after `{read}` read against `REVIEW.md` by an agent that did not write them, and add the `follow-up` line that the read leaves after the others, then run `cargo xtask land --check 83` again: a read of an earlier head does not count."
    )
}

/// A `first` and the follow-ups of its rounds, the last of the head, land
/// a change to a held path, and so does a `first` of the head alone.
///
/// Scenario: the record lines are, in turn: a `first` of `9f16a8886c` and a
/// `follow-up` of the head; a `first` of `9f16a8886c`, a `follow-up` of
/// `ee08f38cc3` and a `follow-up` of the head; and a `first` of the head
/// alone.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits clean;
/// - standard output of each is the message that the pull request lands
///   with.
#[test]
fn a_first_and_its_follow_ups_land_a_change_to_a_held_path() {
    let cases = [
        vec![line("first", "9f16a8886c"), line("follow-up", "afe4349ab4")],
        vec![
            line("first", "9f16a8886c"),
            line("follow-up", "ee08f38cc3"),
            line("follow-up", "afe4349ab4"),
        ],
        vec![line("first", "afe4349ab4")],
    ];

    for lines in &cases {
        let run = checked(&assert_reviewed(&assert_nearer(), lines));

        assert_eq!(run.exit, Exit::Clean, "{lines:?}");
        assert_eq!(run.out, MESSAGE, "{lines:?}");
    }
}

/// A `first`, a `second` and a `follow-up` of the head land a change to a
/// held path, and so do a `first` and a `second` that are both of the head.
///
/// Scenario: the record lines are a `first` of `9f16a8886c`, a `second` of
/// `ee08f38cc3` and a `follow-up` of the head; then a `first` and a
/// `second`, both of the head, two lines of one head that differ.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits clean;
/// - standard output of each is the message that the pull request lands
///   with.
#[test]
fn a_first_a_second_and_a_follow_up_of_the_head_land_a_change_to_a_held_path() {
    let three = assert_reviewed(
        &assert_nearer(),
        &[
            line("first", "9f16a8886c"),
            line("second", "ee08f38cc3"),
            line("follow-up", "afe4349ab4"),
        ],
    );
    let two = assert_reviewed(
        &assert_nearer(),
        &[line("first", "afe4349ab4"), line("second", "afe4349ab4")],
    );

    for run in [checked(&three), checked(&two)] {
        assert_eq!(run.exit, Exit::Clean);
        assert_eq!(run.out, MESSAGE);
    }
}

/// A whole read of either kind, in any order among the others, lands a
/// change to a held path whose last record line is of the head.
///
/// Scenario: the record lines are, in turn: a `follow-up` of `9f16a8886c`
/// and then a `first` of the head; a `second` of `9f16a8886c` and then a
/// `first` of the head; a `first` of `9f16a8886c` and a `first` of the
/// head; two identical `first` lines of the head; one `second` of
/// the head alone; and a `first` of `9f16a8886c`, a `second` of
/// `ee08f38cc3`, a `first` of `bade2bf132` and a `follow-up` of the head.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits clean;
/// - standard output of each is the message that the pull request lands
///   with.
#[test]
fn a_whole_read_of_either_kind_in_any_order_lands_a_change_to_a_held_path() {
    let head = line("first", "afe4349ab4");
    let cases = [
        vec![line("follow-up", "9f16a8886c"), head.clone()],
        vec![line("second", "9f16a8886c"), head.clone()],
        vec![line("first", "9f16a8886c"), head.clone()],
        vec![head.clone(), head],
        vec![line("second", "afe4349ab4")],
        vec![
            line("first", "9f16a8886c"),
            line("second", "ee08f38cc3"),
            line("first", "bade2bf132"),
            line("follow-up", "afe4349ab4"),
        ],
    ];

    for lines in &cases {
        let run = checked(&assert_reviewed(&assert_nearer(), lines));

        assert_eq!(run.exit, Exit::Clean, "{lines:?}");
        assert_eq!(run.out, MESSAGE, "{lines:?}");
    }
}

/// Follow-ups with no `first` or `second` hold a change to a held path,
/// though the last is of the head.
///
/// Scenario: the record lines are, in turn: a `follow-up` of the head
/// alone; and a `follow-up` of `9f16a8886c` and then one of the head.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings;
/// - standard output of each holds exactly the one finding that no `first`
///   or `second` stands.
#[test]
fn follow_ups_with_no_first_or_second_hold_a_change_to_a_held_path() {
    let cases = [
        vec![line("follow-up", "afe4349ab4")],
        vec![
            line("follow-up", "9f16a8886c"),
            line("follow-up", "afe4349ab4"),
        ],
    ];

    for lines in &cases {
        let run = checked(&assert_reviewed(&assert_nearer(), lines));

        assert_eq!(run.exit, Exit::Findings, "{lines:?}");
        assert_eq!(run.out, [NO_FIRST], "{lines:?}");
    }
}

/// A record line of a head that is no commit of the pull request is no
/// read, and a finding of its own, whatever its kind.
///
/// Scenario: the record lines are, in turn: a `first` of `0123456789`,
/// which is no commit of the pull request, and a `follow-up` of the head;
/// a `first` of `9f16a8886c`, a `second` of `0123456789` and a `follow-up`
/// of the head; and a `first` of `9f16a8886c`, a `follow-up` of
/// `0123456789` and a `follow-up` of the head.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings;
/// - standard output of the first holds exactly two findings: the
///   `first`'s, quoted, which is of no commit of the pull request; then
///   that no `first` or `second` stands;
/// - standard output of the second and of the third holds exactly the one
///   finding of the line of `0123456789`, quoted.
#[test]
fn a_record_line_of_no_commit_of_the_pull_request_is_no_read() {
    let first = line("first", "0123456789");
    let second = line("second", "0123456789");
    let follow_up = line("follow-up", "0123456789");
    let head = line("follow-up", "afe4349ab4");
    let read = line("first", "9f16a8886c");
    let cases = [
        (
            vec![first.clone(), head.clone()],
            vec![of_no_commit(&first), NO_FIRST.to_owned()],
        ),
        (
            vec![read.clone(), second.clone(), head.clone()],
            vec![of_no_commit(&second)],
        ),
        (
            vec![read, follow_up.clone(), head],
            vec![of_no_commit(&follow_up)],
        ),
    ];

    for (lines, found) in &cases {
        let run = checked(&assert_reviewed(&assert_nearer(), lines));

        assert_eq!(run.exit, Exit::Findings, "{lines:?}");
        assert_eq!(&run.out, found, "{lines:?}");
    }
}

/// The last record line is the last in the text, whatever its kind and
/// head.
///
/// Scenario: the record lines are, in turn: a `first` of `9f16a8886c` and
/// a `follow-up` of `ee08f38cc3`; a `first` of the head and then a
/// `second` of `ee08f38cc3`; a `first` of `9f16a8886c`, a `follow-up` of
/// the head, and a `second` of `ee08f38cc3`; and a `first` of
/// `9f16a8886c`, a `second` of the head, and a `follow-up` of
/// `9f16a8886c`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings;
/// - standard output of the first three holds exactly the one finding that
///   the last record line is of the head `ee08f38cc3`, and of the fourth
///   that it is of the head `9f16a8886c`.
#[test]
fn the_last_record_line_is_the_last_in_the_text_whatever_its_kind_and_head() {
    let cases = [
        (
            vec![line("first", "9f16a8886c"), line("follow-up", "ee08f38cc3")],
            "ee08f38cc3",
        ),
        (
            vec![line("first", "afe4349ab4"), line("second", "ee08f38cc3")],
            "ee08f38cc3",
        ),
        (
            vec![
                line("first", "9f16a8886c"),
                line("follow-up", "afe4349ab4"),
                line("second", "ee08f38cc3"),
            ],
            "ee08f38cc3",
        ),
        (
            vec![
                line("first", "9f16a8886c"),
                line("second", "afe4349ab4"),
                line("follow-up", "9f16a8886c"),
            ],
            "9f16a8886c",
        ),
    ];

    for (lines, read) in &cases {
        let run = checked(&assert_reviewed(&assert_nearer(), lines));

        assert_eq!(run.exit, Exit::Findings, "{lines:?}");
        assert_eq!(run.out, [last_of(read)], "{lines:?}");
    }
}

/// No record line holds a change to a held path by the fifth reason and by
/// the seventh.
///
/// Scenario: both record lines are taken out of the description.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly two findings: the fifth reason's, that
///   `## Review` holds no record line in the form; then that no `first` or
///   `second` stands.
#[test]
fn no_record_line_holds_a_change_to_a_held_path_by_the_fifth_reason_and_the_seventh() {
    let run = checked(&assert_reviewed(&assert_nearer(), &[]));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: The section `## Review` holds no record line in the form that `REVIEW.md` gives. — fix: Have the change reviewed against `REVIEW.md`, and add the line that the review leaves: `- <first|second|follow-up> · <depth> · cap <n> · <lines changed> lines · head <commit> · <minutes> min · <n> findings: fixed <a>, declined <b>, deferred <c>`.",
            NO_FIRST,
        ]
    );
}

/// A head that shares nine characters with the judged head and differs at
/// the tenth is another head.
///
/// Scenario: the pull request's commit `ee08f38cc3…` is given the id
/// `afe4349ab5…`, which shares nine characters with the head `afe4349ab4`;
/// the record lines are a `first` of `9f16a8886c` and a `second` of
/// `afe4349ab5`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly the one finding that the last record
///   line is of the head `afe4349ab5`.
#[test]
fn a_head_that_differs_from_the_judged_one_at_its_tenth_character_is_another() {
    let case = assert_edited(
        &assert_nearer(),
        "\"sha\":\"ee08f38cc3",
        "\"sha\":\"afe4349ab5",
    );
    let case = assert_reviewed(
        &case,
        &[line("first", "9f16a8886c"), line("second", "afe4349ab5")],
    );

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, [last_of("afe4349ab5")]);
}

/// Record lines of the same text are one line, at the place of the first.
///
/// Scenario: the record lines are a `second` of the head, a `first` of
/// `9f16a8886c`, and the same `second` of the head again.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly the one finding that the last record
///   line is the `first`'s, of the head `9f16a8886c`.
#[test]
fn record_lines_of_the_same_text_are_one_line_at_the_place_of_the_first() {
    let second = line("second", "afe4349ab4");
    let case = assert_reviewed(
        &assert_nearer(),
        &[second.clone(), line("first", "9f16a8886c"), second],
    );

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, [last_of("9f16a8886c")]);
}

/// A line that opens as a record and is not in the form is no read.
///
/// Scenario: the record lines are a `first` of `9f16a8886c` and a `second`
/// of the head that says `29 minutes` for its minutes.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly two findings: the fifth reason's, that
///   the line is not in the form; then that the last record line in the
///   form, the `first`, is of the head `9f16a8886c`.
#[test]
fn a_line_that_opens_as_a_record_and_is_not_in_the_form_is_no_read() {
    let second = line("second", "afe4349ab4").replace("5 min", "29 minutes");
    let case = assert_reviewed(
        &assert_nearer(),
        &[line("first", "9f16a8886c"), second.clone()],
    );

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            format!(
                "[land] pull/83:1: The section `## Review` holds the line `{second}`, which opens as a record and is not in the form that `REVIEW.md` gives. — fix: Write it in that form: `- <first|second|follow-up> · <depth> · cap <n> · <lines changed> lines · head <commit> · <minutes> min · <n> findings: fixed <a>, declined <b>, deferred <c>`."
            ),
            last_of("9f16a8886c"),
        ]
    );
}

/// A change that touches no held path lands on one record line, of any
/// head.
///
/// Scenario: the pull request that may land, whose files hold no held
/// path, with one record line, a `first` of `9f16a8886c`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits clean;
/// - standard output is the message that the pull request lands with.
#[test]
fn a_change_that_touches_no_held_path_lands_on_one_read() {
    let case = assert_reviewed(&assert_may_land(), &[line("first", "9f16a8886c")]);

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, MESSAGE);
}

/// A held file moved out of its place is a change to a held path.
///
/// Scenario: the recorded answers of pull request 83, one commit nearer
/// `main`, with `.claude/hooks/hook.sh` renamed to `tools/hook.sh`, and its
/// two record lines as recorded, a `first` and a `follow-up` of
/// `ee08f38cc3`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly the one finding, naming
///   `.claude/hooks/hook.sh` and `GOVERNANCE.md`, of a last record line of
///   `ee08f38cc3`.
#[test]
fn a_held_file_moved_out_of_its_place_is_a_change_to_a_held_path() {
    let case = assert_edited(
        &assert_nearer(),
        "{\"filename\":\".claude/hooks/hook.sh\",\"previous_filename\":null}",
        "{\"filename\":\"tools/hook.sh\",\"previous_filename\":\".claude/hooks/hook.sh\"}",
    );

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, [last_of("ee08f38cc3")]);
}

/// A list of the changed files that GitHub gives cut short is a finding,
/// beside the held path that the list shows.
///
/// Scenario: the recorded answers of pull request 83, one commit nearer
/// `main`, counting 32 changed files where GitHub lists 31.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly two findings: the 31 listed of the 32
///   files with GitHub's limit, then the held path's last record line of
///   `ee08f38cc3`.
#[test]
fn a_list_of_the_changed_files_cut_short_is_a_finding_beside_the_held_path() {
    let case = assert_edited(
        &assert_nearer(),
        "\"changed_files\":31",
        "\"changed_files\":32",
    );

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: GitHub lists 31 of the 32 changed files of the pull request, and a held path among the rest cannot be seen. — fix: Split the change into pull requests of fewer files: GitHub lists 3,000 files of a pull request at most.".to_owned(),
            last_of("ee08f38cc3"),
        ]
    );
}
