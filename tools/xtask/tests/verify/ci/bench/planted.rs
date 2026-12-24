// SPDX-License-Identifier: MIT OR Apache-2.0
//! The benchmark's workflow held to admit no credential: as committed, and
//! with each of eight ways in planted in a copy of it, each found by the
//! allow-lists of `credentials.rs`.

use super::credentials::reaching;
use super::workflow::WORKFLOW;

/// The job `parse`, to its runner, as committed.
const RUNNER: &str = "  parse:\n    runs-on: ubuntu-24.04\n";

/// The time limit of the job `parse` and what it is granted, as committed.
const GRANTED: &str = "    timeout-minutes: 30\n    permissions:\n      contents: read\n";

/// The end of the checkout of the job `parse`, to the step after it, as
/// committed.
const CHECKED_OUT: &str =
    "          persist-credentials: false\n\n      - name: Install the pinned Rust toolchain\n";

/// Each fault: a text of the committed workflow, what it is replaced by,
/// and the sentences that the planted workflow gives.
const FAULTS: [(&str, &str, &[&str]); 8] = [
    (
        RUNNER,
        "  parse:\n    runs-on: ubuntu-24.04\n    environment: release\n",
        &["the job `parse` states `environment`"],
    ),
    (
        GRANTED,
        "    timeout-minutes: 30\n    permissions:\n      contents: read\n      id-token: write\n",
        &[
            "the job `parse` is granted {\"contents\":\"read\",\"id-token\":\"write\"}, where it is granted `contents: read` alone",
        ],
    ),
    (
        "  CARGO_INCREMENTAL: \"0\"\n",
        "  CARGO_INCREMENTAL: \"0\"\n  KEY: ${{ secrets.KEY }}\n",
        &[
            "the workflow sets `KEY` in its `env`",
            "the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list",
        ],
    ),
    (
        "      - name: Build the benchmark\n",
        "      - name: Build the benchmark\n        env:\n          GH_TOKEN: ${{ github.token }}\n",
        &[
            "a step of `parse` states `env`",
            "a step of `parse` sets `GH_TOKEN` in its `env`",
            "the workflow holds the expression `${{ github.token }}`, which is none of the list",
        ],
    ),
    (
        RUNNER,
        "  parse:\n    runs-on: self-hosted\n",
        &["the job `parse` runs on \"self-hosted\", which is no hosted runner of the list"],
    ),
    (
        CHECKED_OUT,
        "          persist-credentials: true\n\n      - name: Install the pinned Rust toolchain\n",
        &[
            "a step of `parse` gives its action {\"persist-credentials\":true}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        GRANTED,
        "    timeout-minutes: 30\n    permissions:\n      contents: write\n",
        &[
            "the job `parse` is granted {\"contents\":\"write\"}, where it is granted `contents: read` alone",
        ],
    ),
    (
        "on:\n  workflow_dispatch:\n",
        "on:\n  workflow_dispatch:\n  pull_request_target:\n",
        &[
            "the workflow starts on {\"workflow_dispatch\":null,\"pull_request_target\":null}, and not by hand alone",
        ],
    ),
];

/// No credential can reach a step of the workflow of the benchmark.
///
/// Scenario: the committed workflow is parsed and held to the benchmark's
/// allow-lists through the holder. Each thing found is a line of the
/// assertion's message.
///
/// Expected behavior:
/// - nothing is found: it starts by hand alone, grants nothing at its top
///   and `contents: read` alone to each job, holds no expression but
///   `always()`, and uses no action, key or runner outside its lists.
#[test]
fn no_credential_can_reach_a_step_of_the_workflow_of_the_benchmark() {
    let reached = reaching(WORKFLOW);

    assert!(reached.is_empty(), "{}", reached.join("\n"));
}

/// Each of eight ways in for a credential is found in the workflow of the benchmark.
///
/// Scenario: in turn, one text of the committed workflow is replaced by each
/// pair of `FAULTS`: the job given the environment `release`; an identity
/// token granted beside `contents: read`; a secret read in the workflow's
/// `env`; the run's token in a step's `env`; the job on a runner of its own;
/// the checkout keeping its credentials; the contents granted to write; and
/// a second trigger, `pull_request_target`.
///
/// Expected behavior:
/// - each text that a pair replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_of_eight_ways_in_for_a_credential_is_found_in_the_workflow_of_the_benchmark() {
    for (old, new, expected) in FAULTS {
        let planted = WORKFLOW.replacen(old, new, 1);
        let mut found = reaching(&planted);
        found.sort();
        let mut expected: Vec<String> = expected.iter().map(|line| (*line).to_owned()).collect();
        expected.sort();

        assert_eq!(WORKFLOW.matches(old).count(), 1, "{old}");
        assert_eq!(found, expected, "{new}");
    }
}
