// SPDX-License-Identifier: MIT OR Apache-2.0
//! The first six reasons that hold a pull request, and the order of all
//! ten, on the recorded answers of pull request 83 made by hand into one
//! that may land ([`super::assert_may_land`]), with the one answer that
//! each test names changed again.

use xtask::finding::Exit;

use super::{OPEN_BEHIND, answering, assert_edited, assert_may_land};
use crate::fake::{Run, exits, run};

/// Runs `land --check 83` over `case`.
fn checked(case: &str) -> Run {
    run("land --check 83", &answering(case))
}

/// What a finding of the third reason gives as its fix while the check has
/// not ended.
const WAIT: &str = "Wait for the workflow's run on the head to report `ci-ok`, then run `cargo xtask land --check 83` again: `land` waits for nothing.";

/// What a fix writes out as the form of a record line, as `REVIEW.md`
/// gives it.
const FORM: &str = "`- <first|second|follow-up> · <depth> · cap <n> · <lines changed> lines · head <commit> · <minutes> min · <n> findings: fixed <a>, declined <b>, deferred <c>`";

/// A draft, and a base other than `main`, are each a finding of the first
/// reason.
///
/// Scenario: the pull request that may land is made a draft, to merge into
/// `release`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly two findings: the draft, with the
///   command that marks it ready, then the base, with the command that
///   changes it to `main`.
#[test]
fn a_draft_and_a_base_other_than_main_are_each_a_finding_of_the_first_reason() {
    let case = assert_edited(&assert_may_land(), "\"draft\":false", "\"draft\":true");
    let case = assert_edited(&case, "\"base\":\"main\"", "\"base\":\"release\"");

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: The pull request is a draft. — fix: A draft that the maintainer made is the maintainer's to mark ready, and an agent marks ready only a draft that it made itself, with `gh pr ready 83` once it is; then run `cargo xtask land --check 83` again.",
            "[land] pull/83:1: The pull request is to merge into `release`, and `land` lands on `main` alone. — fix: Change its base with `gh pr edit 83 --base main`, or leave it to whoever merges into `release`.",
        ]
    );
}

/// A list of commits that is cut short, or that ends at another commit than
/// the head, is a finding of the second reason.
///
/// Scenario: the pull request that may land is said to count 35 commits,
/// where GitHub lists 34; then, as it was, its list of commits is made to
/// end at `0123456789abcdef…` where its head is `afe4349ab4…`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - the first exits with findings, with exactly one finding that names the
///   34 listed of the 35 commits and GitHub's limit;
/// - the second exits with findings, with exactly one finding that names
///   the head and the commit that the list ends at.
#[test]
fn a_list_of_commits_cut_short_or_ending_elsewhere_than_the_head_is_a_finding() {
    let cut = checked(&assert_edited(
        &assert_may_land(),
        "\"commits\":34",
        "\"commits\":35",
    ));
    let moved = checked(&assert_edited(
        &assert_may_land(),
        "\"sha\":\"afe4349ab471263e3917b4183d11c3318c4db201\"",
        "\"sha\":\"0123456789abcdef0123456789abcdef01234567\"",
    ));

    assert_eq!(cut.exit, Exit::Findings);
    assert_eq!(
        cut.out,
        [
            "[land] pull/83:1: GitHub lists 34 of the 35 commits of the pull request, and the trailers of the rest cannot be read. — fix: Split the change into pull requests of fewer commits: GitHub lists 250 commits of a pull request at most."
        ]
    );
    assert_eq!(moved.exit, Exit::Findings);
    assert_eq!(
        moved.out,
        [
            "[land] pull/83:1: GitHub gives `afe4349ab4` as the head, and the list of the pull request's commits ends at `0123456789`: the head moved while it was read. — fix: Run `cargo xtask land --check 83` again once nothing is pushed to the branch."
        ]
    );
}

/// A list of commits that holds the head but ends at another commit is a
/// finding of the second reason.
///
/// Scenario: in the list of the commits of the pull request that may land,
/// the head and the commit before it are made to change places, so that
/// the head stands in the list and is not its last.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly the one finding that the list ends at
///   the commit that stood before the head.
#[test]
fn a_list_of_commits_that_holds_the_head_and_ends_elsewhere_is_a_finding() {
    let case = assert_may_land();
    let lines: Vec<&str> = case.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.contains("\"sha\":\"afe4349ab471263e3917b4183d11c3318c4db201\""))
        .expect("the head is in the list");
    let (before, head) = (lines[at - 1], lines[at]);
    let earlier: String = before
        .split_once("\"sha\":\"")
        .map(|(_, rest)| rest.chars().take(10).collect())
        .expect("the commit before the head names its id");
    let swapped = assert_edited(
        &case,
        &format!("{before}\n{head}"),
        &format!("{head}\n{before}"),
    );

    let run = checked(&swapped);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[land] pull/83:1: GitHub gives `afe4349ab4` as the head, and the list of the pull request's commits ends at `{earlier}`: the head moved while it was read. — fix: Run `cargo xtask land --check 83` again once nothing is pushed to the branch."
        )]
    );
}

