// SPDX-License-Identifier: MIT OR Apache-2.0
//! The member's tests, run by pytest, read back from the `JUnit` report
//! that pytest writes under the target directory.
//!
//! The run is asked for the test files that the change chooses
//! ([`selection`]), or for every test. Whatever it is asked for, it must
//! run it: the count that pytest's last line gives of what ran is held
//! against the count of what it collected, so that a test skipped,
//! deselected or expected to fail fails the stage; a run that prints no such
//! line cannot be counted, and is a failed tool. A file that pytest never
//! collected is none of those, so each test file the run was asked for must
//! also hold a case of the report ([`held`]).
//!
//! pytest runs as the module of the environment's own Python, never as a
//! program that uv finds on `PATH`, and names its Python above its tests: a
//! run on another than the one it was started for is a failed tool
//! ([`On::elsewhere`]).
//!
//! pytest is given the member's `pyproject.toml` as its configuration and
//! the member's folder as its root, and is started without the variables of
//! [`UNSET`] and of [`rewrite::VARIABLES`], and without those of uv's that
//! [`crate::stages::python::unswayed`] names, so that no other file and no
//! variable of the caller's chooses what it runs.
//!
//! The tests import the package as it would ship: the stage builds the
//! package's wheel, with the extension module inside it, and installs it
//! under the target directory ([`wheel`]), and Python reads the package
//! from there alone. So the stage also runs for a change to what the
//! extension module is built from, and its note says what it built and how
//! long that took.
//!
//! The tests run on the Python of the member's environment, and again on the
//! oldest that the package supports where the change owes that ([`floor`]),
//! each run judged alike, and the two held against each other. Each test's
//! time is judged on the first of them, as `TEST-027` judges a test of Rust
//! ([`timed`]): a case past its allowance is run again alone, on that same
//! Python.
//!
//! One run of the stage at a time works in a tree. The stage holds a lock
//! under the target directory ([`lock_file`]) from before the old report is
//! removed until the new one is read, so that a second run, as a stop's
//! beside one by hand, waits its turn and never builds, installs or tests
//! in a folder that the first is filling. A run that does not have the lock
//! within [`LOCK_WAIT`] is a failed tool, and says so.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::changed::Change;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::junit::Failed;
use crate::rewrite;
use crate::stage::{Decision, Kind, Stage};
use crate::stages::python::floor::{self, On};
use crate::stages::python::held::Cases;
use crate::stages::python::printed::{Counts, counts, ran_on};
use crate::stages::python::selection::{self, Chosen};
use crate::stages::python::{
    MEMBER, PROJECT, Said, held, judged, others, starter, timed, uv_run_on, wheel, without_member,
};
use crate::stages::{Tool, at_file};
use crate::system::{Invocation, Output, System};

/// The stage's name, and the id of its findings.
pub const NAME: &str = "pytest";

/// pytest's exit code when it went through its tests and one failed.
const TESTS_FAILED: i32 = 1;

/// pytest's exit code when it collected no test.
const NO_TESTS: i32 = 5;

/// The variables that would add options or plugins to every run of pytest,
/// which the stage starts it without.
pub const UNSET: [&str; 2] = ["PYTEST_ADDOPTS", "PYTEST_PLUGINS"];

/// How long the stage waits for another run of itself in the same tree
/// before it gives up: the stage's limit.
pub const LOCK_WAIT: Duration = Duration::from_secs(600);

/// What the stage adds to its note when it did not have its lock.
pub const LOCKED: &str = "It ran no test: it did not have the stage's lock.";

/// Returns the file under the target directory that a run of the stage
/// locks, so that a second run in the same tree waits for the first.
#[must_use]
pub fn lock_file(context: &Context) -> PathBuf {
    context.scratch("locks").join(format!("{MEMBER}.lock"))
}

/// Takes the stage's lock, which is held until the value is dropped; else
/// returns the failed tool that says why the stage does not have it.
fn locked(context: &Context, system: &dyn System) -> Result<Box<dyn Send>, Outcome> {
    let file = lock_file(context);
    let failed = |message: &str, fix: &str| Outcome::failed(ToolFailure::new(NAME, message, fix));
    match system.lock(&file, LOCK_WAIT) {
        Ok(Some(held)) => Ok(held),
        Ok(None) => Err(failed(
            &format!(
                "Another run of the member's tests held the lock `{}` for {} s.",
                file.display(),
                LOCK_WAIT.as_secs()
            ),
            "Wait for that run to end, and run `cargo xtask verify` again.",
        )),
        Err(why) => Err(failed(
            &format!("The lock `{}` could not be taken: {why}.", file.display()),
            "Make its folder writable, and run `cargo xtask verify` again.",
        )),
    }
}

