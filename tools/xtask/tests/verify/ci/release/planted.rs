// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each way in for a credential, planted in a copy of the release's
//! workflow: in another case or another form of YAML, through an escape or
//! a context read whole, a key or a form of `with` that the lists
//! do not hold, and each is found by the allow-lists of `credentials.rs`;
//! each way to publish but the one job's, from `main`, in its environment,
//! with no secret; and the two plain spellings of an upload that the
//! tripwire finds. The faults stand in `planted/faults.rs`, a table for
//! each way in, and those of publishing in `planted/publishing.rs`; each
//! table is a test of its own, so that no one test parses every planted
//! copy of a workflow that long.

mod faults;
mod publishing;

use self::faults::{
    ACTIONS, EXPRESSIONS, GRANTS, KEYS, Planted, RUNNERS, TRIGGERS, UPLOADS, VARIABLES,
};
use self::publishing::{EDITED, ITS_OWN, ITS_STEPS, PUBLISHING};
use super::credentials::{reaching, reaching_with_conditions};
use super::whole::WORKFLOW;

/// Holds that the text that each of `faults` replaces stands once in the
/// committed workflow, and that the workflow with that text replaced gives
/// exactly the sentences beside the fault.
fn assert_each_planted_is_found(faults: &[Planted]) {
    for (old, new, expected) in faults {
        let planted = WORKFLOW.replacen(old, new, 1);
        let mut found = reaching(&planted);
        found.sort();
        let mut expected: Vec<String> = expected.iter().map(|line| (*line).to_owned()).collect();
        expected.sort();

        assert_eq!(WORKFLOW.matches(old).count(), 1, "{old}");
        assert_eq!(found, expected, "{new}");
    }
}

/// Each variable that an `env` sets where its list does not hold it is
/// found, and so is an `env` given as no map.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `VARIABLES`: `TOOLS` and `TRIPLE` in a step's `env` and
/// `TOOLS` in the workflow's, where a job's alone sets them; `BASH_ENV` in
/// the workflow's `env` and in a job's; and a step's `env` and the
/// workflow's given as no map.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_variable_that_an_env_sets_where_its_list_does_not_hold_it_is_found() {
    assert_each_planted_is_found(&VARIABLES);
}

/// Each secret or context that an expression or a condition reads is
/// found, in any spelling.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `EXPRESSIONS`: a secret read in upper, mixed and lower
/// case, as an index and through an escape of YAML; the run's context read
/// whole and its token as an index; a secret in a job's `env` and in its
/// outputs; and a step's condition written bare, which reads a secret.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_secret_or_context_that_an_expression_reads_is_found() {
    assert_each_planted_is_found(&EXPRESSIONS);
}

/// A trigger beside the start by hand, or a start by hand with other inputs
/// than its one, is found, and the start by hand with its one input, in two
/// more spellings, is not.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `TRIGGERS`: `workflow_call` beside the start by hand as a
/// list and as a map; the start by hand with no input; its input with a
/// default that publishes; another input in its place; and a push of a tag
/// beside it; and the committed trigger in the flow form of YAML, and with
/// its keys quoted and in another order, the controls.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it: the two
///   controls give none.
#[test]
fn a_trigger_beside_the_start_by_hand_is_found_and_the_start_by_hand_alone_is_not() {
    assert_each_planted_is_found(&TRIGGERS);
}

/// Each permission or environment granted beyond the lists is found, in
/// any spelling.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `GRANTS`: `environment` in another case, quoted and
/// through a merge key; an identity token in either case;
/// permissions given by an expression and given twice; and `write-all` at
/// the top.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it, and the
///   one that gives permissions twice, which does not parse, gives that it
///   does not read.
#[test]
fn each_permission_or_environment_granted_beyond_the_lists_is_found() {
    assert_each_planted_is_found(&GRANTS);
}

/// Each key that the lists do not hold, and each shell but bash, is found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `KEYS`: a step's own `shell`; a job, `called`, that calls
/// another workflow; `secrets`, `container`, `services` and `if` on a job;
/// `defaults` and `run-name` at the top; and a job's `defaults` with
/// another shell.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_key_that_the_lists_do_not_hold_and_each_shell_but_bash_is_found() {
    assert_each_planted_is_found(&KEYS);
}

