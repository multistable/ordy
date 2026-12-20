// SPDX-License-Identifier: MIT OR Apache-2.0
//! The time allowance (`TEST-027`), which the test stage applies to the
//! report it reads: a test past it and still past it alone, on a recorded
//! stand-in; one that fits alone, on another; tests that nextest ended at
//! the bound of the profile, on a third; and what the stage starts, and how,
//! when it times a test again.

use xtask::context::Context;
use xtask::finding::Exit;
use xtask::stage::Stage;
use xtask::stages::nextest::Nextest;

use crate::fake::{Fake, exits, run, tool_lines};
use crate::map::{manifest, planted};
use crate::rules::forgetful::Forgetful;
use crate::rules::recorded::replay;

/// The recorded stand-in whose one slow test waits five seconds.
const SLOW: &str = include_str!("../cases/rules/time-slow.txt");
/// The recorded stand-in whose one test waits among the others, and not
/// alone.
const BUSY: &str = include_str!("../cases/rules/time-busy.txt");
/// The recorded stand-in whose two tests never end, under a bound cut to
/// six seconds, with the report that nextest wrote when it ended them.
const ENDED: &str = include_str!("../cases/rules/time-ended.txt");

/// What `verify` starts to time a test alone, after `-E` and its expression.
const ALONE: &str = "--profile verify-alone --tool-config-file xtask:/r/tools/xtask/nextest.toml --tool-config-file xtask-store:/r/target/xtask/nextest-store.toml --user-config-file none --cargo-message-format json";

const FIX: &str = "Make the test faster: pass the clock in as a parameter, wait on no real time, and do the work it repeats once.";

/// What a finding says to do of a test that gives no time alone.
const UNTIMED: &str = "Run the test alone to read why it gives no time there, as one that ends its runner's process gives none. Make it pass alone, and then faster, where it is still slow.";

/// Where nextest writes the report of every test, and of a test alone.
const REPORT: &str = "/r/target/nextest/verify/junit.xml";
const REPORT_ALONE: &str = "/r/target/nextest/verify-alone/junit.xml";

/// A report of the tool's crate in which a first test took no time, and
/// `finding::tests::slow` took `seconds`.
fn report(seconds: &str) -> String {
    format!(
        r#"<testsuites><testsuite name="xtask"><testcase name="finding::tests::quick" classname="xtask" time="0.004"/><testcase name="finding::tests::slow" classname="xtask" time="{seconds}"/></testsuite></testsuites>"#
    )
}

/// The source that declares `finding::tests::slow`, on its line 6.
const SOURCE: (&str, &str) = (
    "/r/tools/xtask/src/finding.rs",
    "//! A stand-in.\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn slow() {\n        assert!(true);\n    }\n}\n",
);

/// A test past its allowance, and still past it alone, is found at its
/// function.
///
/// Scenario: the stand-in crate `slow`, in the row `mechanisms`, holds one
/// test that waits five seconds and one that takes no time. `verify --tests`
/// is replayed on it, with the two reports that nextest wrote.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - the one finding is `TEST-027`, at the line of the recorded source that
///   declares the test;
/// - one program is started to time the test alone: nextest, on the test's
///   crate and binary, under the profile `verify-alone`.
#[test]
fn a_test_past_its_allowance_alone_too_is_found_at_its_function() {
    let (fake, run, printed) = replay(SLOW);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    let source = "crates/mechanisms/slow/src/lib.rs";
    let declared = manifest(SLOW, source)
        .iter()
        .position(|line| line.contains("fn a_long_wait_ends("))
        .map(|index| index + 1);
    assert_eq!(declared, Some(14));
    assert_eq!(run.out.len(), 1);
    assert!(run.out[0].starts_with(&format!(
        "[TEST-027] {source}:14: The test `tests::a_long_wait_ends` took 5."
    )));
    assert!(run.out[0].ends_with(&format!(
        " s timed again alone, past the 4 s a test may take. — fix: {FIX}"
    )));
    assert_eq!(
        fake.lines("--profile verify-alone"),
        [format!(
            "cargo nextest run -p ordy-slow -E binary_id(=ordy-slow) & test(=tests::a_long_wait_ends) {ALONE}"
        )]
    );
}

