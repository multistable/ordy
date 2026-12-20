// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lock of the tests' stage: one run at a time builds, installs and
//! tests in a tree, a second waits its turn, and one that does not have the
//! lock within the stage's limit is a failed tool. The wait and the limit
//! are shown on a machine that holds files as a disk does, and that keeps
//! what happened in order.

use std::time::Duration;

use xtask::context::Context;
use xtask::finding::Exit;
use xtask::stage::Stage;
use xtask::stages::python::pytest::Pytest;

use crate::fake::{PYTEST_REPORT, run, tool_lines};
use crate::python::disk::Disk;
use crate::python::{SUITE, WHEEL, member, note};

/// The lock's file on the fake tree.
const LOCK: &str = "/r/target/xtask/locks/python.lock";

/// A run waits its turn for the lock, and holds it until its tests have run.
///
/// Scenario: a machine that holds files as a disk does holds the member,
/// and another run keeps the lock for 600 seconds, the stage's limit to the
/// second. maturin leaves the wheel when it runs, and pytest its report. In
/// git, the member's one test file changed, and the tests' stage runs.
///
/// Expected behavior:
/// - the first thing the stage does is ask for the lock, with a wait of 600
///   seconds, and it has it;
/// - it finds nothing and no tool fails;
/// - pytest runs while the lock is held, and letting the lock go is the
///   last thing that happens.
#[test]
fn a_run_waits_its_turn_for_the_lock_and_holds_it_until_its_tests_have_run() {
    let fake = member().in_git("M\0python/tests/test_one.py\0", "");
    let context = Context::load(&fake).expect("the fake answers cargo metadata");
    let disk = Disk::new(fake)
        .leaving("maturin build", WHEEL)
        .leaving(SUITE, PYTEST_REPORT.0)
        .with_the_lock_kept_for(Duration::from_secs(600));

    let outcome = Pytest::default().run(&context, &disk);

    assert_eq!((outcome.findings.len(), outcome.failures.len()), (0, 0));
    let events = disk.events();
    assert_eq!(
        events.iter().take(2).collect::<Vec<_>>(),
        [
            &format!("asked the lock {LOCK} for 600 s"),
            &format!("locked {LOCK}")
        ]
    );
    let tested = events
        .iter()
        .position(|event| event.starts_with(&format!("ran {SUITE}")));
    assert!(
        tested.is_some_and(|place| place + 1 < events.len()),
        "{events:?}"
    );
    assert_eq!(events.last(), Some(&format!("unlocked {LOCK}")));
}

/// A run that does not have the lock within the stage's limit is a failed tool, and starts nothing.
///
/// Scenario: the same machine, on which another run keeps the lock for 601
/// seconds, a second past the stage's limit.
///
/// Expected behavior:
/// - the stage asks for the lock, and nothing else happens: no program is
///   started and no file is removed;
/// - it finds nothing, and its one failed tool is exactly the line below,
///   which names the lock and the limit;
/// - its note says that it ran no test, since it did not have the lock.
#[test]
fn a_run_that_does_not_have_the_lock_within_the_limit_is_a_failed_tool_and_starts_nothing() {
    let fake = member().in_git("M\0python/tests/test_one.py\0", "");
    let context = Context::load(&fake).expect("the fake answers cargo metadata");
    let disk = Disk::new(fake).with_the_lock_kept_for(Duration::from_secs(601));
    let stage = Pytest::default();

    let outcome = stage.run(&context, &disk);

    assert_eq!(disk.events(), [format!("asked the lock {LOCK} for 600 s")]);
    assert_eq!(outcome.findings.len(), 0);
    let failed: Vec<String> = outcome.failures.iter().map(ToString::to_string).collect();
    assert_eq!(
        failed,
        [
            "tool `pytest` failed: Another run of the member's tests held the lock `/r/target/xtask/locks/python.lock` for 600 s. — fix: Wait for that run to end, and run `cargo xtask verify` again."
        ]
    );
    assert_eq!(
        stage.detail(&context).as_deref(),
        Some("It ran no test: it did not have the stage's lock.")
    );
}

/// A lock that cannot be taken is a failed tool, and no test is started.
///
/// Scenario: the fake machine holds the member, and no lock's file can be
/// made on it; in git, the member's one test file changed, and the tests
/// alone are run.
///
/// Expected behavior:
/// - the run exits 2, with the one failed tool below, which names the lock
///   and the system's reason;
/// - neither maturin nor pytest is started, and the stage's note says that
///   it ran no test, since it did not have the lock.
#[test]
fn a_lock_that_cannot_be_taken_is_a_failed_tool_and_no_test_is_started() {
    let fake = member()
        .with_lock_failing()
        .in_git("M\0python/tests/test_one.py\0", "");

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `pytest` failed: The lock `/r/target/xtask/locks/python.lock` could not be taken: Permission denied. — fix: Make its folder writable, and run `cargo xtask verify` again."
        ]
    );
    assert!(!fake.ran("maturin build") && !fake.ran(SUITE));
    assert!(
        note(&run.err, "pytest").ends_with("It ran no test: it did not have the stage's lock."),
        "{:?}",
        run.err
    );
}
