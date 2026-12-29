// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the reader of `JUnit` reports.

use super::{End, failed, timed};
use std::time::Duration;

/// The report that nextest 0.9.152 wrote for a crate with two failing
/// tests and one passing, as it wrote it.
const NEXTEST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuites name="nextest-run" tests="3" skipped="0" failures="2" errors="0" uuid="8c3f4332-cf4e-4364-a357-62c527da9e75" timestamp="2026-11-19T00:45:28.664+00:00" time="0.013">
    <testsuite name="a::outer" tests="1" skipped="0" errors="0" failures="1">
        <testcase name="outer" classname="a::outer" timestamp="2026-11-19T00:45:28.665+00:00" time="0.011">
            <failure message="thread &apos;outer&apos; (17917390) panicked at a/tests/outer.rs:3:5" type="test failure with exit code 101">thread &apos;outer&apos; (17917390) panicked at a/tests/outer.rs:3:5:
assertion failed: false
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace</failure>
            <system-out>
running 1 test
test outer ... FAILED

failures:

failures:
    outer

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

</system-out>
            <system-err>
thread &apos;outer&apos; (17917390) panicked at a/tests/outer.rs:3:5:
assertion failed: false
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
</system-err>
        </testcase>
    </testsuite>
    <testsuite name="a" tests="2" skipped="0" errors="0" failures="1">
        <testcase name="tests::fails" classname="a" timestamp="2026-11-19T00:45:28.665+00:00" time="0.011">
            <failure message="thread &apos;tests::fails&apos; (17917391) panicked at a/src/lib.rs:27:9" type="test failure with exit code 101">thread &apos;tests::fails&apos; (17917391) panicked at a/src/lib.rs:27:9:
assertion `left == right` failed: one and one
  left: 2
 right: 3
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace</failure>
            <system-out>
running 1 test
test tests::fails ... FAILED
</system-out>
        </testcase>
        <testcase name="tests::passes" classname="a" timestamp="2026-11-19T00:45:28.665+00:00" time="0.013"/>
    </testsuite>
</testsuites>"#;

/// The report that nextest writes gives each failed case, with its message and its text.
///
/// Scenario: the failed cases are read from `NEXTEST`, in this file: the report that nextest 0.9.152 wrote for a crate with two failing tests and one passing.
///
/// Expected behavior:
/// - the failed cases are two, in the report's order: `outer` of the binary `a::outer`, then `tests::fails` of the binary `a`;
/// - the message of the second is `thread 'tests::fails' (17917391) panicked at a/src/lib.rs:27:9`, its apostrophes read from their references;
/// - the text of the second opens with that line and a colon, and goes on ``assertion `left == right` failed: one and one``;
/// - each took 0.011 seconds.
#[test]
fn nextest_s_report_gives_each_failed_case_with_its_message_and_text() {
    let cases = failed(NEXTEST).expect("the report is well formed");

    let names: Vec<(&str, &str)> = cases
        .iter()
        .map(|case| (case.class.as_str(), case.name.as_str()))
        .collect();
    assert_eq!(names, [("a::outer", "outer"), ("a", "tests::fails")]);
    assert_eq!(
        cases[1].message,
        "thread 'tests::fails' (17917391) panicked at a/src/lib.rs:27:9"
    );
    assert!(cases[1].text.starts_with("thread 'tests::fails' (17917391) panicked at a/src/lib.rs:27:9:\nassertion `left == right` failed: one and one\n"));
    assert_eq!(
        [cases[0].took, cases[1].took],
        [Some(Duration::from_millis(11)); 2]
    );
}

