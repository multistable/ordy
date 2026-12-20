// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long each of the member's tests took, judged as a test of Rust is:
//! [`crate::rules::time`] holds the rule and its words, and this file what
//! pytest needs for it.
//!
//! pytest's report gives each case its time, that of its fixtures with its
//! own. A test's time is judged on the environment's own Python, and not on
//! the floor as well: a case past the allowance is run again alone, by its
//! id, as the suite was run, and that run proves its Python as the suite's
//! does, so that its time is never another Python's. A test that never ends
//! is ended by pytest-timeout, at the bound that the member's
//! `pyproject.toml` gives it; its failure then holds [`ENDED`], and its
//! finding says so, at the line that it was stopped at.

use std::path::Path;
use std::time::Duration;

use crate::context::Context;
use crate::finding::{Finding, Outcome, relative};
use crate::junit::{Failed, Timed};
use crate::rules::time;
use crate::stages::python::floor::On;
use crate::stages::python::pytest::{NAME, raised, started};
use crate::stages::python::{MEMBER, PROJECT, held};
use crate::system::System;

/// What the failure of a test says that pytest-timeout ended, and what that
/// of a test says whose own suite it ended.
pub const ENDED: &str = " from pytest-timeout.";

/// Returns whether pytest-timeout ended the test of `case`, or the suite
/// that the test ran.
#[must_use]
pub fn is_ended(case: &Failed) -> bool {
    case.message.contains(ENDED)
}

/// Returns the findings of `TEST-027` on the report at `report`: each test
/// past its allowance, timed again alone, save one that pytest-timeout
/// ended; none for a run `on` the floor. `held` is the member's test files. A
/// run of a test alone that did not start, or does not prove its Python, is a
/// failed tool beside them, and the test keeps its first time.
pub fn allowance(
    context: &Context,
    system: &dyn System,
    on: &On,
    report: &Path,
    held: &[String],
) -> Outcome {
    if on.floor.is_some() {
        return Outcome::default();
    }
    let mut failures = Vec::new();
    let findings = time::allowance(
        &system.read(report).unwrap_or_default(),
        is_ended,
        |case| {
            alone(context, system, on, held, case).unwrap_or_else(|stopped| {
                failures.extend(stopped.failures);
                None
            })
        },
        |case| place(&case.class, &case.name, held, context, system),
    );
    Outcome { findings, failures }
}

/// Returns the finding for a test that pytest-timeout ended at its bound: at
/// the line of its file that it was stopped at, else the line that declares
/// it, and with the report to read, that of the run `on` one Python.
#[must_use]
pub fn ended(
    context: &Context,
    system: &dyn System,
    on: &On,
    held: &[String],
    case: &Failed,
) -> Finding {
    let (path, declared) = place(&case.class, &case.name, held, context, system);
    let line = held::holding(&case.class, &case.name, held)
        .and_then(|file| raised(case, file))
        .unwrap_or(declared);
    time::ended(
        NAME,
        &case.name,
        &(path, line),
        &format!("`timeout` of `{MEMBER}/{PROJECT}`"),
        &format!("pytest-timeout ended it{}", on.said()),
        &relative(&on.report(context).to_string_lossy(), &context.root),
    )
}

/// Runs one case alone, as the suite was run, and returns how long it took;
/// `None` when no test file holds it, or the run's report does not time it.
///
/// # Errors
///
/// Returns the failed tool of a run that did not start or does not prove its
/// Python ([`started`]).
fn alone(
    context: &Context,
    system: &dyn System,
    on: &On,
    held: &[String],
    case: &Timed,
) -> Result<Option<Duration>, Outcome> {
    let Some(file) = held::holding(&case.class, &case.name, held) else {
        return Ok(None);
    };
    let report = context.scratch(NAME).join(format!("{MEMBER}-alone.xml"));
    let id = held::id(file, &case.class, &case.name);
    started(context, system, on, &report, &[id])?;
    Ok(system
        .read(&report)
        .ok()
        .and_then(|xml| time::again(&xml, case)))
}

/// Returns the file and line, from the root, of the function of the case
/// `name` of `class`: the first line of its file that declares it, else the
/// file's first line, else that of the member's `pyproject.toml`.
fn place(
    class: &str,
    name: &str,
    held: &[String],
    context: &Context,
    system: &dyn System,
) -> (String, u32) {
    let Some(file) = held::holding(class, name, held) else {
        return (format!("{MEMBER}/{PROJECT}"), 1);
    };
    let path = format!("{MEMBER}/{file}");
    let function = name.split_once('[').map_or(name, |(function, _)| function);
    time::declared([path.clone()], &format!("def {function}("), context, system)
        .unwrap_or((path, 1))
}
