// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a selector or a configuration is refused, as a face is handed it: run's own words, which keep apart each text that they quote.

use std::fmt::{self, Display, Formatter};

use declarations::Why;

/// Why a selector or a configuration is refused: the program's words, whole, and the caller's or the file's texts that they quote, each kept apart, so that a refusal's line that gives way cuts what they quote and keeps the words (8.7 of `docs/spec/output.md`).
///
/// # Examples
///
/// ```
/// use ordy_run::Because;
///
/// let because = Because::words("expected a table");
/// assert_eq!(because.to_string(), "expected a table");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Because(Why);

impl Because {
    /// Returns why in `words` alone, which quote nothing.
    #[must_use]
    pub fn words(words: impl Into<String>) -> Self {
        Self(Why::words(words))
    }

    /// Returns `why`, in the domain's words.
    pub(crate) fn of(why: impl Into<Why>) -> Self {
        Self(why.into())
    }

    /// Returns these words with each text that they quote cut to its first `most` characters.
    pub(crate) fn written(&self, most: usize) -> String {
        self.0.written(most)
    }
}

impl Display for Because {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}