/// A case that nextest ended gives its failure's type, and no message.
///
/// Scenario: the failed cases are read from a case as nextest 0.9.152 wrote it for a test that it ended at the bound of its profile: a `<failure>` with a `type` and no `message`, then the test's output.
///
/// Expected behavior:
/// - the one failed case is `tests::a_sleep_never_ends` of the binary `ordy-hang`;
/// - its type is `test timeout`;
/// - its message and its text are empty.
#[test]
fn a_case_that_nextest_ended_gives_its_failure_s_type_and_no_message() {
    let xml = r#"<testcase name="tests::a_sleep_never_ends" classname="ordy-hang" time="6.004"><failure type="test timeout"/><system-out>
running 1 test
</system-out><system-err></system-err></testcase>"#;

    let cases = failed(xml).expect("the report is well formed");

    let names: Vec<(&str, &str)> = cases
        .iter()
        .map(|case| (case.class.as_str(), case.name.as_str()))
        .collect();
    assert_eq!(names, [("ordy-hang", "tests::a_sleep_never_ends")]);
    assert_eq!(cases[0].kind, "test timeout");
    assert_eq!(
        (cases[0].message.as_str(), cases[0].text.as_str()),
        ("", "")
    );
}

/// Escapes, an ampersand and CDATA in a failure are read as the report says them.
///
/// Scenario: the failed cases are read from one case whose failure's `message` holds the references `&quot;`, `&amp;` and `&apos;`, and whose text holds `&lt;`, `&amp;`, the reference `&#x41;` and a CDATA section with a tag, an ampersand and quotes, with text before it and after it.
///
/// Expected behavior:
/// - the message is `expected "a & b", got 'c'`;
/// - the text is `left < right & A raw <tag> & "quotes" end`.
#[test]
fn escapes_an_ampersand_and_cdata_in_a_failure_are_read_as_written() {
    let xml = r#"<testcase name="t" classname="c"><failure message="expected &quot;a &amp; b&quot;, got &apos;c&apos;">left &lt; right &amp; &#x41;<![CDATA[ raw <tag> & "quotes" ]]>end</failure></testcase>"#;

    let cases = failed(xml).expect("the report is well formed");

    assert_eq!(cases[0].message, "expected \"a & b\", got 'c'");
    assert_eq!(cases[0].text, "left < right & A raw <tag> & \"quotes\" end");
}

/// A report with no failure has no failed case.
///
/// Scenario: the failed cases are read from one case that holds a `<system-out>`, and neither a `<failure>` nor an `<error>`.
///
/// Expected behavior:
/// - the report is read, and gives no failed case.
#[test]
fn a_report_with_no_failure_has_no_failed_case() {
    let xml = r#"<testcase name="a" classname="b" time="1"><system-out>&lt;fine&gt;</system-out></testcase>"#;

    assert_eq!(failed(xml), Ok(Vec::new()));
}

/// Every case gives its time, failed or passed.
///
/// Scenario: the report that nextest wrote for two failing tests and one
/// passing, whose cases took 0.011, 0.011 and 0.013 seconds.
///
/// Expected behavior:
/// - the three cases come in the report's order, each with its binary,
///   its name and its time.
#[test]
fn every_case_gives_its_time_failed_or_passed() {
    let cases = timed(NEXTEST).expect("the report is well formed");

    let times: Vec<(&str, &str, Duration)> = cases
        .iter()
        .map(|case| (case.class.as_str(), case.name.as_str(), case.took))
        .collect();
    assert_eq!(
        times,
        [
            ("a::outer", "outer", Duration::from_millis(11)),
            ("a", "tests::fails", Duration::from_millis(11)),
            ("a", "tests::passes", Duration::from_millis(13)),
        ]
    );
}

