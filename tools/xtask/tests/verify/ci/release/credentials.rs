// SPDX-License-Identifier: MIT OR Apache-2.0
//! What could reach a step of the release's workflow, held by its own
//! allow-lists through the holder of `../credentials/`:
//! no upload, tag or release can authenticate without an identity token, a
//! secret or the run's token, so the workflow is held to admit a credential
//! to one job alone by structure, whatever its scripts say. Its trigger with
//! its one input, its permissions, every expression, every action and every
//! key of the workflow, of a job, of a step and of an `env` are each one of
//! a fixed list written out here, its runners each one of the list that
//! every workflow runs on (`../runners/`), and anything else is a finding,
//! in any spelling. The one job that publishes, `publish`, runs in
//! the environment `release`, whose approval it waits for, on the one
//! condition that the run asks to publish and is on `main`; it alone is
//! granted an identity token, and it alone reads the run's token. No
//! expression anywhere reads a secret. A list of refused spellings over the
//! other jobs' scripts stays beside them as a tripwire for the plain ones
//! alone: a script can always be written another way, and the hold is that
//! no credential reaches it.

use super::whole::FILE;
use crate::ci::credentials::{ATTEST, CHECKOUT, DOWNLOAD, Lists, PUBLISH, Publishing, UPLOAD};
use crate::ci::runners::RUNNERS;

/// The keys that the workflow states at its top.
const TOP_KEYS: [&str; 5] = ["name", "on", "permissions", "env", "jobs"];

/// The keys that a job states.
const JOB_KEYS: [&str; 8] = [
    "needs",
    "runs-on",
    "timeout-minutes",
    "permissions",
    "defaults",
    "env",
    "outputs",
    "steps",
];

/// The keys that a step states.
const STEP_KEYS: [&str; 7] = ["name", "id", "uses", "with", "env", "run", "if"];

/// The variables that the workflow's `env` or a step's sets.
const ENV_KEYS: [&str; 4] = [
    "CARGO_TERM_COLOR",
    "CARGO_INCREMENTAL",
    "REF",
    "UV_PYTHON_PREFERENCE",
];

/// The variables that a job's `env` sets: the job's system, its runner's
/// triple, the tools it fetches for that triple, and the folder of the
/// wheels it runs. `TOOLS` and `TRIPLE` are set here alone, so that what
/// a job fetches is read from one place.
const JOB_ENV_KEYS: [&str; 4] = ["SYSTEM", "TRIPLE", "TOOLS", "WHEELS"];

/// Every expression that the workflow holds, byte for byte: the ref, the
/// summary's condition, and the ids of the artefacts that jobs keep and
/// fetch.
const EXPRESSIONS: [&str; 9] = [
    "${{ github.ref }}",
    "${{ always() }}",
    "${{ steps.keep.outputs.artifact-id }}",
    "${{ needs.notices.outputs.artifact }}",
    "${{ needs.linux.outputs.artifact }}",
    "${{ needs.linux-arm.outputs.artifact }}",
    "${{ needs.macos-arm64.outputs.artifact }}",
    "${{ needs.macos-x86_64.outputs.artifact }}",
    "${{ needs.windows.outputs.artifact }}",
];

/// Every condition that a step runs on, byte for byte.
const CONDITIONS: [&str; 1] = ["${{ always() }}"];

/// The one input that a start by hand takes, as JSON: whether to publish,
/// a boolean that is false unless it is given.
const INPUTS: &str = "{\"publish\":{\"description\":\"Publish the alpha that the commit states, after the approval of the environment release: ordy and then ordy-api to Python's package index, then the GitHub release and its tag. A run on main alone may; unticked, the run is a dry run.\",\"type\":\"boolean\",\"default\":false}}";

