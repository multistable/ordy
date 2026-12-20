// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tool of the member's lock, started through `uv run --locked` in the
//! member's folder, and what its run is read as. No start of uv is given a
//! variable that would have it run something else ([`unswayed`]).

use std::path::PathBuf;

use crate::context::Context;
use crate::finding::{Finding, Outcome, relative};
use crate::stages::python::{MEMBER, PROJECT};
use crate::stages::{Tool, at_file};
use crate::system::{Invocation, Output};

/// What uv prints when the lock file no longer matches the project.
const STALE_LOCK: &str = "needs to be updated";

/// The variables by which uv would run something else than the lock and the
/// words that it is given name, and would say nothing of it: each leaves out
/// what the lock installs, so that a tool of the same name on `PATH` runs in
/// its place; runs no project, or another, or in another folder; gives
/// another environment or another Python; or reads variables from a file,
/// those that a stage takes out among them. Where uv finds its Pythons and
/// its cache is the machine's own.
const UNSET: [&str; 11] = [
    "UV_ENV_FILE",
    "UV_ISOLATED",
    "UV_NO_DEFAULT_GROUPS",
    "UV_NO_DEV",
    "UV_NO_GROUP",
    "UV_NO_PROJECT",
    "UV_NO_SYNC",
    "UV_PROJECT",
    "UV_PYTHON",
    "UV_WORKING_DIR",
    "UV_WORKING_DIRECTORY",
];

/// Returns `invocation`, of `uv` or of `uvx`, started without each variable
/// of the caller's by which uv would run something else than the lock and the
/// words name.
#[must_use]
pub fn unswayed(invocation: Invocation) -> Invocation {
    UNSET
        .iter()
        .fold(invocation, |invocation, name| invocation.without_env(name))
}

/// Returns the folder of the environment that uv keeps for the member under
/// the target directory: the member's own, or the one of the Python
/// `version`.
#[must_use]
pub fn environment(context: &Context, version: Option<&str>) -> PathBuf {
    let name = version.map_or_else(
        || MEMBER.to_owned(),
        |version| format!("{MEMBER}-{version}"),
    );
    context.scratch("venv").join(name)
}

/// The variable that keeps Python from writing bytecode beside the source.
pub const BYTECODE: &str = "PYTHONDONTWRITEBYTECODE";

/// Returns the invocation that runs a tool of the member's lock with `args`,
/// in the member's folder, its environment kept under the target directory.
#[must_use]
pub fn uv_run(context: &Context, args: &[&str]) -> Invocation {
    uv_run_on(context, None, args)
}

/// Returns the same invocation on the Python `version`, where one is given:
/// in an environment of its own beside the member's, so that each keeps its
/// Python and what the lock installs for it.
#[must_use]
pub fn uv_run_on(context: &Context, version: Option<&str>, args: &[&str]) -> Invocation {
    let environment = environment(context, version);
    let mut words = vec!["run", "--locked"];
    words.extend(version.iter().flat_map(|version| ["--python", *version]));
    words.extend_from_slice(args);
    unswayed(Invocation::new("uv", &words, &context.root.join(MEMBER)))
        .with_env("UV_PROJECT_ENVIRONMENT", &environment.to_string_lossy())
        .with_env(BYTECODE, "1")
}

/// Returns `uv`, which starts every tool of the member, with how to install
/// it at its pin.
#[must_use]
pub fn starter(context: &Context) -> Tool {
    let version = context.pin("uv").unwrap_or("its pinned version");
    Tool::new(
        "uv",
        &format!("Install `uv` {version}, and put it on `PATH`."),
    )
}

/// Returns the outcome of a run of `tool` over the member: its findings and
/// a lock file that uv refused, else clean when it exited 0, and else the
/// tool's failure.
#[must_use]
pub fn judged(
    tool: &str,
    invocation: &Invocation,
    output: &Output,
    mut findings: Vec<Finding>,
) -> Outcome {
    if output.stderr.contains(STALE_LOCK) {
        findings.push(at_file(
            "uv",
            &format!("{MEMBER}/uv.lock"),
            &format!("The lock file does not match `{MEMBER}/{PROJECT}`, so `uv run --locked` started no tool."),
            &format!("Run `uv lock` in `{MEMBER}`, and keep the lock file in the change."),
        ));
    }
    Tool::new(tool, "").judge(invocation, output, findings)
}

/// Returns a path that a tool printed, from the repository's root: a path
/// under the root as it lies there, and any other as a path from the
/// member's folder, where the tool ran.
#[must_use]
pub fn from_root(path: &str, context: &Context) -> String {
    if std::path::Path::new(path).is_absolute() {
        relative(path, &context.root)
    } else {
        format!("{MEMBER}/{}", path.trim_start_matches("./"))
    }
}
