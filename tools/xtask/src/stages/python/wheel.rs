// SPDX-License-Identifier: MIT OR Apache-2.0
//! The wheel of the Python package, built and installed for the member's
//! tests: the import package with the extension module of
//! `crates/hosts/pymodule` inside it, as it would ship.
//!
//! Four steps, each under the target directory, so that nothing lands in
//! the tree. The extension module's crate is compiled by cargo first, so
//! that an error in it is a finding at its line, as Clippy's would be.
//! cargo then builds the program `ordy`, so that a test that opens a graph
//! runs the program of the tree and never one installed elsewhere
//! ([`TEST_PROGRAM`]), in a target directory of its own: in the tree's, a
//! stage that runs at the same time builds the workspace, which gives some
//! of the program's dependencies other features, and so puts another
//! program where the tests start theirs.
//! maturin then builds the wheel, at the version pinned in this crate's
//! manifest, through `uvx`, so that nothing is installed; the wheels of an
//! earlier build are removed first, so that one never stands for this
//! build's. Its cargo builds in a target directory of its own, since
//! maturin gives `PyO3` another configuration than the tree's: in one
//! directory, where the two builds carry the same flags, each compiles
//! `PyO3` again after the other. uv then installs the wheel into a folder of
//! its own, with none of the distributions it requires, so that no package
//! index is asked for the program's. The folder is removed first, with all
//! that an earlier run installed, so that a module or a distribution that
//! left the wheel is in no folder for a test to read.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::context::Context;
use crate::finding::{Outcome, ToolFailure};
use crate::stages::cargo_messages::{Levels, compiler_findings};
use crate::stages::python::{BYTECODE, MEMBER, judged, starter, uv_run};
use crate::stages::{CARGO_INSTALL, Tool, cargo};
use crate::system::{Invocation, System};

/// The tool's name, as its pin spells it.
pub const NAME: &str = "maturin";

/// The extension module's crate, as cargo names it.
pub const PACKAGE: &str = "ordy-pymodule";

/// The program's crate and its one program, as cargo names them.
pub const PROGRAM: &str = "ordy";

/// The folder under the tool's own, in the target directory, that cargo
/// builds the program `ordy` in for the member's tests.
const PROGRAM_TARGET: &str = "program";

/// The variable that names, to the member's tests, the program `ordy` that
/// the stage built from the tree, which a test that opens a graph records
/// as the distribution `ordy`'s program.
pub const TEST_PROGRAM: &str = "ORDY_TEST_PROGRAM";

/// The variable that names `PyO3`'s configuration. The tree's cargo
/// configuration sets it, and cargo gives it to a program that `cargo run`
/// starts, as it starts this tool. maturin is started without it: finding it
/// set, maturin would take the tree's configuration for its caller's choice,
/// and not write its own.
const CONFIG: &str = "PYO3_CONFIG_FILE";

/// The folder under the tool's own, in the target directory, that the wheel
/// is installed into: the one name that the install and each fix of the
/// tests' stage build the folder from.
const SITE: &str = "site";

/// What the stage adds to its note when the wheel was not built.
pub const NOT_BUILT: &str = "It ran no test: the wheel of the Python package was not built.";

/// Returns the requirement that `uvx` runs maturin from, at `version`.
#[must_use]
pub fn package(version: &str) -> String {
    format!("maturin=={version}")
}

/// Returns the folder that the wheel is installed into, which Python reads
/// the package from.
#[must_use]
pub fn site(context: &Context) -> PathBuf {
    context.scratch(SITE).join(MEMBER)
}

/// Holds a wheel that was built and installed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Built {
    /// The folder that the wheel is installed into, which Python reads the
    /// package from.
    pub site: PathBuf,
    /// The wheel's file name.
    pub wheel: String,
    /// The version of the Python that the member's environment has, which
    /// uv chose: the newest that it manages, of those the package supports.
    pub python: String,
    /// The program `ordy` that cargo built from the tree.
    pub program: PathBuf,
    /// How long the three steps took.
    pub took: Duration,
}

impl Built {
    /// Returns the sentence that the stage's note adds: what was built, and
    /// how long that took.
    #[must_use]
    pub fn said(&self) -> String {
        format!(
            "It built `{}` in {:.2} s, and ran the tests on it as installed.",
            self.wheel,
            self.took.as_secs_f64()
        )
    }

    /// Returns the command that runs pytest by hand on what the stage last
    /// built, with `arguments` after `pytest`; `python` holds what chooses
    /// another Python than the environment's, if any. A fix of the tests'
    /// stage names it, so that the command finds the package and the program
    /// where the tests found them, and writes no bytecode into a repository
    /// that a test made, as the stage writes none. Each path is one word of a
    /// shell, whatever its name holds.
    #[must_use]
    pub fn by_hand(&self, python: &str, arguments: &str) -> String {
        let word = |path: &Path| path.to_string_lossy().replace('\'', "'\\''");
        format!(
            "{BYTECODE}=1 PYTHONPATH='{}' {TEST_PROGRAM}='{}' uv run {python}pytest {arguments}",
            word(&self.site),
            word(&self.program)
        )
    }
}

