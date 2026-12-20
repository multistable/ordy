// SPDX-License-Identifier: MIT OR Apache-2.0
//! The characters that a line never carries raw: each is written as an escape.

use std::fmt::Write as _;

use serde_json::Value;

use super::bound::echo;

/// Returns whether `character` is one that JSON lets stand raw in a string and the line escapes all the same: one that could end a line for some reader or steer a terminal.
const fn steers(character: char) -> bool {
    matches!(
        character,
        '\u{7f}'..='\u{9f}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{61c}'
            | '\u{200e}'
            | '\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
    )
}

/// Returns `text` with each character that `escaped` picks written as `\u` and four lower-case hexadecimal digits.
fn escaping(text: &str, escaped: impl Fn(char) -> bool) -> String {
    let mut written = String::with_capacity(text.len());
    for character in text.chars() {
        if escaped(character) {
            // A `String` takes every write, so this cannot fail.
            let _ = write!(written, "\\u{:04x}", u32::from(character));
        } else {
            written.push(character);
        }
    }
    written
}

/// Returns `line`, a JSON text, with each steering character written as its escape.
///
/// Such a character stands only inside a string of the JSON text, where the
/// escape spells the same character, so the value that a reader reads does
/// not change.
pub(crate) fn shield(line: &str) -> String {
    escaping(line, steers)
}

/// Returns `text` as the line writes a caller's text: cut as [`echo`] cuts it, quoted as JSON quotes a string, each control character escaped, and each character that the line escapes written as its escape, so that it stands on one line and steers no terminal wherever it is written.
///
/// # Examples
///
/// ```
/// assert_eq!(ordy_formats::quoted("a\nb\u{1b}[2J"), "\"a\\nb\\u001b[2J\"");
/// ```
#[must_use]
pub fn quoted(text: &str) -> String {
    shield(&Value::String(echo(text)).to_string())
}

/// Returns `text` as a rendering shows it: each control character, and each character that the line escapes, written as `\u` and four lower-case hexadecimal digits.
///
/// # Examples
///
/// ```
/// assert_eq!(ordy_formats::plain("a\u{1b}[2J\u{202e}b"), "a\\u001b[2J\\u202eb");
/// ```
#[must_use]
pub fn plain(text: &str) -> String {
    escaping(text, |character| {
        character.is_control() || steers(character)
    })
}
