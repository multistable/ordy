// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of a text that the caller gave an output carries, how much of one that the program's words quote, and how many bytes a refusal's line holds.

/// How many characters of a text that the caller gave an output carries, at most.
pub const ECHO: usize = 128;

/// How many characters of a text that the program's words quote they carry, at most.
pub const QUOTE: usize = 48;

/// How many bytes a refusal's line holds at most, its line feed among them, each counted as the line writes it, a `\u` escape being six bytes.
pub const LINE: usize = 4_096;

/// Returns `text` as an output carries it: whole when it holds at most [`ECHO`] characters, and else its first [`ECHO`] characters followed by `…`.
///
/// # Examples
///
/// ```
/// assert_eq!(ordy_formats::echo("src"), "src");
/// assert_eq!(ordy_formats::echo(&"a".repeat(130)), format!("{}…", "a".repeat(128)));
/// ```
#[must_use]
pub fn echo(text: &str) -> String {
    cut(text, ECHO)
}

/// Returns `text` whole when it holds at most `most` characters, and else its first `most` characters followed by `…`.
#[must_use]
pub fn cut(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        text.to_owned()
    } else {
        let mut cut: String = text.chars().take(most).collect();
        cut.push('…');
        cut
    }
}

/// Returns how many characters are left of `most` once it is halved `step` times: `most` at the step 0, and none once every one is halved away.
pub(crate) const fn halved(most: usize, step: u32) -> usize {
    match most.checked_shr(step) {
        Some(left) => left,
        None => 0,
    }
}