/// A timed case says how it ended, whatever stands beside it.
///
/// Scenario: a report as pytest writes it, in which every case but the
/// second gives its time. In turn, a case holds only what it printed; the
/// second, which gives none, a `<failure>`; the third nothing; the fourth
/// a `<failure>`; the fifth an `<error>` with no text; and the last a
/// `<skipped>`.
///
/// Expected behavior:
/// - the five that give their time come in the report's order: the first
///   and the third passed, the next two failed and the last was skipped.
#[test]
fn a_timed_case_says_how_it_ended_whatever_stands_beside_it() {
    let xml = r#"<testsuite><testcase name="printed" time="1"><system-out>x</system-out></testcase><testcase name="untimed"><failure message="m">t</failure></testcase><testcase name="bare" time="1" /><testcase name="failed" time="1"><failure message="m">t</failure></testcase><testcase name="broke" time="1"><error message="m"/></testcase><testcase name="skipped" time="1"><skipped type="pytest.skip" message="m">t</skipped></testcase></testsuite>"#;

    let cases = timed(xml).expect("the report is well formed");

    let ends: Vec<(&str, End)> = cases
        .iter()
        .map(|case| (case.name.as_str(), case.end))
        .collect();
    assert_eq!(
        ends,
        [
            ("printed", End::Passed),
            ("bare", End::Passed),
            ("failed", End::Failed),
            ("broke", End::Failed),
            ("skipped", End::Skipped),
        ]
    );
}

/// A case with no time, or with a time that is no number of seconds,
/// gives none.
///
/// Scenario: four cases: one with no `time`, one whose `time` is `fast`,
/// one whose `time` is `-1`, and one whose `time` is `4.5`.
///
/// Expected behavior:
/// - the last alone is timed, at 4.5 seconds.
#[test]
fn a_case_with_no_time_or_a_time_that_is_no_number_gives_none() {
    let xml = r#"<testcase name="a" classname="b"/><testcase name="c" classname="d" time="fast"/><testcase name="g" classname="h" time="-1"/><testcase name="e" classname="f" time="4.5"/>"#;

    let cases = timed(xml).expect("the report is well formed");

    let times: Vec<(&str, Duration)> = cases
        .iter()
        .map(|case| (case.name.as_str(), case.took))
        .collect();
    assert_eq!(times, [("e", Duration::from_millis(4500))]);
}

/// A report that is not well formed gives no time.
///
/// Scenario: a report whose closing tag does not match.
///
/// Expected behavior:
/// - it is refused, with the byte where the reader stopped, the tag that it expected and the one that it found.
#[test]
fn a_report_that_is_not_well_formed_gives_no_time() {
    let refused = timed("<testsuite><testcase name=\"a\" time=\"1\"></testsuite>")
        .expect_err("tags do not match");

    assert_eq!(
        refused,
        "the report is not well formed at byte 39: ill-formed XML: expected `</testcase>`, but `</testsuite>` was found"
    );
}

/// A report that is not well formed is refused.
///
/// Scenario: the failed cases are read from a report whose `<failure>` is never closed: `</testcase>` comes in its place.
///
/// Expected behavior:
/// - the reading is refused, with the byte where the reader stopped, the tag that it expected and the one that it found.
#[test]
fn a_report_that_is_not_well_formed_is_refused() {
    let refused =
        failed("<testcase name=\"a\"><failure>x</testcase>").expect_err("tags do not match");

    assert_eq!(
        refused,
        "the report is not well formed at byte 29: ill-formed XML: expected `</failure>`, but `</testcase>` was found"
    );
}

/// A reference to no character is refused with what is wrong with it,
/// wherever it stands.
///
/// Scenario: two reports that hold `&#0;`: one in a failure's text, one in a failure's `message`.
///
/// Expected behavior:
/// - each is refused; the first names the reference, the second the attribute, and both say that `0x0` is not permitted.
#[test]
fn a_reference_to_no_character_is_refused_with_what_is_wrong() {
    let in_text = failed("<testcase name=\"a\"><failure>&#0;</failure></testcase>")
        .expect_err("no character has the number 0");
    let in_message = failed("<testcase name=\"a\"><failure message=\"&#0;\"/></testcase>")
        .expect_err("no character has the number 0");

    assert_eq!(
        in_text,
        "the report holds the reference `&#0;`, which is no character: ill-formed XML: invalid character reference: 0x0 character is not permitted in XML"
    );
    assert_eq!(
        in_message,
        "the attribute `message` cannot be read: ill-formed XML: invalid character reference: 0x0 character is not permitted in XML"
    );
}
