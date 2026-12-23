// SPDX-License-Identifier: MIT OR Apache-2.0
//! The process: what the built program writes to each stream, and the status it exits with.
//!
//! The program runs with no variable but those a test sets, so that the
//! caller's own `ORDY_OUTPUT` never reaches it. What a leaf answers is
//! held by the command tree's own tests; these hold the process alone.

use std::process::{Command, Output, Stdio};

/// Runs the built program with `words`, and with `variables` as its whole environment.
fn ordy(words: &[&str], variables: &[(&str, &str)]) -> std::io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_ordy"))
        .args(words)
        .env_clear()
        .envs(variables.iter().copied())
        .stdin(Stdio::null())
        .output()
}

/// The program prints its one line on standard output, nothing on standard error, and exits with the line's class.
///
/// Scenario: the program runs with no word, with `describe`, with `describe nope` and with `nope`, each with no variable set.
///
/// Expected behavior:
/// - standard output holds exactly one line feed, its last byte, and standard error is empty;
/// - the line is read as an output of version 1, and its exit class is the status of the process;
/// - the statuses are `0`, `0`, `3` and `2`.
#[test]
fn the_program_prints_its_one_line_and_exits_with_the_line_s_class() {
    let lines: [&[&str]; 4] = [&[], &["describe"], &["describe", "nope"], &["nope"]];
    let mut statuses = Vec::new();

    for words in lines {
        let printed = ordy(words, &[]).unwrap();
        let stdout = String::from_utf8(printed.stdout).unwrap();

        assert_eq!(stdout.find('\n'), Some(stdout.len() - 1), "{words:?}");
        assert_eq!(String::from_utf8_lossy(&printed.stderr), "", "{words:?}");
        let output = formats::Output::read(&stdout).unwrap();
        let status = printed.status.code();
        assert_eq!(status, Some(i32::from(output.exit_class().number())));
        statuses.push(status);
    }

    assert_eq!(statuses, [Some(0), Some(0), Some(3), Some(2)]);
}

/// With `--human` a result is rendered on standard output and a refusal on standard error, and the status stays the line's.
///
/// Scenario: the program runs with `describe --human` and with `describe nope --human`.
///
/// Expected behavior:
/// - the result's rendering is on standard output, and standard error is empty, with status `0`;
/// - the refusal's rendering is on standard error, and standard output is empty, with status `3`;
/// - the result's rendering opens with the format's version and `ok`, the refusal's with what happened, and neither is a JSON line.
#[test]
fn with_human_a_result_is_rendered_on_standard_output_and_a_refusal_on_standard_error() {
    let result = ordy(&["describe", "--human"], &[]).unwrap();
    let refusal = ordy(&["describe", "nope", "--human"], &[]).unwrap();

    assert!(result.stdout.starts_with(b"format_version: 1\nok: true\n"));
    assert_eq!(String::from_utf8_lossy(&result.stderr), "");
    assert_eq!(result.status.code(), Some(0));
    assert!(refusal.stderr.starts_with(b"refused: No leaf of the tree "));
    assert_eq!(String::from_utf8_lossy(&refusal.stdout), "");
    assert_eq!(refusal.status.code(), Some(3));
}

