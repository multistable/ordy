// SPDX-License-Identifier: MIT OR Apache-2.0
//! A caller's text quoted as the line writes it, wherever it is written outside the line.

use serde_json::Value;

use crate::{Outcome, Output, quoted};

/// A text is quoted as the line writes it: cut to 128 characters, JSON-quoted, each control character and each character that steers a terminal escaped, so that it stands on one line.
///
/// Scenario: a name that holds a line feed, a terminal's escape sequence and a mark that turns the text right to left is quoted, and so is a name of 300 characters; and the first is written in a line, as the value of a result.
///
/// Expected behavior:
/// - the first is quoted as the line writes it in the result, byte for byte, and holds no line feed, no escape character and no mark raw;
/// - read back as JSON, it is the name;
/// - the second is quoted as its first 128 characters and `…`.
#[test]
fn a_text_is_quoted_as_the_line_writes_it_on_one_line() {
    let name = "a\nb \u{1b}[31mRED\u{1b}[0m \u{202e}c";
    let outcome = Outcome::Result {
        args: serde_json::Map::new(),
        result: Value::String(name.to_owned()),
    };
    let line = Output::new("ordy x".to_owned(), outcome, Vec::new()).line();

    let (written, long) = (quoted(name), quoted(&"r".repeat(300)));

    let raw = ['\n', '\u{1b}', '\u{202e}'];
    assert!(line.contains(&format!(",\"result\":{written},")), "{line}");
    assert!(!written.contains(raw), "{written}");
    assert_eq!(
        serde_json::from_str::<String>(&written).ok().as_deref(),
        Some(name)
    );
    assert_eq!(long, format!("\"{}…\"", "r".repeat(128)));
}