/// The member's tests.
#[derive(Debug, Default)]
pub struct Pytest {
    /// What the run was asked for and why, once it has run.
    said: Said,
}

impl Stage for Pytest {
    fn name(&self) -> &'static str {
        NAME
    }

    fn kind(&self) -> Kind {
        Kind::Test
    }

    fn decide(&self, context: &Context) -> Decision {
        let wakes = match &context.change {
            Change::Unknown(_) => true,
            Change::Known { paths, .. } => paths.iter().any(|changed| {
                changed.path.starts_with(&format!("{MEMBER}/"))
                    || selection::built_from(&changed.path)
                    || selection::of_the_engine(context, &changed.path)
            }),
        };
        if wakes {
            Decision::Run
        } else {
            Decision::Skip(context.change.untouched(&format!(
                "nothing under `{MEMBER}/`, no file of the workspace's build or of a crate that the extension module or the program `{}` is built from, and not the manifest that pins the wheel's builder",
                wheel::PROGRAM
            )))
        }
    }

    fn detail(&self, _context: &Context) -> Option<String> {
        self.said.said()
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        if let Some(outcome) = without_member(context, system, &self.said) {
            return outcome;
        }
        let _held = match locked(context, system) {
            Ok(held) => held,
            Err(stopped) => {
                self.said.say(LOCKED);
                return stopped;
            }
        };
        let floor = match floor::stated(context, system) {
            Ok(floor) => floor,
            Err(unread) => return Outcome::failed(unread),
        };
        let built = match wheel::installed(context, system) {
            Ok(built) => built,
            Err(stopped) => {
                self.said.say(wheel::NOT_BUILT);
                return stopped;
            }
        };
        let held = held::files(context, system);
        let chosen = selection::chosen(context, &held);
        self.said.say(&format!(
            "{}{} {}",
            built.said(),
            floor::note(&context.change, &floor, &built),
            chosen.said()
        ));
        // Asked for every test, pytest is given no file and reads the
        // project's `testpaths`; every test file the member holds is owed.
        let (asked, files) = match chosen {
            Chosen::Every(_) => (held.clone(), Vec::new()),
            Chosen::Files(files) => (files.clone(), files),
        };
        let on = |floor| On {
            built: &built,
            floor,
        };
        let (mut outcome, newest) = ran(context, system, &on(None), &files, &asked, &held);
        if let Some(floor) = floor::second(&context.change, &floor, &built) {
            let on = on(Some(floor));
            let (older, oldest) = ran(context, system, &on, &files, &asked, &held);
            let findings = on.beyond(&outcome.findings, older.findings);
            outcome.findings.extend(findings);
            outcome.findings.extend(held::apart(&newest, &oldest, &on));
            outcome.failures.extend(older.failures);
        }
        outcome.findings.extend(others(context, system, NAME));
        outcome
    }
}

/// Runs the suite `on` one Python, asked for `files`, and returns what it
/// found: each test of the member's files, `held`, that failed or ran too
/// long, and each of `asked` that the run was owed and left out; with the
/// cases of a run that went through its tests, and none of any other.
fn ran(
    context: &Context,
    system: &dyn System,
    on: &On,
    files: &[String],
    asked: &[String],
    held: &[String],
) -> (Outcome, Cases) {
    let report = on.report(context);
    let (invocation, output) = match started(context, system, on, &report, files) {
        Ok(ended) => ended,
        Err(stopped) => return (stopped, Cases::new()),
    };
    let (mut outcome, mut cases) = read_back(system, &report, &output, asked, held, on);
    let slow = timed::allowance(context, system, on, &report, held);
    if output.succeeded() {
        outcome.absorb(slow);
        return (outcome, cases);
    }
    if output.code != Some(TESTS_FAILED) {
        cases.clear();
    }
    let mut findings = outcome.findings;
    if output.code == Some(NO_TESTS) {
        findings.push(none_collected(on));
    }
    // With no report, uv or pytest stopped before any test ran: a tool's
    // failure, judged below.
    match Tool::new(NAME, "").cases(system, &report) {
        Ok(failed) => {
            let limit = timed::limit(context, system);
            findings.extend(failed.iter().map(|case| {
                if timed::is_ended(case, limit) {
                    timed::ended(context, system, on, held, case)
                } else {
                    finding(case, held, on)
                }
            }));
        }
        Err(failure) => outcome.failures.push(failure),
    }
    let mut judged = judged(NAME, &invocation, &output, findings);
    judged.failures.extend(outcome.failures);
    judged.absorb(slow);
    (judged, cases)
}

