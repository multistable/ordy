// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow, whole, as two tables: every step of every job,
//! with its script and each key it states, and every other key and value of
//! the workflow. The tests hold the workflow equal to them, so that a line
//! changed in the workflow is a line changed here: a script cannot be
//! weakened by an edit that keeps a required form. A key of a map follows a
//! full stop, a place in a list is its number, and a value is its text.

use super::scripts::{
    ASK_THE_PLANNER_OF_THE_BASE, CHECK_THE_TOOL_AGAINST_THE_HASH_THAT_PLAN_TOOK,
    CLEAR_WHAT_THE_STAGES_WROTE, DOWNLOAD_WHAT_THE_LOCKFILE_NAMES,
    HOLD_A_SCANNER_THAT_THE_CHANGE_BRINGS_TO_THE_SAME_CANARY, HOLD_EVERY_TEST_THAT_THE_BASE_RUNS,
    HOLD_EVERY_TOOL_TO_ITS_PIN, HOLD_THE_SCANNER_TO_ITS_CANARY,
    INSTALL_EACH_PINNED_TOOL_FROM_ITS_RELEASE_S_ARCHIVE, INSTALL_THE_PINNED_RUST_TOOLCHAIN,
    INSTALL_THE_PYTHONS_THAT_THE_MEMBER_S_TESTS_RUN_AS_CHILDREN,
    INSTALL_ZSH_THE_SECOND_SHELL_OF_THE_CASES, JUDGE_EVERY_STAGE_A_CHANGE_AGAINST_ITS_BASE,
    JUDGE_THE_RUN, KEEP_THE_TOOLS_OUTSIDE_THE_CHECKOUT,
    LIST_THE_TESTS_THAT_THE_RUNNER_RUNS_AT_THE_BASE,
    LIST_THE_TESTS_THAT_THE_RUNNER_RUNS_IN_THE_CHANGE,
    MAKE_EVERY_TRACKED_FILE_NEWER_THAN_THE_RESTORED_BUILD, PLAN_WHAT_THE_RUN_IS_DUE,
    READ_THIS_ATTEMPT_S_JOBS, SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES,
    TAKE_THE_SCANNER_FROM_THE_BASE_S_TABLE, TAKE_THE_TOOL_S_SHA_256, THE_PLAN_ANSWERED,
};

/// Holds one step of the workflow.
pub(super) struct Step {
    /// The job that holds it.
    pub(super) job: &'static str,
    /// Its `name`, or its `uses` where it states no name.
    pub(super) name: &'static str,
    /// Each key that it states beside its name and its script, with its
    /// value, by key: `id`, `if`, `uses`, and each key of `with` and of `env`.
    pub(super) keys: &'static [(&'static str, &'static str)],
    /// Its script, whole; none where it uses an action.
    pub(super) run: Option<&'static str>,
}