/// The variable `ORDY_OUTPUT` asks for the rendering, and a value that is not understood is refused.
///
/// Scenario: the program runs with `describe` under `ORDY_OUTPUT=human`, under `ORDY_OUTPUT=json`, and under `ORDY_OUTPUT=loud`.
///
/// Expected behavior:
/// - under `human` the rendering is printed, and under `json` the line, each with status `0`;
/// - under `loud` the line is the refusal `invalid_setting`, with status `2`.
#[test]
fn the_variable_asks_for_the_rendering_and_a_value_not_understood_is_refused() {
    let human = ordy(&["describe"], &[("ORDY_OUTPUT", "human")]).unwrap();
    let json = ordy(&["describe"], &[("ORDY_OUTPUT", "json")]).unwrap();
    let loud = ordy(&["describe"], &[("ORDY_OUTPUT", "loud")]).unwrap();

    assert!(human.stdout.starts_with(b"format_version: 1\nok: true\n"));
    assert!(
        json.stdout
            .starts_with(br#"{"format_version":1,"ok":true,"#)
    );
    assert_eq!(
        (human.status.code(), json.status.code()),
        (Some(0), Some(0))
    );
    let line = String::from_utf8(loud.stdout).unwrap();
    assert!(line.contains(r#""reason":"invalid_setting""#), "{line}");
    assert_eq!(loud.status.code(), Some(2));
}

/// The program exits `1`, with one note on standard error, when it cannot write its output.
///
/// Scenario: the program runs with `describe`, its standard output a pipe whose reading end is already closed.
///
/// Expected behavior:
/// - the status is `1`, though the line's own class is `0`;
/// - standard error holds one line, a note that names the program and says that the output could not be written.
#[test]
fn the_program_exits_1_with_one_note_when_it_cannot_write_its_output() {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);

    let printed = Command::new(env!("CARGO_BIN_EXE_ordy"))
        .arg("describe")
        .env_clear()
        .stdin(Stdio::null())
        .stdout(writer)
        .stderr(Stdio::piped())
        .output()
        .unwrap();

    let note = String::from_utf8(printed.stderr).unwrap();
    assert_eq!(printed.status.code(), Some(1));
    assert!(
        note.starts_with("note: `ordy` could not write its output: "),
        "{note}"
    );
    assert_eq!(note.matches('\n').count(), 1);
}

/// A standard output that was closed, or that cannot be written to, when the program started is not detected.
///
/// Scenario: a shell closes its standard output and then runs the program with `describe` in its own place; then a shell opens its standard output for reading alone, and does the same.
///
/// Expected behavior:
/// - in each case the program writes nothing, to either stream;
/// - in each case the status is `0`, the line's own class, and not the `1` of a write that the system refuses.
#[cfg(unix)]
#[test]
fn a_standard_output_closed_or_not_writable_when_the_program_started_is_not_detected() {
    for redirected in [
        r#"exec "$0" describe >&-"#,
        r#"exec "$0" describe 1</dev/null"#,
    ] {
        let printed = Command::new("/bin/sh")
            .args(["-c", redirected])
            .arg(env!("CARGO_BIN_EXE_ordy"))
            .env_clear()
            .stdin(Stdio::null())
            .output()
            .unwrap();

        assert_eq!(String::from_utf8_lossy(&printed.stdout), "", "{redirected}");
        assert_eq!(String::from_utf8_lossy(&printed.stderr), "", "{redirected}");
        assert_eq!(printed.status.code(), Some(0), "{redirected}");
    }
}

/// With `--version` the program prints the version that its manifest states, as its one line.
///
/// Scenario: the program runs with `--version`, with no variable set. The version expected is the one that cargo reads from this crate's manifest when it builds this test; a version written out in `main.rs` that equals today's passes here, and fails from the release that raises the manifest's.
///
/// Expected behavior:
/// - standard output is the one line of the program's version, whose `version` is the one that cargo reads from the manifest of this crate, the program's;
/// - standard error is empty, and the status is `0`.
#[test]
fn with_version_the_program_prints_the_version_that_its_manifest_states() {
    let printed = ordy(&["--version"], &[]).unwrap();

    assert_eq!(
        String::from_utf8_lossy(&printed.stdout),
        format!(
            "{{\"format_version\":1,\"ok\":true,\"command\":\"ordy\",\"args\":{{}},\"result\":{{\"version\":\"{}\"}},\"next_actions\":[{{\"command\":\"ordy describe\",\"description\":\"List every leaf of the tree, and the options that every command takes.\"}}]}}\n",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert_eq!(String::from_utf8_lossy(&printed.stderr), "");
    assert_eq!(printed.status.code(), Some(0));
}

/// A value of the variable that is not text reaches the program as its bytes, and is refused with them written.
///
/// Scenario: the program is run with `describe` alone and `ORDY_OUTPUT` set to the bytes of `lo`, then `0xff`, then `ud`.
///
/// Expected behavior:
/// - it exits `2` and prints one line, the refusal `invalid_setting`;
/// - the line's `details.value` is `lo\xffud`, its byte that is no UTF-8 written as `\x` and two hexadecimal digits.
#[cfg(unix)]
#[test]
fn a_value_of_the_variable_that_is_not_text_reaches_the_program_as_its_bytes() {
    use std::os::unix::ffi::OsStrExt as _;

    let printed = Command::new(env!("CARGO_BIN_EXE_ordy"))
        .arg("describe")
        .env_clear()
        .env("ORDY_OUTPUT", std::ffi::OsStr::from_bytes(b"lo\xffud"))
        .stdin(Stdio::null())
        .output()
        .unwrap();

    let line = String::from_utf8(printed.stdout).unwrap();
    assert_eq!(printed.status.code(), Some(2));
    assert_eq!(line.find('\n'), Some(line.len() - 1), "{line}");
    let output = formats::Output::read(&line).unwrap();
    let formats::Outcome::Refusal { refusal, .. } = output.outcome() else {
        panic!("a value that is not text is refused: {line}");
    };
    assert_eq!(refusal.reason(), "invalid_setting");
    assert_eq!(refusal.details()["value"], "lo\\xffud");
}