/// A check that only another app reports, or that no app reports, is a
/// finding of the third reason.
///
/// Scenario: the suite that holds the run of `ci-ok` is said to be of the
/// app `99` instead of `15368`, the app that `.github/rules.toml` names, as
/// if GitHub's filter on the app let it through; then, as it was, that
/// suite is made to hold no run.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings, with exactly the one finding that no
///   `ci-ok` of the app `15368` is reported on the head, which tells the
///   caller to wait for the run, since `land` waits for nothing.
#[test]
fn a_check_that_only_another_app_or_no_app_reports_is_a_finding() {
    let other = checked(&assert_edited(
        &assert_may_land(),
        "{\"databaseId\":15368}",
        "{\"databaseId\":99}",
    ));
    let none = checked(&assert_edited(
        &assert_may_land(),
        "\"checkRuns\":{\"nodes\":[{\"databaseId\":136979210420,\"status\":\"COMPLETED\",\"conclusion\":\"SUCCESS\"}]}",
        "\"checkRuns\":{\"nodes\":[]}",
    ));

    assert_eq!(other.exit, Exit::Findings);
    assert_eq!(
        other.out,
        [format!(
            "[land] pull/83:1: No check `ci-ok` of the app `15368` is reported on the head `afe4349ab4`. — fix: {WAIT}"
        )]
    );
    assert_eq!(none.exit, Exit::Findings);
    assert_eq!(
        none.out,
        [format!(
            "[land] pull/83:1: No check `ci-ok` of the app `15368` is reported on the head `afe4349ab4`. — fix: {WAIT}"
        )]
    );
}

/// A check that has not ended, that failed, or that ended with no
/// conclusion is a finding of the third reason.
///
/// Scenario: the run of `ci-ok` on the head is made `IN_PROGRESS` with no
/// conclusion; then, as it was, `COMPLETED` and `FAILURE`; then
/// `COMPLETED` with no conclusion.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings, with exactly one finding;
/// - the first says the check has not ended and is `IN_PROGRESS`, and tells
///   the caller to wait;
/// - the second says it ended `FAILURE` and only `SUCCESS` lands, and tells
///   the caller to read the run's log;
/// - the third says it ended with no conclusion, with the same fix.
#[test]
fn a_check_that_has_not_ended_failed_or_has_no_conclusion_is_a_finding() {
    let ran = "\"status\":\"COMPLETED\",\"conclusion\":\"SUCCESS\"";
    let running = checked(&assert_edited(
        &assert_may_land(),
        ran,
        "\"status\":\"IN_PROGRESS\",\"conclusion\":null",
    ));
    let failed = checked(&assert_edited(
        &assert_may_land(),
        ran,
        "\"status\":\"COMPLETED\",\"conclusion\":\"FAILURE\"",
    ));
    let silent = checked(&assert_edited(
        &assert_may_land(),
        ran,
        "\"status\":\"COMPLETED\",\"conclusion\":null",
    ));

    let log = "— fix: Read the run's log, mend what it reports, and push: `land` judges the head that follows.";
    assert_eq!(running.exit, Exit::Findings);
    assert_eq!(
        running.out,
        [format!(
            "[land] pull/83:1: The check `ci-ok` on the head `afe4349ab4` has not ended: it is `IN_PROGRESS`. — fix: {WAIT}"
        )]
    );
    assert_eq!(failed.exit, Exit::Findings);
    assert_eq!(
        failed.out,
        [format!(
            "[land] pull/83:1: The check `ci-ok` on the head `afe4349ab4` ended `FAILURE`, and only `SUCCESS` lands. {log}"
        )]
    );
    assert_eq!(silent.exit, Exit::Findings);
    assert_eq!(
        silent.out,
        [format!(
            "[land] pull/83:1: The check `ci-ok` on the head `afe4349ab4` ended with no conclusion, and only `SUCCESS` lands. {log}"
        )]
    );
}