/// Every step of the workflow, job by job, in the workflow's order.
pub(super) const STEPS: [Step; 41] = [
    Step {
        job: "plan",
        name: "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        keys: &[
            (
                "uses",
                "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            ),
            ("with.fetch-depth", "0"),
            ("with.persist-credentials", "false"),
        ],
        run: None,
    },
    Step {
        job: "plan",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "plan",
        name: "Restore the build that main kept",
        keys: &[
            ("id", "cache"),
            (
                "uses",
                "actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9",
            ),
            (
                "with.key",
                "build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml', 'Cargo.lock') }}",
            ),
            (
                "with.path",
                "~/.cargo/registry/index\n~/.cargo/registry/cache\ntarget\n",
            ),
        ],
        run: None,
    },
    Step {
        job: "plan",
        name: "Make every tracked file newer than the restored build",
        keys: &[],
        run: Some(MAKE_EVERY_TRACKED_FILE_NEWER_THAN_THE_RESTORED_BUILD),
    },
    Step {
        job: "plan",
        name: "Ask the planner of the base",
        keys: &[
            ("env.BASE", "${{ github.event.pull_request.base.sha }}"),
            ("env.CHANGE", "${{ github.sha }}"),
            ("env.EVENT", "${{ github.event_name }}"),
        ],
        run: Some(ASK_THE_PLANNER_OF_THE_BASE),
    },
    Step {
        job: "plan",
        name: "Plan what the run is due",
        keys: &[
            ("env.BASE", "${{ github.event.pull_request.base.sha }}"),
            ("env.EVENT", "${{ github.event_name }}"),
            ("id", "plan"),
        ],
        run: Some(PLAN_WHAT_THE_RUN_IS_DUE),
    },
    Step {
        job: "plan",
        name: "Take the tool's SHA-256",
        keys: &[("id", "hash")],
        run: Some(TAKE_THE_TOOL_S_SHA_256),
    },
    Step {
        job: "plan",
        name: "Keep the tool for ci-ok",
        keys: &[
            ("id", "keep"),
            (
                "uses",
                "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            ),
            ("with.if-no-files-found", "error"),
            ("with.name", "xtask"),
            ("with.overwrite", "true"),
            ("with.path", "target/debug/xtask"),
            ("with.retention-days", "1"),
        ],
        run: None,
    },
    Step {
        job: "verify",
        name: "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        keys: &[
            (
                "uses",
                "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            ),
            ("with.fetch-depth", "0"),
            ("with.persist-credentials", "false"),
        ],
        run: None,
    },
    Step {
        job: "verify",
        name: "Keep the tools outside the checkout",
        keys: &[],
        run: Some(KEEP_THE_TOOLS_OUTSIDE_THE_CHECKOUT),
    },
    Step {
        job: "verify",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "verify",
        name: "Restore the build that main kept",
        keys: &[
            ("id", "cache"),
            (
                "uses",
                "actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9",
            ),
            (
                "with.key",
                "build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml', 'Cargo.lock') }}",
            ),
            (
                "with.path",
                "~/.cargo/registry/index\n~/.cargo/registry/cache\ntarget\n",
            ),
        ],
        run: None,
    },
    Step {
        job: "verify",
        name: "Make every tracked file newer than the restored build",
        keys: &[],
        run: Some(MAKE_EVERY_TRACKED_FILE_NEWER_THAN_THE_RESTORED_BUILD),
    },
    Step {
        job: "verify",
        name: "Install each pinned tool from its release's archive",
        keys: &[],
        run: Some(INSTALL_EACH_PINNED_TOOL_FROM_ITS_RELEASE_S_ARCHIVE),
    },
    Step {
        job: "verify",
        name: "Download what the lockfile names",
        keys: &[],
        run: Some(DOWNLOAD_WHAT_THE_LOCKFILE_NAMES),
    },
    Step {
        job: "verify",
        name: "Hold every tool to its pin",
        keys: &[],
        run: Some(HOLD_EVERY_TOOL_TO_ITS_PIN),
    },
    Step {
        job: "verify",
        name: "Install zsh, the second shell of the cases",
        keys: &[],
        run: Some(INSTALL_ZSH_THE_SECOND_SHELL_OF_THE_CASES),
    },
    Step {
        job: "verify",
        name: "Install the Pythons that the member's tests run as children",
        keys: &[],
        run: Some(INSTALL_THE_PYTHONS_THAT_THE_MEMBER_S_TESTS_RUN_AS_CHILDREN),
    },
    Step {
        job: "verify",
        name: "Judge every stage, a change against its base",
        keys: &[("env.AGAINST", "${{ needs.plan.outputs.against }}")],
        run: Some(JUDGE_EVERY_STAGE_A_CHANGE_AGAINST_ITS_BASE),
    },
    Step {
        job: "verify",
        name: "Clear what the stages wrote",
        keys: &[],
        run: Some(CLEAR_WHAT_THE_STAGES_WROTE),
    },
    Step {
        job: "verify",
        name: "Keep the build for later runs",
        keys: &[
            (
                "if",
                "${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.cache.outputs.cache-hit != 'true' }}",
            ),
            (
                "uses",
                "actions/cache/save@55cc8345863c7cc4c66a329aec7e433d2d1c52a9",
            ),
            (
                "with.key",
                "build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml', 'Cargo.lock') }}",
            ),
            (
                "with.path",
                "~/.cargo/registry/index\n~/.cargo/registry/cache\ntarget\n",
            ),
        ],
        run: None,
    },
    Step {
        job: "listed",
        name: "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        keys: &[
            (
                "uses",
                "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            ),
            ("with.fetch-depth", "0"),
            ("with.persist-credentials", "false"),
        ],
        run: None,
    },
    Step {
        job: "listed",
        name: "Keep the tools outside the checkout",
        keys: &[],
        run: Some(KEEP_THE_TOOLS_OUTSIDE_THE_CHECKOUT),
    },
    Step {
        job: "listed",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "listed",
        name: "Restore the build that main kept",
        keys: &[
            ("id", "cache"),
            (
                "uses",
                "actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9",
            ),
            (
                "with.key",
                "build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml', 'Cargo.lock') }}",
            ),
            (
                "with.path",
                "~/.cargo/registry/index\n~/.cargo/registry/cache\ntarget\n",
            ),
        ],
        run: None,
    },
    Step {
        job: "listed",
        name: "Make every tracked file newer than the restored build",
        keys: &[],
        run: Some(MAKE_EVERY_TRACKED_FILE_NEWER_THAN_THE_RESTORED_BUILD),
    },
    Step {
        job: "listed",
        name: "Install each pinned tool from its release's archive",
        keys: &[],
        run: Some(INSTALL_EACH_PINNED_TOOL_FROM_ITS_RELEASE_S_ARCHIVE),
    },
    Step {
        job: "listed",
        name: "List the tests that the runner runs at the base",
        keys: &[("env.AGAINST", "${{ needs.plan.outputs.against }}")],
        run: Some(LIST_THE_TESTS_THAT_THE_RUNNER_RUNS_AT_THE_BASE),
    },
    Step {
        job: "listed",
        name: "List the tests that the runner runs in the change",
        keys: &[],
        run: Some(LIST_THE_TESTS_THAT_THE_RUNNER_RUNS_IN_THE_CHANGE),
    },
    Step {
        job: "listed",
        name: "Hold every test that the base runs",
        keys: &[("env.AGAINST", "${{ needs.plan.outputs.against }}")],
        run: Some(HOLD_EVERY_TEST_THAT_THE_BASE_RUNS),
    },
    Step {
        job: "scan",
        name: "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        keys: &[
            (
                "uses",
                "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            ),
            ("with.fetch-depth", "0"),
            ("with.persist-credentials", "false"),
        ],
        run: None,
    },
    Step {
        job: "scan",
        name: "Take the scanner from the base's table",
        keys: &[
            ("env.BASE", "${{ github.event.pull_request.base.sha }}"),
            ("env.BEFORE", "${{ github.event.before }}"),
            ("env.EVENT", "${{ github.event_name }}"),
        ],
        run: Some(TAKE_THE_SCANNER_FROM_THE_BASE_S_TABLE),
    },
    Step {
        job: "scan",
        name: "Hold the scanner to its canary",
        keys: &[],
        run: Some(HOLD_THE_SCANNER_TO_ITS_CANARY),
    },
    Step {
        job: "scan",
        name: "Scan the commits that the run judges",
        keys: &[("env.CHANGE", "${{ github.sha }}")],
        run: Some(SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES),
    },
    Step {
        job: "scan",
        name: "Hold a scanner that the change brings to the same canary",
        keys: &[],
        run: Some(HOLD_A_SCANNER_THAT_THE_CHANGE_BRINGS_TO_THE_SAME_CANARY),
    },
    Step {
        job: "ci-ok",
        name: "The plan answered",
        keys: &[("env.PLAN", "${{ needs.plan.result }}")],
        run: Some(THE_PLAN_ANSWERED),
    },
    Step {
        job: "ci-ok",
        name: "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        keys: &[
            (
                "uses",
                "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            ),
            ("with.persist-credentials", "false"),
            ("with.sparse-checkout", ".github/workflows"),
        ],
        run: None,
    },
    Step {
        job: "ci-ok",
        name: "Fetch the tool that plan built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            ("with.artifact-ids", "${{ needs.plan.outputs.artifact }}"),
            ("with.path", "${{ runner.temp }}/fetched"),
        ],
        run: None,
    },
    Step {
        job: "ci-ok",
        name: "Check the tool against the hash that plan took",
        keys: &[("env.SHA256", "${{ needs.plan.outputs.sha256 }}")],
        run: Some(CHECK_THE_TOOL_AGAINST_THE_HASH_THAT_PLAN_TOOK),
    },
    Step {
        job: "ci-ok",
        name: "Read this attempt's jobs",
        keys: &[("env.GH_TOKEN", "${{ github.token }}")],
        run: Some(READ_THIS_ATTEMPT_S_JOBS),
    },
    Step {
        job: "ci-ok",
        name: "Judge the run",
        keys: &[("env.DUE", "${{ needs.plan.outputs.due }}")],
        run: Some(JUDGE_THE_RUN),
    },
];

