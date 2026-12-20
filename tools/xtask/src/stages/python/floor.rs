// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Pythons that the member's tests run on: the one of the member's
//! environment, which uv took of those the package supports as it made it
//! and which it keeps, and the floor, the oldest that the package supports.
//!
//! The floor is what `requires-python` of the member's `pyproject.toml`
//! states, and no other place; for a project that states none, no test runs
//! ([`stated`]). The tests run on it as well where the change touches the
//! member, and where what changed is unknown, as under `--all`: code that
//! only a newer Python takes is red there, and nowhere else ([`owed`]). They
//! run there on the same wheel, whose extension module is built for every
//! Python from the floor on, in an environment of their own.
//!
//! Each run proves which Python it was on, by the line that pytest prints
//! above its tests ([`On::elsewhere`]). Both runs hold the same cases
//! ([`crate::stages::python::held::apart`]), and a fault is given once only
//! where both show the same ([`On::beyond`]).

use std::path::PathBuf;

use toml::de::DeTable;

use crate::changed::Change;
use crate::changelog::release::program::value_at;
use crate::context::Context;
use crate::finding::{Finding, ToolFailure};
use crate::stages::python::pytest::NAME;
use crate::stages::python::wheel::Built;
use crate::stages::python::{MEMBER, PROJECT, environment};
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

    /// Returns the Python that the run is started for: the floor, else the
    /// version of the environment's own.
    #[must_use]
    pub fn python(&self) -> &str {
        self.floor.unwrap_or(&self.built.python)
    }

    /// Returns the failed tool of a run that was on `ran`, the version that
    /// pytest printed of its Python, and was started for another; nothing
    /// where the two are one minor version.
    #[must_use]
    pub fn elsewhere(&self, context: &Context, ran: &str) -> Option<ToolFailure> {
        (minor(ran) != minor(self.python())).then(|| {
            ToolFailure::new(
                NAME,
                &format!(
                    "`uv run pytest` ran on Python {ran}, and was started for Python {}, so what the member's suite does there is unknown.",
                    self.python()
                ),
                &format!(
                    "Remove `{}`, the environment that uv keeps for that Python and makes anew, and run `cargo xtask verify` again.",
                    environment(context, self.floor).display()
                ),
            )
        })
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
    /// fault that both show is given once: the two are at one line, say the
    /// same but for the words that name the floor, and their fixes run the
    /// same test, or read the report of the same one. So a run that left out
    /// more tests than the other, and a test that fails otherwise, are found
    /// beside what `newest` holds.
    #[must_use]
    pub fn beyond(&self, newest: &[Finding], mut found: Vec<Finding>) -> Vec<Finding> {
        let (said, choosing, report) = (self.said(), self.choosing(), self.named());
        let own = On {
            floor: None,
            ..*self
        }
        .named();
        found.retain(|finding| {
            let same = Finding {
                message: finding.message.replacen(&said, "", 1),
                fix: finding
                    .fix
                    .replacen(&choosing, "", 1)
                    .replacen(&report, &own, 1),
                ..finding.clone()
            };
            !newest.contains(&same)
        });
        found
    }
}

/// Returns the floor that the member's project states, as `3.11`.
///
/// # Errors
///
/// Returns a [`ToolFailure`] when the project states no `requires-python`,
/// or states it in any form but `>=<major>.<minor>`: no suite runs whose
/// oldest Python is unknown.
pub fn stated(context: &Context, system: &dyn System) -> Result<String, ToolFailure> {
    let project = context.root.join(MEMBER).join(PROJECT);
    let text = system.read(&project).unwrap_or_default();
    let document = DeTable::parse(&text).ok();
    let number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    document
        .as_ref()
        .and_then(|document| value_at(document.get_ref(), &["project", "requires-python"]))
        .and_then(|value| value.get_ref().as_str())
        .and_then(|stated| stated.strip_prefix(">="))
        .filter(|version| {
            version
                .split_once('.')
                .is_some_and(|(major, minor)| number(major) && number(minor))
        })
        .map(str::to_owned)
        .ok_or_else(|| {
            ToolFailure::new(
                NAME,
                &format!(
                    "`{MEMBER}/{PROJECT}` states no `requires-python` in the one form that the stage reads, so the oldest Python to run the tests on is unknown."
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
pub fn second<'f>(change: &Change, floor: &'f str, built: &Built) -> Option<&'f str> {
    (owed(change) && minor(&built.python) != floor).then_some(floor)
}

/// Returns the minor version of `version`: `3.11` of `3.11.18`. The rest is
/// not compared, since pytest prints `3.15.0` of a Python that gives its own
/// version as `3.15.0rc1`.
fn minor(version: &str) -> String {
    let parts: Vec<&str> = version.split('.').take(2).collect();
    parts.join(".")
}

/// Returns the sentence that the stage's note adds: which Pythons the tests
/// ran on, and why not on the floor.
#[must_use]
pub fn note(change: &Change, floor: &str, built: &Built) -> String {
    let python = &built.python;
    if minor(python) == floor {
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