/// The latest run of the check decides, wherever GitHub lists it.
///
/// Scenario: the suite of the app `15368` is made to hold two runs of
/// `ci-ok`: first a later run, `136979210421`, that failed, then the
/// recorded one, `136979210420`, that succeeded; then, as it was, an
/// earlier run, `136979210419`, that failed, listed before the recorded
/// one.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - the first exits with findings, with exactly one finding that the check
///   ended `FAILURE`;
/// - the second exits clean, since its latest run succeeded.
#[test]
fn the_latest_run_of_the_check_decides_wherever_github_lists_it() {
    let recorded = "{\"databaseId\":136979210420,";
    let later = checked(&assert_edited(
        &assert_may_land(),
        recorded,
        &format!(
            "{{\"databaseId\":136979210421,\"status\":\"COMPLETED\",\"conclusion\":\"FAILURE\"}},{recorded}"
        ),
    ));
    let earlier = checked(&assert_edited(
        &assert_may_land(),
        recorded,
        &format!(
            "{{\"databaseId\":136979210419,\"status\":\"COMPLETED\",\"conclusion\":\"FAILURE\"}},{recorded}"
        ),
    ));

    assert_eq!(later.exit, Exit::Findings);
    assert_eq!(
        later.out,
        [
            "[land] pull/83:1: The check `ci-ok` on the head `afe4349ab4` ended `FAILURE`, and only `SUCCESS` lands. — fix: Read the run's log, mend what it reports, and push: `land` judges the head that follows."
        ]
    );
    assert_eq!(earlier.exit, Exit::Clean);
}

/// A record whose counts do not add up to its findings is a finding of the
/// fifth reason, one for each such line, in their order.
///
/// Scenario: in the description of the pull request that may land, the
/// first record line is made to answer 6 of its 7 findings, and the
/// follow-up's to answer 7 of its 6.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly two findings, the first record's with
///   its 7 counted and 6 answered, then the follow-up's with 6 counted and
///   7 answered, each quoting its line.
#[test]
fn a_record_whose_counts_do_not_add_up_to_its_findings_is_a_finding_for_each_line() {
    let case = assert_edited(
        &assert_may_land(),
        "fixed 7, declined 0",
        "fixed 6, declined 0",
    );
    let case = assert_edited(
        &case,
        "6 findings: fixed 6, declined 0",
        "6 findings: fixed 6, declined 1",
    );

    let run = checked(&case);

    let fix = "— fix: Give each finding its verdict, fixed, declined with its reason or deferred, as the skill `triaging-review` says, and write the counts that add up to the findings.";
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            format!(
                "[land] pull/83:1: The record `first · xhigh · cap 12 · 1434 lines · head 9f16a8886c · 24 min · 7 findings: fixed 6, declined 0, deferred 0` counts 7 finding(s) and answers 6. {fix}"
            ),
            format!(
                "[land] pull/83:1: The record `follow-up · xhigh · cap 12 · 2987 lines · head ee08f38cc3 · 29 min · 6 findings: fixed 6, declined 1, deferred 0` counts 6 finding(s) and answers 7. {fix}"
            ),
        ]
    );
}

/// A line that opens as a record and is not in the form, no record line,
/// and no section are each a finding of the fifth reason.
///
/// Scenario: in the description of the pull request that may land, the
/// first record says `24 minutes` for `24 min`; then, as it was, both
/// records open with `once` and `later` instead of `first` and
/// `follow-up`; then its heading `## Review` is made `## Reviews`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings, with exactly one finding;
/// - the first quotes the line and gives the form whole;
/// - the second says that the section holds no record line;
/// - the third says that the description holds no section `## Review`.
#[test]
fn a_line_out_of_form_no_record_line_and_no_section_are_each_a_finding() {
    let out_of_form = checked(&assert_edited(
        &assert_may_land(),
        " · 24 min · ",
        " · 24 minutes · ",
    ));
    let unrecorded = assert_edited(&assert_may_land(), "- first · xhigh", "- once · xhigh");
    let unrecorded = checked(&assert_edited(
        &unrecorded,
        "- follow-up · xhigh",
        "- later · xhigh",
    ));
    let unsectioned = checked(&assert_edited(
        &assert_may_land(),
        "## Review\\n",
        "## Reviews\\n",
    ));

    assert_eq!(out_of_form.exit, Exit::Findings);
    assert_eq!(
        out_of_form.out,
        [format!(
            "[land] pull/83:1: The section `## Review` holds the line `first · xhigh · cap 12 · 1434 lines · head 9f16a8886c · 24 minutes · 7 findings: fixed 7, declined 0, deferred 0`, which opens as a record and is not in the form that `REVIEW.md` gives. — fix: Write it in that form: {FORM}."
        )]
    );
    assert_eq!(unrecorded.exit, Exit::Findings);
    assert_eq!(
        unrecorded.out,
        [format!(
            "[land] pull/83:1: The section `## Review` holds no record line in the form that `REVIEW.md` gives. — fix: Have the change reviewed against `REVIEW.md`, and add the line that the review leaves: {FORM}."
        )]
    );
    assert_eq!(unsectioned.exit, Exit::Findings);
    assert_eq!(
        unsectioned.out,
        [format!(
            "[land] pull/83:1: The description holds no section `## Review`. — fix: Add the section, with the line that each review left, in the form that `REVIEW.md` gives under \"The record a review leaves\": {FORM}."
        )]
    );
}