/// A test past its allowance that fits alone is no finding.
///
/// Scenario: the stand-in crate `busy`, in the row `mechanisms`, holds one
/// test that waits five seconds among the others and none alone.
/// `verify --tests` is replayed on it, with the two reports that nextest
/// wrote.
///
/// Expected behavior:
/// - the run prints nothing, as the real run did, and exits clean;
/// - the recorded reports say why: the test took more than 4 seconds among
///   the others, and less alone;
/// - the test was timed alone once.
#[test]
fn a_test_past_its_allowance_that_fits_alone_is_no_finding() {
    let (fake, run, printed) = replay(BUSY);

    assert_eq!(printed, Vec::<String>::new());
    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    let took = |report: &str| -> Option<f64> {
        let lines = manifest(BUSY, report);
        let case = lines
            .iter()
            .find(|line| line.contains("tests::a_wait_among_the_others_ends"))?;
        let (_, time) = case.split_once("time=\"")?;
        time.split('"').next()?.parse().ok()
    };
    assert!(took("target/nextest/verify/junit.xml").is_some_and(|seconds| seconds > 4.0));
    assert!(took("target/nextest/verify-alone/junit.xml").is_some_and(|seconds| seconds < 4.0));
    assert_eq!(fake.lines("--profile verify-alone").len(), 1);
}

/// A test that nextest ended is found as ended, at its function, and is not
/// timed again alone.
///
/// Scenario: the stand-in crate `hang`, in the row `mechanisms`, holds a
/// test that sleeps for ten minutes, one that waits on a program that runs
/// as long, and one that takes no time. Under a bound cut to six seconds,
/// nextest ended the first two, past the allowance, and exited 100.
/// `verify --tests` runs on the recorded stand-in, nextest exiting 100 with
/// the report that it wrote.
///
/// Expected behavior:
/// - the run exits with findings;
/// - the recorded source declares the two tests on its lines 11 and 19;
/// - the findings are exactly two `[nextest]` lines, in the report's order:
///   each names its test at the line that declares it, says that it ran
///   past the time that the profile `verify` gives a test and that nextest
///   ended it, and names the report that holds what it printed;
/// - no program is started to time a test alone.
#[test]
fn a_test_that_nextest_ended_is_found_as_ended_at_its_function_and_not_timed_again() {
    let (fake, _) = planted(ENDED);
    let fake = fake.answering("--profile verify ", exits(100, ""));

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Findings);
    let source = manifest(ENDED, "crates/mechanisms/hang/src/lib.rs");
    let declared = |function: &str| {
        source
            .iter()
            .position(|line| line.contains(&format!("fn {function}(")))
            .map(|index| index + 1)
    };
    assert_eq!(
        (
            declared("a_sleep_never_ends"),
            declared("a_wait_on_a_program_never_ends")
        ),
        (Some(11), Some(19))
    );
    let ended = |line: u32, test: &str| {
        format!(
            "[nextest] crates/mechanisms/hang/src/lib.rs:{line}: The test `{test}` ran past the time that the profile `verify` of `tools/xtask/nextest.toml` gives a test, and nextest ended it. — fix: Read what `target/nextest/verify/junit.xml` holds of it, and make it end: bound each wait on a program, a file or a lock, and wait on no real time."
        )
    };
    assert_eq!(
        run.out,
        [
            ended(11, "tests::a_sleep_never_ends"),
            ended(19, "tests::a_wait_on_a_program_never_ends"),
        ]
    );
    assert_eq!(fake.lines("--profile verify-alone"), Vec::<String>::new());
}