/// Every key of the workflow outside its jobs' steps, with its value, by key.
pub(super) const REST: [(&str, &str); 38] = [
    (
        "concurrency.cancel-in-progress",
        "${{ github.event_name == 'pull_request' }}",
    ),
    (
        "concurrency.group",
        "${{ github.workflow }}-${{ github.event.pull_request.number || github.sha }}",
    ),
    ("env.CARGO_INCREMENTAL", "0"),
    ("env.CARGO_PROFILE_DEV_DEBUG", "line-tables-only"),
    ("env.CARGO_TERM_COLOR", "never"),
    ("jobs.ci-ok.if", "${{ always() }}"),
    ("jobs.ci-ok.needs.0", "plan"),
    ("jobs.ci-ok.needs.1", "verify"),
    ("jobs.ci-ok.needs.2", "listed"),
    ("jobs.ci-ok.needs.3", "scan"),
    ("jobs.ci-ok.permissions.actions", "read"),
    ("jobs.ci-ok.permissions.contents", "read"),
    ("jobs.ci-ok.runs-on", "ubuntu-26.04"),
    ("jobs.ci-ok.timeout-minutes", "10"),
    (
        "jobs.listed.if",
        "${{ contains(format(' {0} ', needs.plan.outputs.due), ' listed ') }}",
    ),
    ("jobs.listed.needs", "plan"),
    ("jobs.listed.permissions.contents", "read"),
    ("jobs.listed.runs-on", "ubuntu-26.04"),
    ("jobs.listed.timeout-minutes", "30"),
    (
        "jobs.plan.outputs.against",
        "${{ steps.plan.outputs.against }}",
    ),
    (
        "jobs.plan.outputs.artifact",
        "${{ steps.keep.outputs.artifact-id }}",
    ),
    ("jobs.plan.outputs.due", "${{ steps.plan.outputs.due }}"),
    (
        "jobs.plan.outputs.sha256",
        "${{ steps.hash.outputs.sha256 }}",
    ),
    ("jobs.plan.permissions.contents", "read"),
    ("jobs.plan.runs-on", "ubuntu-26.04"),
    ("jobs.plan.timeout-minutes", "15"),
    ("jobs.scan.permissions.contents", "read"),
    ("jobs.scan.runs-on", "ubuntu-26.04"),
    ("jobs.scan.timeout-minutes", "5"),
    (
        "jobs.verify.if",
        "${{ contains(format(' {0} ', needs.plan.outputs.due), ' verify ') }}",
    ),
    ("jobs.verify.needs", "plan"),
    ("jobs.verify.permissions.contents", "read"),
    ("jobs.verify.runs-on", "ubuntu-26.04"),
    ("jobs.verify.timeout-minutes", "30"),
    ("name", "ci"),
    ("on.pull_request", "null"),
    ("on.push.branches.0", "main"),
    ("permissions", "{}"),
];
