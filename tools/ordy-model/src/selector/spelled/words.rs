// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a text's words are: each with the byte at which it starts (8.19 and 8.21 of `docs/spec/selector.md`).

use super::refused::{Refused, Why};

/// A word of a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Word {
    /// A `(`.
    Open,
    /// A `)`.
    Close,
    /// A `,`.
    Comma,
    /// An `=`.
    Equals,
    /// What stands in double quotes.
    Quoted(String),
    /// What stands between two of the characters that end a word.
    Plain(String),
}

/// A word, and the byte at which it starts.
pub(super) type Placed = (usize, Word);

/// Returns whether `character` is a space, a tab or a line's end, which is
/// not read (8.21).
const fn blank(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\n' | '\r')
}

/// Returns whether `character` ends a word (8.19).
pub(super) const fn ends(character: char) -> bool {
    blank(character) || matches!(character, '(' | ')' | ',' | '=')
}

/// Returns the words of `text`, up to the first place where a double quote is
/// opened and never closed, and that place.
pub(super) fn words(text: &str) -> (Vec<Placed>, Option<Refused>) {
    let mut found = Vec::new();
    let mut rest = text.char_indices().peekable();
    while let Some((at, character)) = rest.next() {
        let word = match character {
            '(' => Word::Open,
            ')' => Word::Close,
            ',' => Word::Comma,
            '=' => Word::Equals,
            '"' => {
                let mut held = String::new();
                loop {
                    match rest.next() {
                        Some((_, '"')) => break,
                        Some((_, other)) => held.push(other),
                        None => return (found, Some(Why::NotUnquoted.at(at))),
                    }
                }
                Word::Quoted(held)
            }
            blank_one if blank(blank_one) => continue,
            first => {
                let mut held = String::from(first);
                while let Some((_, more)) = rest.next_if(|(_, next)| !ends(*next) && *next != '"') {
                    held.push(more);
                }
                Word::Plain(held)
            }
        };
        found.push((at, word));
    }
    (found, None)
}