/// Each action, and each form of `with`, that the lists do not hold is
/// found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `ACTIONS`: a local action; the checkout at another commit,
/// with its credentials kept and with a token given; and an artefact kept
/// for two days, with a key more, and fetched by its name.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_action_and_each_form_of_with_that_the_lists_do_not_hold_is_found() {
    assert_each_planted_is_found(&ACTIONS);
}

/// Each runner that the lists do not hold is found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `RUNNERS`: a job on a runner of its own, on another
/// hosted label, and on `ubuntu-latest` and on `windows-latest`, the two
/// labels that GitHub moves in place of the list's.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_runner_that_the_lists_do_not_hold_is_found() {
    assert_each_planted_is_found(&RUNNERS);
}

/// Each way to publish but the one job's, from `main`, in its environment
/// and with no secret, is found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `PUBLISHING`: the job `publish` on a condition that does
/// not ask for `main`, on one for another ref, on one that asks for `main`
/// or the input, on none, and on `always()`; the job with no environment,
/// with another, and with its own given as a map; an identity token granted
/// to the job `installers` and at the workflow's top, and the environment
/// given to `installers`; a secret given to the upload as its password, in
/// place of the run's token and in the job's `env`; and the run's token and
/// the upload in a step of `installers`.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_way_to_publish_but_the_one_job_s_is_found() {
    assert_each_planted_is_found(&PUBLISHING);
}

/// Each plain spelling of an upload is found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `UPLOADS`: the plain spellings `uv publish` and
/// `curl --upload-file`, each added to a script.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_plain_spelling_of_an_upload_is_found() {
    assert_each_planted_is_found(&UPLOADS);
}

/// What the job that publishes alone holds is found where it is changed or
/// held by another job.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `ITS_OWN`: the job `publish` with no concurrency, and with
/// one that cancels the run in progress; a concurrency given to the job
/// `installers`; the condition of the step that says how to finish an
/// upload that stopped given to a step of `installers`; the attestation
/// with a key beside its subjects; the upload with its attestations
/// turned off, and `ordy`'s and `ordy-api`'s each with the files that the
/// index holds skipped.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn what_the_publishing_job_alone_holds_is_found_changed_or_elsewhere() {
    assert_each_planted_is_found(&ITS_OWN);
}

/// How each step of the job that publishes runs is found where it is
/// changed or moved.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `ITS_STEPS`: the checkout of the job `publish` of its
/// commit alone, and of its whole history, and a checkout of two commits in
/// the job `windows-arm`; the step that keeps what the GitHub release
/// attaches taken away, moved after the upload, and keeping another path;
/// the upload on `always()` and the attestation on `!cancelled()`; the
/// job's condition, and the condition of the step that says how to finish
/// an upload, on the step that makes the GitHub release; and that step's
/// own condition taken away; and `ordy-api`'s upload before `ordy`'s.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_step_of_the_publishing_job_is_found_where_it_runs_otherwise() {
    assert_each_planted_is_found(&ITS_STEPS);
}

/// A status function on a step of the job that publishes is found though
/// its list is edited beside the workflow to give that step that condition:
/// the code, and not the list, names the one step that may run on one.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each fault of `EDITED`, and the planted workflow is held to the
/// release's lists with the conditions of the job `publish` that the fault
/// gives: the upload on `Always()`, in capitals, and the step that makes
/// the GitHub release on `success() || failure()`.
///
/// Expected behavior:
/// - each text that a fault replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn a_status_function_on_a_step_of_the_publishing_job_is_found_whatever_its_list_gives() {
    for (old, new, conditions, expected) in &EDITED {
        let planted = WORKFLOW.replacen(old, new, 1);
        let mut found = reaching_with_conditions(&planted, conditions);
        found.sort();
        let mut expected: Vec<String> = expected.iter().map(|line| (*line).to_owned()).collect();
        expected.sort();

        assert_eq!(WORKFLOW.matches(old).count(), 1, "{old}");
        assert_eq!(found, expected, "{new}");
    }
}