/// Runs the suite `on` one Python, asked for `files`, and returns its command
/// with how it ended; its report goes to `report`, where that of an earlier
/// run is removed first, so that it never stands for this one's.
///
/// # Errors
///
/// Returns the failed tool of a run that did not start, and of one that does
/// not prove its Python: it was on another than it was started for, or it
/// passed and named none. Nothing that such a run wrote is taken.
pub(super) fn started(
    context: &Context,
    system: &dyn System,
    on: &On,
    report: &Path,
    files: &[String],
) -> Result<(Invocation, Output), Outcome> {
    if let Err(why) = system.remove(report) {
        let message = format!(
            "The old report `{}` cannot be removed: {why}",
            report.display()
        );
        return Err(Outcome::failed(ToolFailure::new(
            NAME,
            &message,
            "Remove the file by hand, and run `cargo xtask verify` again.",
        )));
    }
    let invocation = suite(context, on, report, files);
    let output = starter(context).launch(system, &invocation)?;
    let strange = match ran_on(&output.stdout) {
        Some(ran) => on.elsewhere(context, ran),
        None => output.succeeded().then(|| unknown(on, "named no Python")),
    };
    strange.map_or(Ok((invocation, output)), |strange| {
        Err(Outcome::failed(strange))
    })
}

/// Returns the command that runs the suite `on` one Python, its report
/// written to `report`: the test files, or the tests by their ids, of
/// `files`, or every test when it names none. Python does not read modules
/// from the member's folder for it (`-P`), as it would not for the program
/// `pytest`.
fn suite(context: &Context, on: &On, report: &Path, files: &[String]) -> Invocation {
    let report = report.to_string_lossy();
    let mut args = vec![
        "python",
        "-P",
        "-m",
        "pytest",
        "-p",
        "no:cacheprovider",
        "-o",
        "junit_family=xunit1",
        "--junitxml",
        &report,
        "-c",
        PROJECT,
        "--rootdir",
        ".",
    ];
    args.extend(files.iter().map(String::as_str));
    let invocation = rewrite::without(uv_run_on(context, on.floor, &args))
        .with_env("PYTHONPATH", &on.built.site.to_string_lossy())
        .with_env(wheel::TEST_PROGRAM, &on.built.program.to_string_lossy());
    UNSET
        .iter()
        .fold(invocation, |invocation, name| invocation.without_env(name))
}

/// Returns what the stage finds beside the failed tests of a run: a test
/// that the run left out by pytest's own count, a test file of `asked`
/// with no case in the report, and a passing run that cannot be counted; with
/// the cases that the report gives each of the member's test files, `held`.
/// Each fix names pytest run by hand `on` that run's Python.
fn read_back(
    system: &dyn System,
    report: &Path,
    output: &Output,
    asked: &[String],
    held: &[String],
    on: &On,
) -> (Outcome, Cases) {
    let (mut outcome, mut cases) = (Outcome::default(), Cases::new());
    let counted = counts(&output.stdout);
    outcome
        .findings
        .extend(counted.and_then(|counted| left_out(counted, on)));
    if counted.is_none() && output.succeeded() {
        outcome
            .failures
            .push(unknown(on, "printed no line of counts"));
    }
    match system.read(report) {
        Ok(xml) => match held::reported(&xml, held) {
            Ok(reported) => {
                outcome.findings.extend(held::unrun(asked, &reported, on));
                cases = reported;
            }
            Err(why) => outcome.failures.push(ToolFailure::new(
                NAME,
                &format!("The report `{}` cannot be read: {why}", report.display()),
                &format!(
                    "Read `{}` by hand, and run `cargo xtask verify` again.",
                    report.display()
                ),
            )),
        },
        Err(_) if output.succeeded() => outcome.failures.push(unknown(on, "wrote no report")),
        Err(_) => {}
    }
    (outcome, cases)
}

