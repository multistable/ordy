// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's words that quote texts of the caller's or of a file's, as a refusal's detail carries them.

use crate::output::bound::{QUOTE, halved};

/// The program's words that quote texts of the caller's or of a file's, as a refusal's detail carries them: each text that they quote cut to its first [`QUOTE`] characters, and, where a line gives way, to half as many at each step, down to none, the words around them whole (8.3 and 8.7 of `docs/spec/output.md`).
///
/// # Examples
///
/// ```
/// use ordy_formats::Quoting;
///
/// let quoting = Quoting::new(|most| format!("`{}` is no group.", "g".repeat(60.min(most))));
/// assert_eq!(quoting.as_written(), format!("`{}` is no group.", "g".repeat(48)));
/// assert_eq!(Quoting::from("Write a group.").as_written(), "Write a group.");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quoting {
    /// The words as written at each step, from the first, where each text that they quote holds [`QUOTE`] characters, to the last that differs from the one before, which every later step keeps.
    steps: Vec<String>,
}

impl Quoting {
    /// Returns the words that `write` writes, given how many characters of each text that they quote to carry, and as it writes them at each fewer.
    #[must_use]
    pub fn new(write: impl Fn(usize) -> String) -> Self {
        let mut steps = Vec::new();
        for step in 0.. {
            let most = halved(QUOTE, step);
            steps.push(write(most));
            if most == 0 {
                break;
            }
        }
        while steps.len() > 1 && steps.last() == steps.get(steps.len() - 2) {
            steps.pop();
        }
        Self { steps }
    }

    /// Returns the words as the line writes them where nothing gives way.
    #[must_use]
    pub fn as_written(&self) -> &str {
        self.steps.first().map_or("", String::as_str)
    }

    /// Returns the words as written at `step`, where each text that they quote is halved that many times, and none is left once it is halved away.
    pub(crate) fn at(&self, step: u32) -> &str {
        let last = self.steps.len().saturating_sub(1);
        let at = usize::try_from(step).map_or(last, |step| step.min(last));
        self.steps.get(at).map_or("", String::as_str)
    }
}

impl From<&str> for Quoting {
    /// Returns words that quote nothing, written whole at every step.
    fn from(words: &str) -> Self {
        Self {
            steps: vec![words.to_owned()],
        }
    }
}

impl From<String> for Quoting {
    /// Returns words that quote nothing, written whole at every step.
    fn from(words: String) -> Self {
        Self { steps: vec![words] }
    }
}