/// Compiles the extension module's crate, builds the wheel of the Python
/// package and installs it under the target directory.
///
/// # Errors
///
/// Returns the outcome of the step that stopped: the compiler's findings in
/// the extension module's crate; the failure of `cargo`, of `maturin` or of
/// `uv` when the tool could not do its work; the failure of `maturin` when
/// it has no pin or left no wheel.
pub fn installed(context: &Context, system: &dyn System) -> Result<Built, Outcome> {
    let started = system.now();
    compiled(context, system, &["check", "--package", PACKAGE])?;
    let target = context.scratch(PROGRAM_TARGET);
    compiled(
        context,
        system,
        &[
            "build",
            "--package",
            PROGRAM,
            "--bin",
            PROGRAM,
            "--target-dir",
            &target.to_string_lossy(),
        ],
    )?;
    let wheel = build(context, system)?;
    let (site, python) = install(context, system, &wheel)?;
    Ok(Built {
        site,
        python,
        wheel: wheel
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
        program: program(context),
        took: system.now().saturating_duration_since(started),
    })
}

/// Returns the program `ordy` that `cargo build` makes in the stage's own
/// target directory for it, in its profile for development.
#[must_use]
pub fn program(context: &Context) -> PathBuf {
    context
        .scratch(PROGRAM_TARGET)
        .join("debug")
        .join(format!("{PROGRAM}{}", std::env::consts::EXE_SUFFIX))
}

/// Runs cargo with `words`, as `check` of the extension module's crate or
/// `build` of the program, and reads what the compiler found as findings,
/// each at its line.
fn compiled(context: &Context, system: &dyn System, words: &[&str]) -> Result<(), Outcome> {
    let tool = Tool::new("cargo", CARGO_INSTALL);
    let invocation = cargo(context, &[words, &["--message-format", "json"]].concat());
    let output = tool.launch(system, &invocation)?;
    let findings = compiler_findings(&output.stdout, &context.root, Levels::Errors, "rustc");
    if findings.is_empty() && output.succeeded() {
        Ok(())
    } else {
        Err(tool.judge(&invocation, &output, findings))
    }
}

/// Builds the wheel with maturin, and returns where it is.
fn build(context: &Context, system: &dyn System) -> Result<PathBuf, Outcome> {
    let failed = |message: &str, fix: &str| Outcome::failed(ToolFailure::new(NAME, message, fix));
    let Some(version) = context.pin(NAME) else {
        return Err(failed(
            "The tool `maturin` has no pin, so its version is unknown.",
            &format!(
                "Add `maturin = \"<version>\"` under `[package.metadata.pins]` in `{}`.",
                context.manifest()
            ),
        ));
    };
    let out = context.scratch("wheels").join(MEMBER);
    for old in system.list(&out) {
        system.remove(&old).map_err(|why| {
            failed(
                &format!("The old wheel `{}` cannot be removed: {why}", old.display()),
                "Remove the file by hand, and run `cargo xtask verify` again.",
            )
        })?;
    }
    let requirement = package(version);
    let target = context.scratch(NAME);
    let invocation = Invocation::new(
        "uvx",
        &[
            "--from",
            &requirement,
            "maturin",
            "build",
            "--target-dir",
            &target.to_string_lossy(),
            "--out",
            &out.to_string_lossy(),
        ],
        &context.root.join(MEMBER),
    )
    .without_env(CONFIG);
    let output = starter(context).launch(system, &invocation)?;
    if !output.succeeded() {
        return Err(Tool::new(NAME, "").judge(&invocation, &output, Vec::new()));
    }
    system
        .list(&out)
        .into_iter()
        .find(|file| file.extension().is_some_and(|extension| extension == "whl"))
        .ok_or_else(|| {
            failed(
                &format!("`maturin build` left no wheel in `{}`.", out.display()),
                &format!(
                    "Run `{}` alone in `{MEMBER}` to read the whole of its output.",
                    invocation.shown()
                ),
            )
        })
}

/// Installs the wheel into a folder of its own under the target directory,
/// emptied first, with none of the distributions that it requires, and
/// returns the folder, with the version of the environment's Python.
fn install(
    context: &Context,
    system: &dyn System,
    wheel: &Path,
) -> Result<(PathBuf, String), Outcome> {
    // The member's environment gives the interpreter that the wheel is
    // installed for, so it must be there first.
    let ready = uv_run(context, &["python", "--version"]);
    let output = starter(context).launch(system, &ready)?;
    if !output.succeeded() {
        return Err(judged("uv", &ready, &output, Vec::new()));
    }
    let python = output
        .stdout
        .trim()
        .trim_start_matches("Python ")
        .to_owned();
    let folder = site(context);
    // What an earlier run installed goes first: uv replaces a distribution
    // of the same name alone, and one of another name would stay, with its
    // metadata, for a test to read.
    system.remove_folder(&folder).map_err(|why| {
        Outcome::failed(ToolFailure::new(
            "uv",
            &format!(
                "The folder of an earlier install, `{}`, cannot be removed: {why}",
                folder.display()
            ),
            "Remove the folder by hand, and run `cargo xtask verify` again.",
        ))
    })?;
    let environment = context.scratch("venv").join(MEMBER);
    let invocation = Invocation::new(
        "uv",
        &[
            "pip",
            "install",
            "--no-deps",
            "--no-index",
            "--reinstall",
            "--target",
            &folder.to_string_lossy(),
            &wheel.to_string_lossy(),
        ],
        &context.root.join(MEMBER),
    )
    .with_env("VIRTUAL_ENV", &environment.to_string_lossy());
    let output = starter(context).launch(system, &invocation)?;
    if !output.succeeded() {
        return Err(judged("uv", &invocation, &output, Vec::new()));
    }
    Ok((folder, python))
}
