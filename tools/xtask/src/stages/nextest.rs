// SPDX-License-Identifier: MIT OR Apache-2.0
//! The workspace's tests, run by cargo-nextest under the `verify` profile of
//! `tools/xtask/nextest.toml`, and read back from the `JUnit` report it writes.
//!
//! nextest keeps its reports in `target/nextest` under the workspace's root,
//! wherever cargo builds. `verify` moves that folder under cargo's target
//! directory with a second configuration, written for each run.
//!
//! Each test's time allowance is judged here too, on the same report, by
//! [`crate::rules::time`]: a case past it is run again alone, as a program
//! this stage starts like the first.
//!
//! nextest ends a test that runs past the bound of the profile, and the
//! report gives its failure the type [`ENDED`]. Its finding names the test
//! and says that it was ended, at the line that declares it ([`ended`]); it
//! is not run again alone, since its time is the bound's and not its own.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::affected;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure, relative};
use crate::junit::{Failed, Timed};
use crate::rewrite;
use crate::rules::time;
use crate::stage::{Decision, Kind, Stage};
use crate::stages::cargo_messages::{Levels, compiler_findings, place};
use crate::stages::{Tool, cargo, rust_decision};
use crate::system::{Invocation, Output, System};

/// The profile of `tools/xtask/nextest.toml` that `verify` runs.
const PROFILE: &str = "verify";

/// The profile of the same file that times a case alone.
const ALONE: &str = "verify-alone";

/// The type that nextest's report gives the failure of a test that it ended
/// at the bound of the profile.
pub const ENDED: &str = "test timeout";

/// The workspace's tests.
#[derive(Clone, Copy, Debug)]
pub struct Nextest;

impl Stage for Nextest {
    fn name(&self) -> &'static str {
        "nextest"
    }

    fn kind(&self) -> Kind {
        Kind::Test
    }

    fn decide(&self, context: &Context) -> Decision {
        rust_decision(context)
    }

    fn detail(&self, context: &Context) -> Option<String> {
        affected::reads::said(context)
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let version = context.pin("cargo-nextest").unwrap_or("its pinned version");
        let tool = Tool::new(
            "cargo-nextest",
            &format!("Install it with `cargo install --locked cargo-nextest --version {version}`."),
        );
        let set = rewrite::entries(context, system);
        if !set.is_empty() {
            return Outcome::found(set);
        }
        let (report, store) = match prepare(context, system) {
            Ok(prepared) => prepared,
            Err(failed) => return failed,
        };
        let scope = affected::scope(context);
        let chosen = affected::packages(&scope, "--workspace");
        let mut selection: Vec<&str> = chosen.iter().map(String::as_str).collect();
        match scope {
            // Every test of each affected crate runs, and an affected crate
            // that holds no test is no failure.
            affected::Scope::Crates(_) => selection.extend(["--no-tests", "warn"]),
            affected::Scope::Nothing | affected::Scope::Workspace => {}
        }
        let invocation = rewrite::without(invocation(context, &store, PROFILE, &selection));
        let output = match tool.launch(system, &invocation) {
            Ok(output) => output,
            Err(failed) => return failed,
        };
        let mut outcome = if output.succeeded() {
            Outcome::default()
        } else {
            failures(&tool, &invocation, &output, &report, context, system)
        };
        outcome
            .findings
            .extend(allowance(context, system, &store, &report));
        outcome
    }
}

/// Returns cargo's invocation of nextest under `profile`, on the crates and
/// tests that `selection` chooses, with the store's configuration at `store`.
fn invocation(context: &Context, store: &Path, profile: &str, selection: &[&str]) -> Invocation {
    let config = context
        .root
        .join(&context.home)
        .join(affected::NEXTEST_CONFIG);
    let config = format!("xtask:{}", config.display());
    let store = format!("xtask-store:{}", store.display());
    let mut args: Vec<&str> = vec!["nextest", "run"];
    args.extend_from_slice(selection);
    args.extend([
        "--profile",
        profile,
        "--tool-config-file",
        &config,
        "--tool-config-file",
        &store,
        "--user-config-file",
        "none",
        "--cargo-message-format",
        "json",
    ]);
    cargo(context, &args)
}

/// The outcome of a run that did not pass: what the build found, and each
/// failed test of the report.
fn failures(
    tool: &Tool,
    invocation: &Invocation,
    output: &Output,
    report: &Path,
    context: &Context,
    system: &dyn System,
) -> Outcome {
    let mut findings = compiler_findings(&output.stdout, &context.root, Levels::Errors, "rustc");
    // With no report, the build or the tool stopped first; what the build
    // found is above, and a tool that found nothing is judged below.
    match tool.cases(system, report) {
        Ok(cases) => findings.extend(cases.iter().map(|case| {
            if case.kind == ENDED {
                ended(case, report, context, system)
            } else {
                finding(case, context)
            }
        })),
        Err(failure) => {
            return Outcome {
                findings,
                failures: vec![failure],
            };
        }
    }
    tool.judge(invocation, output, findings)
}