/// Unresolved review threads, counted over every page, are a finding of
/// the sixth reason.
///
/// Scenario: the threads of the pull request that may land are made two
/// pages: the first holds two unresolved threads and a resolved one, the
/// second one unresolved thread.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly one finding, which counts 3 unresolved
///   threads.
#[test]
fn unresolved_review_threads_counted_over_every_page_are_a_finding() {
    let page = |nodes: &str| {
        format!(
            "{{\"data\":{{\"repository\":{{\"pullRequest\":{{\"reviewThreads\":{{\"nodes\":[{nodes}],\"pageInfo\":{{\"hasNextPage\":false,\"endCursor\":null}}}}}}}}}}}}"
        )
    };
    let recorded = page("");
    let pages = format!(
        "{}\n{}",
        page("{\"isResolved\":false},{\"isResolved\":true},{\"isResolved\":false}"),
        page("{\"isResolved\":false}")
    );

    let run = checked(&assert_edited(&assert_may_land(), &recorded, &pages));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: 3 review thread(s) of the pull request are unresolved. — fix: Answer each thread and resolve it, as the skill `triaging-review` says, then run `cargo xtask land --check 83` again."
        ]
    );
}

/// The reasons are found in their order, through the last.
///
/// Scenario: the recorded answers of pull request 83, which is behind
/// `main` and changes a held path, are made by hand to hold every other
/// reason too: a draft, to merge into `release`, opened by `someone`, its
/// list of commits ending elsewhere, `ci-ok` failed, a record that does
/// not add up, an unresolved thread, a request for changes by the code
/// owner, a title with no scope and no section `## Task`; and git reads
/// back from the message a trailer that `land` did not write.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds thirteen findings, each holding the words of its
///   reason, in this order: the draft, the base, the author, the head that
///   moved, the check that failed, `main`'s tip, the record, the threads,
///   the code owner's stop, the held path with a last line of another head,
///   the title, the task, the trailers read back.
#[test]
fn the_reasons_are_found_in_their_order_through_the_last() {
    let case = assert_edited(OPEN_BEHIND, "\"draft\":false", "\"draft\":true");
    let case = assert_edited(&case, "\"base\":\"main\"", "\"base\":\"release\"");
    let case = assert_edited(
        &case,
        "\"author\":\"raufer\",\"author_id\":9954385",
        "\"author\":\"someone\",\"author_id\":2",
    );
    let case = assert_edited(
        &case,
        "--jq .[]|{login:.user.login,state}\n",
        "--jq .[]|{login:.user.login,state}\n{\"login\":\"raufer\",\"state\":\"CHANGES_REQUESTED\"}\n",
    );
    let case = assert_edited(
        &case,
        "\"sha\":\"afe4349ab471263e3917b4183d11c3318c4db201\"",
        "\"sha\":\"0123456789abcdef0123456789abcdef01234567\"",
    );
    let case = assert_edited(
        &case,
        "\"conclusion\":\"SUCCESS\"",
        "\"conclusion\":\"FAILURE\"",
    );
    let case = assert_edited(&case, "fixed 7, declined 0", "fixed 6, declined 0");
    let case = assert_edited(
        &case,
        "\"nodes\":[],\"pageInfo\"",
        "\"nodes\":[{\"isResolved\":false}],\"pageInfo\"",
    );
    let case = assert_edited(&case, "\"title\":\"fix(xtask): ", "\"title\":\"fix: ");
    let case = assert_edited(&case, "## Task\\n", "## Tasks\\n");
    let fake = answering(&case).answering("land/83/message.txt", exits(0, "Fixes: a thing\n"));

    let run = run("land --check 83", &fake);

    let words = [
        "The pull request is a draft.",
        "is to merge into `release`",
        "opened by `someone`",
        "the head moved while it was read",
        "ended `FAILURE`",
        "does not hold `main`'s tip",
        "counts 7 finding(s) and answers 6",
        "1 review thread(s) of the pull request are unresolved",
        "the code owner `@raufer` that approves or asks for changes",
        "is of the head `ee08f38cc3`",
        "is not a conventional one",
        "holds no section `## Task`",
        "The trailers that git reads from the squashed commit's message are `Fixes: a thing`",
    ];
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out.len(), words.len());
    for (line, words) in run.out.iter().zip(words) {
        assert!(line.contains(words), "{line} holds no `{words}`");
    }
}
