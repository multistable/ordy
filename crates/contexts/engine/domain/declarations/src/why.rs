// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a configuration or a selector is refused, in words that quote its texts, written with each text quoted by as many characters as its writer asks.

use std::fmt::{self, Display, Formatter};

use crate::fault::{QUOTED, Reason, quoted, unwritten};

/// Why a configuration or a selector is refused: the program's words, whole, and the texts of the file's or of the caller's that they quote, each by as many of its first characters as its writer asks, [`QUOTED`] where it asks for no fewer (5.1 of `docs/spec/documents.md`).
///
/// # Examples
///
/// ```
/// use ordy_declarations::Why;
///
/// let why = Why::words("`impact.decline` holds `")
///     .quoting(&"g".repeat(60))
///     .then("`, which is no group.");
/// assert_eq!(why.written(2), "`impact.decline` holds `gg…`, which is no group.");
/// assert_eq!(why.to_string(), format!("`impact.decline` holds `{}…`, which is no group.", "g".repeat(48)));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Why(Vec<Piece>);

/// A piece of [`Why`]: words, a text that they quote, or the words of a selector's or of a fault's refusal, which quote their own texts.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    /// The program's words, written whole.
    Words(String),
    /// A text that the words quote, cut by its first characters.
    Quoted(String),
    /// Why a selector does not read, as [`unwritten`] writes it.
    Selector(graph::Reason),
    /// A fault of a configuration, as its words write it.
    Fault(Reason),
}

impl Why {
    /// Returns why in `words` alone, which quote nothing.
    #[must_use]
    pub fn words(words: impl Into<String>) -> Self {
        Self(vec![Piece::Words(words.into())])
    }

    /// Returns why a selector does not read, for `reason`.
    #[must_use]
    pub fn selector(reason: graph::Reason) -> Self {
        Self(vec![Piece::Selector(reason)])
    }

    /// Returns this why followed by `words`.
    #[must_use]
    pub fn then(self, words: &str) -> Self {
        self.and(Self::words(words))
    }

    /// Returns this why followed by `text`, which it quotes.
    #[must_use]
    pub fn quoting(self, text: &str) -> Self {
        self.and(Self(vec![Piece::Quoted(text.to_owned())]))
    }

    /// Returns this why followed by `then`, words that follow words joined into one piece, so that two whys that write the same words alike are equal.
    #[must_use]
    pub fn and(mut self, then: Self) -> Self {
        for piece in then.0 {
            match (self.0.last_mut(), piece) {
                (Some(Piece::Words(before)), Piece::Words(words)) => before.push_str(&words),
                (_, piece) => self.0.push(piece),
            }
        }
        self
    }

    /// Returns the words, each text that they quote by its first `most` characters, as [`quoted`] quotes it.
    #[must_use]
    pub fn written(&self, most: usize) -> String {
        self.0
            .iter()
            .map(|piece| match piece {
                Piece::Words(words) => words.clone(),
                Piece::Quoted(text) => quoted(text, most),
                Piece::Selector(reason) => unwritten(reason, most),
                Piece::Fault(reason) => format!("{reason:.most$}"),
            })
            .collect()
    }
}

impl From<Reason> for Why {
    /// Returns why in the words of the fault `reason`.
    fn from(reason: Reason) -> Self {
        Self(vec![Piece::Fault(reason)])
    }
}

impl From<String> for Why {
    /// Returns why in `words` alone, which quote nothing.
    fn from(words: String) -> Self {
        Self::words(words)
    }
}

impl From<&str> for Why {
    /// Returns why in `words` alone, which quote nothing.
    fn from(words: &str) -> Self {
        Self::words(words)
    }
}

/// Writes the words, each text that they quote by its first [`QUOTED`] characters.
impl Display for Why {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.written(QUOTED))
    }
}