/// Returns the failed tool of a run `on` one Python that passed and did
/// `what`, so that what it ran is unknown.
fn unknown(on: &On, what: &str) -> ToolFailure {
    ToolFailure::new(
        NAME,
        &format!(
            "`uv run pytest` {what}{}, so what the member's suite ran is unknown.",
            on.said()
        ),
        &format!(
            "Run `{}` in `{MEMBER}`, and remove what keeps it from printing the Python that it runs on above its tests and their counts below them, and from writing its report.",
            on.by_hand("-v")
        ),
    )
}

/// The finding for a run that collected no test; its fix names pytest run
/// by hand `on` that run's Python.
fn none_collected(on: &On) -> Finding {
    at_file(
        NAME,
        &format!("{MEMBER}/{PROJECT}"),
        &format!("The member's suite collected no test{}.", on.said()),
        &format!(
            "Run `{}` in `{MEMBER}`, and restore the tests that it no longer collects.",
            on.by_hand("-q")
        ),
    )
}

/// Returns the finding for a run that left a test out, at the member's
/// `pyproject.toml`; `None` when every test it collected ran. Its fix names
/// pytest run by hand `on` that run's Python.
#[must_use]
pub fn left_out(counted: Counts, on: &On) -> Option<Finding> {
    let left = counted.skipped + counted.deselected + counted.expected;
    (left > 0).then(|| {
        at_file(
            NAME,
            &format!("{MEMBER}/{PROJECT}"),
            &format!(
                "The member's suite ran {} of the {} test(s) it collected{}: {} skipped, {} deselected and {} expected to fail",
                counted.held - left,
                counted.held,
                on.said(),
                counted.skipped,
                counted.deselected,
                counted.expected
            ),
            &format!(
                "Run `{}` in `{MEMBER}` to read which tests it leaves out, and let each run; a test that must go is removed",
                on.by_hand("-q -rsxX")
            ),
        )
    })
}

/// Returns the line of the test file `file` that the failure of `case` was
/// raised at: the last of it in the failure's traceback, which names the file
/// from the member's folder, or by its whole path once a test has changed
/// folder.
pub(super) fn raised(case: &Failed, file: &str) -> Option<u32> {
    case.text.lines().rev().find_map(|line| {
        let (folder, rest) = line.split_once(file)?;
        let named = folder.is_empty() || folder.starts_with('/') && folder.ends_with('/');
        named
            .then_some(rest)?
            .strip_prefix(':')?
            .split_once(':')?
            .0
            .parse()
            .ok()
    })
}

/// Returns the finding for one failed test: at the line of its test file
/// where it failed, else at the file's first line, else at the member's
/// `pyproject.toml`. The file is the one of `held` that ran it
/// ([`held::holding`]); a file that pytest could not collect is a case with no
/// class. The fix names pytest run by hand `on` that run's Python, asked for
/// that one test ([`held::id`]).
#[must_use]
pub fn finding(case: &Failed, held: &[String], on: &On) -> Finding {
    let uncollected = case.class.is_empty();
    let file = held::holding(&case.class, &case.name, held);
    let path = file.map_or_else(
        || format!("{MEMBER}/{PROJECT}"),
        |file| format!("{MEMBER}/{file}"),
    );
    let said = case.message.lines().next().map_or("", str::trim);
    let what = if uncollected {
        format!(
            "The tests of `{}` could not be collected{}",
            case.name,
            on.said()
        )
    } else {
        format!("The test `{}` failed{}", case.name, on.said())
    };
    let message = if said.is_empty() {
        format!("{what}.")
    } else {
        format!("{what}: {said}")
    };
    let target = match file {
        Some(file) if uncollected => file.clone(),
        Some(file) => held::id(file, &case.class, &case.name),
        None => case.name.clone(),
    };
    Finding::new(
        NAME,
        &path,
        file.and_then(|file| raised(case, file)).unwrap_or(1),
        &message,
        &format!(
            "Run `{}` in `{MEMBER}` to read its output, and correct the test or the code.",
            on.by_hand(&format!("'{target}'"))
        ),
    )
}
