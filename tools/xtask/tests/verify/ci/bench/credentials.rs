// SPDX-License-Identifier: MIT OR Apache-2.0
//! What could reach a step of the benchmark's workflow, held by its own
//! allow-lists through the holder of `../credentials/`: it starts by hand
//! alone, grants nothing at its top and `contents: read` alone to each job,
//! names no environment, asks no identity token, holds no expression but
//! `always()`, so neither a secret nor the run's token, runs on a hosted
//! runner of the list that every workflow runs on (`../runners/`), and uses the
//! checkout with `persist-credentials: false` and the keeping of an
//! artefact, each by its full commit. An edit that changes the
//! workflow and its tables together still meets these lists.

use super::workflow::FILE;
use crate::ci::credentials::{CHECKOUT, Lists, UPLOAD};
use crate::ci::runners::RUNNERS;

/// The benchmark's allow-lists, as the holder takes them.
const BENCH: Lists = Lists {
    trigger: "workflow_dispatch",
    inputs: None,
    top_keys: &["name", "on", "permissions", "env", "jobs"],
    job_keys: &["runs-on", "timeout-minutes", "permissions", "steps"],
    step_keys: &["name", "uses", "with", "run", "if"],
    runners: &RUNNERS,
    env_keys: &["CARGO_TERM_COLOR", "CARGO_INCREMENTAL"],
    job_env_keys: &[],
    permissions: &[("contents", "read")],
    actions: &[CHECKOUT, UPLOAD],
    expressions: &["${{ always() }}"],
    conditions: &["${{ always() }}"],
    publishing: None,
};

/// Returns a sentence for each thing in the benchmark's workflow, whose text
/// is `text`, that its allow-lists do not admit, and for each plain
/// spelling that the tripwire finds, or the one sentence that refuses its
/// text; nothing for a workflow that no credential can reach.
pub(crate) fn reaching(text: &str) -> Vec<String> {
    crate::ci::credentials::reaching(FILE, text, &BENCH)
}
