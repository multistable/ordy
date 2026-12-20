// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Pythons that the member's tests run on: the one that uv gives the
//! member's environment, the newest of those that it manages, and the floor,
//! the oldest that the package supports.
//!
//! The floor is what `requires-python` of the member's `pyproject.toml`
//! states, and no other place. The tests run on it as well where the change
//! touches the member, and where what changed is unknown, as under `--all`:
//! code that only a newer Python takes is red there, and nowhere else
//! ([`owed`]). They run there on the same wheel, whose extension module is
//! built for every Python from the floor on, in an environment of their own.

use std::path::PathBuf;

use toml::de::DeTable;

use crate::changed::Change;
use crate::changelog::release::program::value_at;
use crate::context::Context;
use crate::finding::{Finding, ToolFailure};
use crate::stages::python::pytest::NAME;
use crate::stages::python::wheel::Built;
use crate::stages::python::{MEMBER, PROJECT};
use crate::system::System;

/// Names one Python that the tests run on, with what the stage built for
/// them.
#[derive(Clone, Copy, Debug)]
pub struct On<'a> {
    /// The wheel, installed, and the program.
    pub built: &'a Built,
    /// The floor, as `3.11`; nothing for the environment's own Python.
    pub floor: Option<&'a str>,
}

impl On<'_> {
    /// Returns the report that pytest writes of the run.
    #[must_use]
    pub fn report(&self, context: &Context) -> PathBuf {
        context.scratch(NAME).join(self.named())
    }

    /// Returns the name of that report.
    fn named(&self) -> String {
        self.floor.map_or_else(
            || format!("{MEMBER}.xml"),
            |floor| format!("{MEMBER}-{floor}.xml"),
        )
    }

    /// Returns what a finding adds to a sentence of a run on the floor;
    /// nothing for the environment's own Python.
    #[must_use]
    pub fn said(&self) -> String {
        self.floor.map_or_default(|floor| {
            format!(" on Python {floor}, the oldest that the package supports")
        })
    }

    /// Returns the command that runs pytest by hand on this Python and this
    /// wheel, with `arguments` after `pytest`. On the floor it runs in an
    /// environment that uv makes for that run alone, so that the one of a run
    /// by hand keeps its own Python.
    #[must_use]
    pub fn by_hand(&self, arguments: &str) -> String {
        self.built.by_hand(&self.choosing(), arguments)
    }

    /// Returns the words that choose this Python in a command by hand, each
    /// with a space after it; nothing for the environment's own Python.
    fn choosing(&self) -> String {
        self.floor
            .map_or_default(|floor| format!("--isolated --python {floor} "))
    }

    /// Returns those of `found`, the findings of the run on this Python, that
    /// `newest`, those of the run on the environment's own, do not hold. A
    /// fault that both show is given once: they are at one line, and their
    /// fixes run the same test, or read the report of the same one.
    #[must_use]
    pub fn beyond(&self, newest: &[Finding], mut found: Vec<Finding>) -> Vec<Finding> {
        let (choosing, report) = (self.choosing(), self.named());
        let own = On {
            floor: None,
            ..*self
        }
        .named();
        found.retain(|finding| {
            let fix = finding
                .fix
                .replacen(&choosing, "", 1)
                .replacen(&report, &own, 1);
            !newest.iter().any(|other| {
                (&other.path, other.line, &other.fix) == (&finding.path, finding.line, &fix)
            })
        });
        found
    }
}

/// Returns the floor that the member's project states, as `3.11`; nothing
/// for a project that states no `requires-python`, and for one that is no
/// TOML, which uv refuses before any test runs.
///
/// # Errors
///
/// Returns a [`ToolFailure`] when the project states it in any form but
/// `>=<major>.<minor>`: what is not read is never taken for no floor.
pub fn stated(context: &Context, system: &dyn System) -> Result<Option<String>, ToolFailure> {
    let project = context.root.join(MEMBER).join(PROJECT);
    let text = system.read(&project).unwrap_or_default();
    let Ok(document) = DeTable::parse(&text) else {
        return Ok(None);
    };
    let Some(value) = value_at(document.get_ref(), &["project", "requires-python"]) else {
        return Ok(None);
    };
    let number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let stated = value.get_ref().as_str();
    stated
        .and_then(|stated| stated.strip_prefix(">="))
        .filter(|version| {
            version
                .split_once('.')
                .is_some_and(|(major, minor)| number(major) && number(minor))
        })
        .map(|version| Some(version.to_owned()))
        .ok_or_else(|| {
            ToolFailure::new(
                NAME,
                &format!(
                    "`requires-python` of `{MEMBER}/{PROJECT}` is not in the one form that the stage reads, so the oldest Python to run the tests on is unknown."
                ),
                "Write it as `>=<major>.<minor>`, with no space and no other clause.",
            )
        })
}

/// Returns whether `change` owes the tests a run on the floor: it touches the
/// member, or what changed is unknown.
#[must_use]
pub fn owed(change: &Change) -> bool {
    change.touches(&format!("{MEMBER}/"))
}

/// Returns the floor where the tests run on it too: where it is owed, and is
/// not the Python that the environment has.
#[must_use]
pub fn second<'f>(change: &Change, floor: Option<&'f str>, built: &Built) -> Option<&'f str> {
    floor.filter(|floor| owed(change) && !is(&built.python, floor))
}

/// Returns whether the Python of `version`, as `3.11.18`, is the floor.
fn is(version: &str, floor: &str) -> bool {
    version
        .strip_prefix(floor)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

/// Returns the sentence that the stage's note adds: which Pythons the tests
/// ran on, and why not on the floor; nothing where the project states none.
#[must_use]
pub fn note(change: &Change, floor: Option<&str>, built: &Built) -> String {
    let Some(floor) = floor else {
        return String::new();
    };
    let python = &built.python;
    if is(python, floor) {
        format!(" It ran them on Python {python}, the oldest that the package supports.")
    } else if owed(change) {
        format!(
            " It ran them on Python {python}, and again on {floor}, the oldest that the package supports."
        )
    } else {
        format!(
            " It ran them on Python {python}, and not on {floor}, the oldest that the package supports, since the change touches nothing under `{MEMBER}/`."
        )
    }
}
