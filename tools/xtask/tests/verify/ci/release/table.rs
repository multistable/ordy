// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow of the release, whole, as tables, in the form
//! of the first workflow's (`../table.rs`): every step of each job, in a
//! file of the job's own under `table/`, and here the jobs in their order
//! and every other key and value. The tests hold the workflow equal to
//! them.

mod guard;
mod installers;
mod linux;
mod linux_arm;
mod macos_arm64;
mod macos_x86_64;
mod notices;
mod publish;
mod windows;
mod windows_arm;

use crate::ci::table::Step;

/// Every job of the workflow, in its order, with its steps.
pub(super) const JOBS: [(&str, &[Step]); 10] = [
    ("ref", &guard::STEPS),
    ("notices", &notices::STEPS),
    ("linux", &linux::STEPS),
    ("linux-arm", &linux_arm::STEPS),
    ("macos-arm64", &macos_arm64::STEPS),
    ("macos-x86_64", &macos_x86_64::STEPS),
    ("windows", &windows::STEPS),
    ("windows-arm", &windows_arm::STEPS),
    ("installers", &installers::STEPS),
    ("publish", &publish::STEPS),
];

/// Every key of the workflow outside its jobs' steps, with its value, by key.
pub(super) const REST: [(&str, &str); 106] = [
    ("env.CARGO_INCREMENTAL", "0"),
    ("env.CARGO_TERM_COLOR", "never"),
    ("jobs.installers.env.TOOLS", "dist"),
    ("jobs.installers.env.TRIPLE", "x86_64-unknown-linux-gnu"),
    ("jobs.installers.needs.0", "ref"),
    ("jobs.installers.needs.1", "notices"),
    ("jobs.installers.needs.2", "linux"),
    ("jobs.installers.needs.3", "linux-arm"),
    ("jobs.installers.needs.4", "macos-arm64"),
    ("jobs.installers.needs.5", "macos-x86_64"),
    ("jobs.installers.needs.6", "windows"),
    ("jobs.installers.needs.7", "windows-arm"),
    (
        "jobs.installers.outputs.artifact",
        "${{ steps.keep.outputs.artifact-id }}",
    ),
    ("jobs.installers.permissions.contents", "read"),
    ("jobs.installers.runs-on", "ubuntu-26.04"),
    ("jobs.installers.timeout-minutes", "30"),
    ("jobs.linux-arm.env.SYSTEM", "linux-arm"),
    ("jobs.linux-arm.env.TOOLS", "dist"),
    ("jobs.linux-arm.env.TRIPLE", "aarch64-unknown-linux-gnu"),
    ("jobs.linux-arm.env.WHEELS", "release-in/linux"),
    ("jobs.linux-arm.needs.0", "ref"),
    ("jobs.linux-arm.needs.1", "notices"),
    ("jobs.linux-arm.needs.2", "linux"),
    (
        "jobs.linux-arm.outputs.artifact",
        "${{ steps.keep.outputs.artifact-id }}",
    ),
    ("jobs.linux-arm.permissions.contents", "read"),
    ("jobs.linux-arm.runs-on", "ubuntu-24.04-arm"),
    ("jobs.linux-arm.timeout-minutes", "30"),
    ("jobs.linux.env.SYSTEM", "linux"),
    ("jobs.linux.env.TOOLS", "dist zig"),
    ("jobs.linux.env.TRIPLE", "x86_64-unknown-linux-gnu"),
    ("jobs.linux.env.WHEELS", "release-out"),
    ("jobs.linux.needs.0", "ref"),
    ("jobs.linux.needs.1", "notices"),
    (
        "jobs.linux.outputs.artifact",
        "${{ steps.keep.outputs.artifact-id }}",
    ),
    ("jobs.linux.permissions.contents", "read"),
    ("jobs.linux.runs-on", "ubuntu-26.04"),
    ("jobs.linux.timeout-minutes", "60"),
    ("jobs.macos-arm64.env.SYSTEM", "macos-arm64"),
    ("jobs.macos-arm64.env.TOOLS", "dist"),
    ("jobs.macos-arm64.env.TRIPLE", "aarch64-apple-darwin"),
    ("jobs.macos-arm64.env.WHEELS", "release-out"),
    ("jobs.macos-arm64.needs.0", "ref"),
    ("jobs.macos-arm64.needs.1", "notices"),
    (
        "jobs.macos-arm64.outputs.artifact",
        "${{ steps.keep.outputs.artifact-id }}",
    ),
    ("jobs.macos-arm64.permissions.contents", "read"),
    ("jobs.macos-arm64.runs-on", "macos-15"),
    ("jobs.macos-arm64.timeout-minutes", "45"),
    ("jobs.macos-x86_64.env.SYSTEM", "macos-x86_64"),
    ("jobs.macos-x86_64.env.TOOLS", "dist"),
    ("jobs.macos-x86_64.env.TRIPLE", "x86_64-apple-darwin"),
    ("jobs.macos-x86_64.env.WHEELS", "release-out"),
    ("jobs.macos-x86_64.needs.0", "ref"),
    ("jobs.macos-x86_64.needs.1", "notices"),
    (
        "jobs.macos-x86_64.outputs.artifact",
        "${{ steps.keep.outputs.artifact-id }}",
    ),
    ("jobs.macos-x86_64.permissions.contents", "read"),
    ("jobs.macos-x86_64.runs-on", "macos-15-intel"),
    ("jobs.macos-x86_64.timeout-minutes", "45"),
    ("jobs.notices.env.TOOLS", "cargo-about"),
    ("jobs.notices.env.TRIPLE", "x86_64-unknown-linux-gnu"),
    ("jobs.notices.needs", "ref"),
    (
        "jobs.notices.outputs.artifact",
        "${{ steps.keep.outputs.artifact-id }}",
    ),
    ("jobs.notices.permissions.contents", "read"),
    ("jobs.notices.runs-on", "ubuntu-26.04"),
    ("jobs.notices.timeout-minutes", "15"),
    ("jobs.publish.concurrency.cancel-in-progress", "false"),
    ("jobs.publish.concurrency.group", "release-publish"),
    ("jobs.publish.environment", "release"),
    (
        "jobs.publish.if",
        "${{ inputs.publish && github.ref == 'refs/heads/main' }}",
    ),
    ("jobs.publish.needs.0", "linux"),
    ("jobs.publish.needs.1", "linux-arm"),
    ("jobs.publish.needs.2", "macos-arm64"),
    ("jobs.publish.needs.3", "macos-x86_64"),
    ("jobs.publish.needs.4", "windows"),
    ("jobs.publish.needs.5", "installers"),
    ("jobs.publish.permissions.attestations", "write"),
    ("jobs.publish.permissions.contents", "write"),
    ("jobs.publish.permissions.id-token", "write"),
    ("jobs.publish.runs-on", "ubuntu-26.04"),
    ("jobs.publish.timeout-minutes", "30"),
    ("jobs.ref.permissions.contents", "read"),
    ("jobs.ref.runs-on", "ubuntu-26.04"),
    ("jobs.ref.timeout-minutes", "5"),
    ("jobs.windows-arm.defaults.run.shell", "bash"),
    ("jobs.windows-arm.env.SYSTEM", "windows-arm"),
    ("jobs.windows-arm.env.WHEELS", "release-in/windows"),
    ("jobs.windows-arm.needs.0", "ref"),
    ("jobs.windows-arm.needs.1", "windows"),
    ("jobs.windows-arm.permissions.contents", "read"),
    ("jobs.windows-arm.runs-on", "windows-11-arm"),
    ("jobs.windows-arm.timeout-minutes", "30"),
    ("jobs.windows.defaults.run.shell", "bash"),
    ("jobs.windows.env.SYSTEM", "windows"),
    ("jobs.windows.env.TOOLS", "dist"),
    ("jobs.windows.env.TRIPLE", "x86_64-pc-windows-msvc"),
    ("jobs.windows.env.WHEELS", "release-out"),
    ("jobs.windows.needs.0", "ref"),
    ("jobs.windows.needs.1", "notices"),
    (
        "jobs.windows.outputs.artifact",
        "${{ steps.keep.outputs.artifact-id }}",
    ),
    ("jobs.windows.permissions.contents", "read"),
    ("jobs.windows.runs-on", "windows-2025"),
    ("jobs.windows.timeout-minutes", "60"),
    ("name", "release"),
    ("on.workflow_dispatch.inputs.publish.default", "false"),
    (
        "on.workflow_dispatch.inputs.publish.description",
        "Publish the release or the alpha that the commit states, after the approval of the environment release: ordy and then ordy-api to Python's package index, then the GitHub release and its tag. A run on main alone may; unticked, the run is a dry run.",
    ),
    ("on.workflow_dispatch.inputs.publish.type", "boolean"),
    ("permissions", "{}"),
];