/// A run in which no test is past its allowance starts no second program.
///
/// Scenario: on the clean machine, nextest's report gives one test exactly
/// 4 seconds and another 0.004.
///
/// Expected behavior:
/// - `verify --tests` exits clean;
/// - nextest is started once, for every test, and never under the profile
///   that times a test alone.
#[test]
fn a_run_with_no_test_past_its_allowance_starts_no_second_program() {
    let fake = Fake::clean().with_file(REPORT, &report("4.000"));

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(fake.lines("nextest run").len(), 1);
    assert_eq!(fake.lines("--profile verify-alone"), Vec::<String>::new());
}

/// A test that cannot be timed again keeps its first time, and one whose
/// function no file declares is found at its crate's manifest.
///
/// Scenario: on the clean machine, the report gives a test of the tool's
/// crate 4.001 seconds; the run alone leaves no report, and the machine
/// holds no source of the crate.
///
/// Expected behavior:
/// - the one finding is `TEST-027` at line 1 of the tool's manifest, with
///   4.00 seconds, and with the sentence that there is no time of it alone.
#[test]
fn a_test_that_cannot_be_timed_again_keeps_its_first_time_at_its_crate_s_manifest() {
    let fake = Fake::clean().with_file(REPORT, &report("4.001"));

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[TEST-027] tools/xtask/Cargo.toml:1: The test `finding::tests::slow` took 4.00 s, past the 4 s a test may take, and no time of it alone could be taken. — fix: {UNTIMED}"
        )]
    );
}

/// The report of an earlier run alone never stands in for this one's.
///
/// Scenario: a test of the tool's crate took 5.21 seconds. The machine holds
/// the report of an earlier run alone, which gave it 0.90 seconds, and
/// forgets that report once it is removed; this run alone writes none.
///
/// Expected behavior:
/// - the test keeps its first time, and is found: the earlier report was
///   removed before the test was run alone, and is not read.
#[test]
fn the_report_of_an_earlier_run_alone_never_stands_in_for_this_one_s() {
    let fake = Fake::clean()
        .with_file(REPORT, &report("5.210"))
        .with_file(REPORT_ALONE, &report("0.900"))
        .with_file(SOURCE.0, SOURCE.1);
    let context = Context::load(&fake).expect("the fake answers cargo metadata");
    let system = Forgetful::new(fake, &[], &[REPORT_ALONE]);

    let outcome = Nextest.run(&context, &system);

    let found: Vec<String> = outcome.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        found,
        [format!(
            "[TEST-027] tools/xtask/src/finding.rs:6: The test `finding::tests::slow` took 5.21 s, past the 4 s a test may take, and no time of it alone could be taken. — fix: {UNTIMED}"
        )]
    );
}

/// The run alone is started without a variable that tells a test to rewrite
/// what it compares with, as every test is.
///
/// Scenario: `GOLDENS` is set in the environment of `verify --tests`, and a
/// test of the tool's crate took 5.21 seconds, then 5.18 alone.
///
/// Expected behavior:
/// - the finding is at line 6 of the source that declares the test, with
///   both times;
/// - nextest is started twice, and neither program finds `GOLDENS` set.
#[test]
fn the_run_alone_starts_without_a_variable_that_rewrites() {
    let fake = Fake::clean()
        .with_var("GOLDENS", "1")
        .with_file(REPORT, &report("5.210"))
        .with_file(REPORT_ALONE, &report("5.180"))
        .with_file(SOURCE.0, SOURCE.1);

    let run = run("verify --tests", &fake);

    assert_eq!(
        run.out,
        [format!(
            "[TEST-027] tools/xtask/src/finding.rs:6: The test `finding::tests::slow` took 5.21 s, and 5.18 s timed again alone, past the 4 s a test may take. — fix: {FIX}"
        )]
    );
    assert_eq!(
        fake.lines("--profile verify-alone"),
        [format!(
            "cargo nextest run -p xtask -E binary_id(=xtask) & test(=finding::tests::slow) {ALONE}"
        )]
    );
    assert_eq!(fake.found("nextest run", "GOLDENS"), [None, None]);
}

