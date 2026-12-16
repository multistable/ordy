// SPDX-License-Identifier: MIT OR Apache-2.0
//! `land` over what `gh` and git answered for three real pull requests of
//! this repository, as they were recorded.

use xtask::finding::Exit;

use super::{CLOSED, MERGED, OPEN_BEHIND, answering};
use crate::fake::run;

/// A merged pull request is held by that alone, and nothing is merged.
///
/// Scenario: `land 91` runs over what `gh` and git answered for pull
/// request 91, which is merged; it is asked to land, not only to check.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds exactly one finding of `land`, which says that
///   the pull request is merged and names the command that lists the open
///   ones;
/// - no merge is asked of GitHub.
#[test]
fn a_merged_pull_request_is_held_by_that_alone_and_nothing_is_merged() {
    let fake = answering(MERGED);

    let run = run("land 91", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/91:1: The pull request is merged already, and nothing lands twice. — fix: Name a pull request that is open: `gh pr list --state open` lists them."
        ]
    );
    assert_eq!(fake.lines("/merge"), Vec::<String>::new());
}

/// A closed pull request is held by that alone, whatever else would hold it.
///
/// Scenario: `land --check 92` runs over what `gh` and git answered for
/// pull request 92, which is closed without a merge, is a draft, is to
/// merge into a branch other than `main`, and is five commits behind it.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds exactly one finding, which says that the pull
///   request is closed and names the command that reopens it: the draft,
///   the base and the tip of `main` are not judged.
#[test]
fn a_closed_pull_request_is_held_by_that_alone_whatever_else_would_hold_it() {
    let run = run("land --check 92", &answering(CLOSED));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/92:1: The pull request is closed, and a closed pull request does not land. — fix: Reopen it with `gh pr reopen 92` if it is to land, and run `cargo xtask land --check 92` again."
        ]
    );
}

/// An open pull request behind `main` that changes a held path is held by
/// both, in the order of the reasons, and nothing is merged.
///
/// Scenario: `land 83` runs over what `gh` and git answered for pull
/// request 83: open, green, one commit behind `main`, with
/// `.claude/hooks/hook.sh` among its files and two record lines under
/// `## Review`, a `first` and a `follow-up` of the head `ee08f38cc3`; it is
/// asked to land.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds exactly two findings, the branch behind
///   `main`'s tip `6901dffa6a` by one commit first, then the held path with
///   its last record line of `ee08f38cc3`;
/// - no merge is asked of GitHub.
#[test]
fn an_open_pull_request_behind_main_that_changes_a_held_path_is_held_by_both_in_order() {
    let fake = answering(OPEN_BEHIND);

    let run = run("land 83", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: The branch does not hold `main`'s tip `6901dffa6a`: `main` holds 1 commit(s) that the head `afe4349ab4` does not. — fix: Merge `origin/main` into the branch and push it, then run `cargo xtask land --check 83` again: `land` updates no branch and rewrites none.",
            "[land] pull/83:1: The pull request changes the held path(s) `.claude/hooks/hook.sh` and `GOVERNANCE.md`, and the last record line of the section `## Review` is of the head `ee08f38cc3`, where `land` judges the head `afe4349ab4`: no read of this head is recorded. — fix: Have the commits after `ee08f38cc3` read against `REVIEW.md` by an agent that did not write them, and add the `follow-up` line that the read leaves after the others, then run `cargo xtask land --check 83` again: a read of an earlier head does not count.",
        ]
    );
    assert_eq!(fake.lines("/merge"), Vec::<String>::new());
}

/// The trailers are read from the message of each commit that is no merge,
/// and of no merge, by git's own parser given every message at once.
///
/// Scenario: `land --check 83` runs over the recorded answers of pull
/// request 83, whose 34 commits hold 6 merges of `main`, the first of
/// them `f95900ce1`, and whose head's message opens `test(xtask): a stop
/// with no grace`.
///
/// Expected behavior:
/// - git's parser runs on the commits' messages, as `git interpret-trailers
///   --parse --no-divider --` and the files, and then once more, on the
///   composed message alone;
/// - it is given 28 files, each under `/r/target/xtask/land/83/` and named
///   for a commit;
/// - the message of the merge `f95900ce1` is written to no file, and the
///   message of the head is written whole to its own.
#[test]
fn the_trailers_are_read_by_git_from_the_message_of_each_commit_that_is_no_merge() {
    let fake = answering(OPEN_BEHIND);

    run("land --check 83", &fake);

    let parsed = fake.lines("git interpret-trailers");
    assert_eq!(parsed.len(), 2);
    assert!(parsed[1].ends_with("-- /r/target/xtask/land/83/message.txt"));
    let files: Vec<&str> = parsed[0]
        .strip_prefix("git interpret-trailers --parse --no-divider -- ")
        .expect("the parser is given its options, then the files")
        .split(' ')
        .collect();
    assert_eq!(files.len(), 28);
    let named = |file: &&str| {
        file.strip_prefix("/r/target/xtask/land/83/")
            .and_then(|name| name.strip_suffix(".txt"))
            .is_some_and(|sha| sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()))
    };
    assert!(files.iter().all(named));
    assert!(!files.iter().any(|file| file.contains("f95900ce1")));
    let head = fake
        .written("/r/target/xtask/land/83/afe4349ab471263e3917b4183d11c3318c4db201.txt")
        .expect("the head's message is written");
    assert!(head.starts_with("test(xtask): a stop with no grace"));
    assert!(head.ends_with("Co-Authored-By: A Writer <writer@example.org>"));
}