/// The findings of `TEST-027` on the report at `report`: each test past its
/// allowance, timed again alone, save a test that nextest ended. A report
/// that is not there or cannot be read gives no time; the run's own outcome
/// says why.
fn allowance(context: &Context, system: &dyn System, store: &Path, report: &Path) -> Vec<Finding> {
    time::allowance(
        &system.read(report).unwrap_or_default(),
        |case| case.kind == ENDED,
        |case| alone(context, system, store, case),
        |case| time::place(&case.class, &case.name, context, system),
    )
}

/// Runs one case alone under the profile [`ALONE`], started without
/// the variables of [`rewrite`] as every test is, and returns how long it
/// took; `None` when it could not be run or timed.
fn alone(context: &Context, system: &dyn System, store: &Path, case: &Timed) -> Option<Duration> {
    let report = context.target.join("nextest").join(ALONE).join("junit.xml");
    system.remove(&report).ok()?;
    let package = case.class.split("::").next()?;
    let expression = format!("binary_id(={}) & test(={})", case.class, case.name);
    let selection = ["-p", package, "-E", expression.as_str()];
    system
        .run(&rewrite::without(invocation(
            context, store, ALONE, &selection,
        )))
        .ok()?;
    time::again(&system.read(&report).ok()?, case)
}

/// Removes the report of an earlier run, which must never stand in for this
/// one's, and writes the configuration that puts nextest's store under the
/// target directory. Returns the report's path and the configuration's.
fn prepare(context: &Context, system: &dyn System) -> Result<(PathBuf, PathBuf), Outcome> {
    let fail = |message: String| {
        Outcome::failed(ToolFailure::new(
            "cargo-nextest",
            &message,
            &format!(
                "Make `{}` writable, and run `cargo xtask verify` again.",
                context.target.display()
            ),
        ))
    };
    let store = context.target.join("nextest");
    let report = store.join(PROFILE).join("junit.xml");
    system.remove(&report).map_err(|why| {
        fail(format!(
            "The old report `{}` cannot be removed: {why}",
            report.display()
        ))
    })?;
    let config = context.scratch("nextest-store.toml");
    system
        .write(&config, &store_config(&store))
        .map_err(|why| fail(format!("`{}` cannot be written: {why}", config.display())))?;
    Ok((report, config))
}

/// Returns nextest's configuration that keeps its store at `store`.
#[must_use]
pub fn store_config(store: &Path) -> String {
    // A JSON string is a TOML basic string: the same quotes, the same escapes.
    let quoted = serde_json::Value::from(store.to_string_lossy().into_owned()).to_string();
    format!("[store]\ndir = {quoted}\n")
}

/// Returns the finding for one failed test: at the line where it panicked,
/// else at the manifest of the crate it belongs to.
#[must_use]
pub fn finding(case: &Failed, context: &Context) -> Finding {
    let panic = case
        .text
        .lines()
        .chain(case.message.lines())
        .find_map(|line| line.split_once(" panicked at ").map(|(_, place)| place));
    let crate_name = case.class.split("::").next().unwrap_or_default();
    let (path, line) = panic.map_or_else(
        || {
            let manifest = context
                .packages
                .iter()
                .find(|package| package.name == crate_name)
                .map_or("Cargo.toml", |package| package.manifest.as_str());
            (manifest.to_owned(), 1)
        },
        |place_text| place(place_text.trim_end_matches(':')),
    );
    let said = case
        .text
        .lines()
        .skip_while(|line| !line.contains(" panicked at "))
        .nth(1)
        .map(str::trim)
        .filter(|line| !line.is_empty());
    let message = said.map_or_else(
        || format!("The test `{}` failed.", case.name),
        |said| format!("The test `{}` failed: {said}", case.name),
    );
    Finding::new(
        "nextest",
        &relative(&path, &context.root),
        line,
        &message,
        &format!(
            "Run `cargo nextest run --workspace {}` to read its output, and correct the test or the code.",
            case.name
        ),
    )
}

/// Returns the finding for a test that nextest ended at the bound of the
/// profile, which the report at `report` gives: at the line that declares
/// the test, as [`time::place`] finds it, and with what to read of it.
#[must_use]
pub fn ended(case: &Failed, report: &Path, context: &Context, system: &dyn System) -> Finding {
    let config = Path::new(&context.home).join(affected::NEXTEST_CONFIG);
    time::ended(
        "nextest",
        &case.name,
        &time::place(&case.class, &case.name, context, system),
        &format!("the profile `{PROFILE}` of `{}`", config.display()),
        "nextest ended it",
        &relative(&report.to_string_lossy(), &context.root),
    )
}

#[cfg(test)]
mod tests {
    use super::{finding, store_config};
    use crate::context::{Context, Package};
    use crate::junit::Failed;
    use std::path::{Path, PathBuf};
    use toml::de::DeTable;

    /// The repository's own configuration of nextest, which every run reads.
    const REPOSITORY: &str = include_str!("../../../../.config/nextest.toml");

    /// The configuration that `verify` gives nextest.
    const TOOL: &str = include_str!("../../nextest.toml");