/// While the tree's cargo configuration sets such a variable, no test is
/// started, alone or not.
///
/// Scenario: `.cargo/config.toml` sets `GOLDENS` under `[env]`, and a report
/// on the machine gives a test 5.21 seconds.
///
/// Expected behavior:
/// - the one finding is `[rewrite]`, and none is `TEST-027`;
/// - nextest is never started.
#[test]
fn while_the_configuration_sets_a_variable_that_rewrites_no_test_is_timed() {
    let fake = Fake::clean()
        .with_file("/r/.cargo/config.toml", "[env]\nGOLDENS = \"1\"\n")
        .with_file(REPORT, &report("5.210"))
        .with_file(REPORT_ALONE, &report("5.180"));

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Findings);
    let lints: Vec<&str> = run
        .out
        .iter()
        .filter_map(|line| line.split_once(' ').map(|(lint, _)| lint))
        .collect();
    assert_eq!(lints, ["[rewrite]"]);
    assert_eq!(fake.lines("nextest run"), Vec::<String>::new());
}

/// A test that failed and is past its allowance is found twice: as failed,
/// and as slow.
///
/// Scenario: nextest exits 100, and its report holds one case of the tool's
/// crate that failed after 5.21 seconds; alone it takes 5.18.
///
/// Expected behavior:
/// - the findings are `[nextest]` for the failure and `[TEST-027]` for the
///   time, and no tool failed.
#[test]
fn a_failed_test_past_its_allowance_is_found_as_failed_and_as_slow() {
    let failed = r#"<testsuites><testsuite name="xtask"><testcase name="finding::tests::slow" classname="xtask" time="5.210"><failure message="panicked">thread 'finding::tests::slow' (7) panicked at tools/xtask/src/finding.rs:7:9:
assertion failed: false</failure></testcase></testsuite></testsuites>"#;
    let fake = Fake::clean()
        .answering("--profile verify ", exits(100, ""))
        .with_file(REPORT, failed)
        .with_file(REPORT_ALONE, &report("5.180"))
        .with_file(SOURCE.0, SOURCE.1);

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Findings);
    let heads: Vec<&str> = run
        .out
        .iter()
        .filter_map(|line| line.split_once(": ").map(|(head, _)| head))
        .collect();
    assert_eq!(
        heads,
        [
            "[TEST-027] tools/xtask/src/finding.rs:6",
            "[nextest] tools/xtask/src/finding.rs:7",
        ]
    );
    assert_eq!(tool_lines(&run.err), Vec::<&str>::new());
}

/// A slow test that does not pass alone is found, however soon it ended there.
///
/// Scenario: a test of the tool's crate took 5.21 seconds and passed among
/// the others; alone it panicked after 0.01, for what it needs is left by
/// another test.
///
/// Expected behavior:
/// - the one finding is `TEST-027`, at line 6 of the source that declares the
///   test: it gives the first time and the allowance, and says that the test
///   failed alone;
/// - its fix is to make the test pass alone.
#[test]
fn a_slow_test_that_does_not_pass_alone_is_found_however_soon_it_ended_there() {
    let alone = r#"<testsuites><testsuite name="xtask"><testcase name="finding::tests::slow" classname="xtask" time="0.010"><failure message="panicked" type="test failure with exit code 101">thread 'finding::tests::slow' (7) panicked at tools/xtask/src/finding.rs:7:9:
assertion failed: false</failure></testcase></testsuite></testsuites>"#;
    let fake = Fake::clean()
        .with_file(REPORT, &report("5.210"))
        .with_file(REPORT_ALONE, alone)
        .with_file(SOURCE.0, SOURCE.1)
        .answering("--profile verify-alone", exits(100, ""));

    let run = run("verify --tests", &fake);

    assert_eq!(
        run.out,
        [
            "[TEST-027] tools/xtask/src/finding.rs:6: The test `finding::tests::slow` took 5.21 s, past the 4 s a test may take, and failed when it was run again alone. — fix: Make the test pass alone: one that passes only beside others leans on what they leave, so set up in it what it needs. Then make it faster, where it is still slow."
        ]
    );
}