/// The one job that publishes: in the environment `release`, on a run that
/// asks for it from `main`, in a concurrency group of its own that keeps a
/// second run waiting, granted to write the repository's contents and
/// its attestations and to ask for an identity token; with the two actions
/// that attest and upload, a checkout of the commit and its parent, the id
/// of the artefact that the job `installers` keeps, the run's token and the
/// path of the attestation that the run made, each in a step's `env` where
/// a script reads it; with one step alone on a condition, the one that says
/// how to finish an upload that stopped; keeping what the GitHub release
/// attaches with the run before it uploads, by an artefact that a second
/// attempt of the run overwrites; and its steps in their order.
const PUBLISHING: Publishing = Publishing {
    job: "publish",
    environment: "release",
    condition: "${{ inputs.publish && github.ref == 'refs/heads/main' }}",
    concurrency: r#"{"group":"release-publish","cancel-in-progress":false}"#,
    permissions: &[
        ("contents", "write"),
        ("id-token", "write"),
        ("attestations", "write"),
    ],
    actions: &[ATTEST, PUBLISH],
    forms: &[
        (CHECKOUT, r#"{"fetch-depth":2,"persist-credentials":false}"#),
        (
            UPLOAD,
            r#"{"name":"release-github","path":"release-github/","retention-days":1,"if-no-files-found":"error","overwrite":true}"#,
        ),
    ],
    expressions: &[
        "${{ needs.installers.outputs.artifact }}",
        "${{ github.token }}",
        "${{ steps.attest.outputs.bundle-path }}",
        "${{ steps.upload.outcome }}",
    ],
    env_keys: &["GH_TOKEN", "BUNDLE", "UPLOADED"],
    conditions: &[(
        "Say how to finish an upload that stopped",
        "${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}",
    )],
    keeps: "release-github/",
    order: &ORDER,
};

/// The steps of the job `publish` after it gathers, in the order that they
/// run.
const ORDER: [&str; 10] = [
    "Refuse a commit that did not add the release entry of its version",
    "Put the schemas and the registry beside what the release attaches",
    "Write the release entry as JSON, and sum what the release attaches",
    "Attest each artefact's provenance",
    "Put the attestation beside what the release attaches",
    "Keep what the GitHub release attaches with the run",
    "Upload the distribution ordy to Python's package index, by trusted publishing",
    "Upload the distribution ordy-api to Python's package index, by trusted publishing",
    "Say how to finish an upload that stopped",
    "Make the GitHub release, a pre-release, and its tag last",
];

/// The release's allow-lists, as the holder takes them.
const RELEASE: Lists = Lists {
    trigger: "workflow_dispatch",
    inputs: Some(INPUTS),
    top_keys: &TOP_KEYS,
    job_keys: &JOB_KEYS,
    step_keys: &STEP_KEYS,
    runners: &RUNNERS,
    env_keys: &ENV_KEYS,
    job_env_keys: &JOB_ENV_KEYS,
    permissions: &[("contents", "read")],
    actions: &[CHECKOUT, UPLOAD, DOWNLOAD],
    expressions: &EXPRESSIONS,
    conditions: &CONDITIONS,
    publishing: Some(PUBLISHING),
};

/// Returns a sentence for each thing in the release's workflow, whose text
/// is `text`, that its allow-lists do not admit, and for each plain
/// spelling that the tripwire finds, or the one sentence that refuses its
/// text; nothing for a workflow that no credential can reach but its job
/// that publishes, as that job's lists admit.
pub(crate) fn reaching(text: &str) -> Vec<String> {
    crate::ci::credentials::reaching(FILE, text, &RELEASE)
}

/// Returns what [`reaching`] returns of the workflow whose text is `text`,
/// held to the release's lists with `conditions` in place of the
/// conditions that they give the steps of the job that publishes: a
/// workflow and its lists edited together.
pub(super) fn reaching_with_conditions(
    text: &str,
    conditions: &'static [(&'static str, &'static str)],
) -> Vec<String> {
    let lists = Lists {
        publishing: Some(Publishing {
            conditions,
            ..PUBLISHING
        }),
        ..RELEASE
    };
    crate::ci::credentials::reaching(FILE, text, &lists)
}