    /// Returns `period` and `terminate-after` of the `slow-timeout` of the
    /// profile `profile` of the configuration `text`, as they are written.
    fn bound(text: &str, profile: &str) -> Option<(String, String)> {
        let document = DeTable::parse(text).ok()?;
        let timeout = document
            .get_ref()
            .get("profile")?
            .get_ref()
            .get(profile)?
            .get_ref()
            .get("slow-timeout")?
            .get_ref();
        let period = timeout.get("period")?.get_ref().as_str()?;
        let after = timeout.get("terminate-after")?.get_ref().as_integer()?;
        Some((period.to_owned(), after.as_str().to_owned()))
    }

    /// A plain run of nextest ends a test that hangs at the bound that `verify` gives one.
    ///
    /// Scenario: the `slow-timeout` of the profile `default` of `.config/nextest.toml`, which every run of nextest reads, and of the profiles `verify` and `verify-alone` of `tools/xtask/nextest.toml`, which `verify` gives nextest, are read with TOML's parser.
    ///
    /// Expected behavior:
    /// - the profile `default` marks a test slow at `2s` and ends it after `30` such periods, a minute;
    /// - the profiles `verify` and `verify-alone` give the same two values.
    #[test]
    fn a_plain_run_of_nextest_ends_a_test_that_hangs_at_the_bound_that_verify_gives_one() {
        let default = bound(REPOSITORY, "default");

        assert_eq!(default, Some(("2s".to_owned(), "30".to_owned())));
        assert_eq!(
            (bound(TOOL, "verify"), bound(TOOL, "verify-alone")),
            (default.clone(), default)
        );
    }

    /// The store is written as a TOML string, with its escapes.
    ///
    /// Scenario: nextest's configuration is asked for a store at `/r/target/nextest`, and for one at `C:\t"q`, a path that holds a backslash and a double quote.
    ///
    /// Expected behavior:
    /// - the first is the table `[store]` and, under it, `dir = "/r/target/nextest"`;
    /// - the second sets `dir = "C:\\t\"q"`: the backslash doubled, and the quote escaped.
    #[test]
    fn the_store_is_written_as_a_toml_string_with_its_escapes() {
        assert_eq!(
            store_config(Path::new("/r/target/nextest")),
            "[store]\ndir = \"/r/target/nextest\"\n"
        );
        assert_eq!(
            store_config(Path::new("C:\\t\"q")),
            "[store]\ndir = \"C:\\\\t\\\"q\"\n"
        );
    }

    fn context() -> Context {
        Context {
            root: PathBuf::from("/r"),
            target: PathBuf::from("/r/target"),
            cargo: "cargo".to_owned(),
            packages: vec![Package {
                name: "a".to_owned(),
                manifest: "crates/a/Cargo.toml".to_owned(),
                built: Vec::new(),
                needs: Vec::new(),
            }],
            pins: Vec::new(),
            home: "tools/xtask".to_owned(),
            change: crate::changed::Change::Unknown(String::new()),
            measured: None,
            reads: crate::affected::reads::Reads::Known(Vec::new()),
        }
    }

    /// A failed test is found where it panicked, with what it said.
    ///
    /// Scenario: the finding is asked of the failed case `tests::fails` of the crate `a`, whose text says that it panicked at `crates/a/src/lib.rs:27:9` and, on the next line, `assertion failed: one and one`.
    ///
    /// Expected behavior:
    /// - the finding is exactly the line below: `[nextest]` at line 27 of `crates/a/src/lib.rs`, with the line after the panic as what the test said, and a fix that names `cargo nextest run --workspace tests::fails`.
    #[test]
    fn a_failed_test_is_found_where_it_panicked_with_what_it_said() {
        let case = Failed {
            class: "a".to_owned(),
            name: "tests::fails".to_owned(),
            text: "thread 'tests::fails' (7) panicked at crates/a/src/lib.rs:27:9:\nassertion failed: one and one\n".to_owned(),
            ..Failed::default()
        };

        assert_eq!(
            finding(&case, &context()).to_string(),
            "[nextest] crates/a/src/lib.rs:27: The test `tests::fails` failed: assertion failed: one and one. — fix: Run `cargo nextest run --workspace tests::fails` to read its output, and correct the test or the code."
        );
    }

    /// A test that did not panic is found at its crate's manifest.
    ///
    /// Scenario: the finding is asked of the failed case `hangs` of the binary `a::outer`, which has neither a message nor a text, in a workspace whose crate `a` has the manifest `crates/a/Cargo.toml`.
    ///
    /// Expected behavior:
    /// - the finding is at line 1 of `crates/a/Cargo.toml`;
    /// - its message is `` The test `hangs` failed. ``.
    #[test]
    fn a_test_that_did_not_panic_is_found_at_its_crate_s_manifest() {
        let case = Failed {
            class: "a::outer".to_owned(),
            name: "hangs".to_owned(),
            ..Failed::default()
        };

        let found = finding(&case, &context());

        assert_eq!(
            (found.path.as_str(), found.line),
            ("crates/a/Cargo.toml", 1)
        );
        assert_eq!(found.message, "The test `hangs` failed.");
    }
}
