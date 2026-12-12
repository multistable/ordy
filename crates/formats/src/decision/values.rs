// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two closed sets of `by` words that a decision's record gives: why a change owes a test file, and on what ground a decision could not be narrowed.

/// Why a change owes a test file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TestedBy {
    /// The change touches the test file itself.
    Changed,
    /// The test file may reach a changed file.
    Reached,
    /// A recording says that the test read a changed path.
    Recorded,
    /// The recording given does not name the test file, so what it reads is
    /// not known.
    Unrecorded,
    /// A stage of policy added it.
    Stage,
}

impl TestedBy {
    /// Every word of why a change owes a test file, in the order of the page.
    pub const ALL: [Self; 5] = [
        Self::Changed,
        Self::Reached,
        Self::Recorded,
        Self::Unrecorded,
        Self::Stage,
    ];

    /// Returns the word, as a record spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Changed => "changed",
            Self::Reached => "reached",
            Self::Recorded => "recorded",
            Self::Unrecorded => "unrecorded",
            Self::Stage => "stage",
        }
    }

    /// Returns the word that `name` spells, or `None` for a name that is no such word.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|by| by.name() == name)
    }
}

/// Why a decision could not be narrowed, and owes every test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnnarrowedBy {
    /// A changed path that every test may depend on.
    Input,
    /// A changed file could not be read.
    Unparsed,
    /// A changed path that no edge, recording or stage explains.
    Unread,
    /// A recording says that every test read a changed path.
    Recorded,
    /// A stage of policy widened the decision to everything.
    Stage,
    /// The narrowed decision would pass the ceiling, the share of tests that policy allows.
    Ceiling,
    /// No fresh recording was given.
    Unrecorded,
    /// The caller asked for everything.
    Asked,
}

impl UnnarrowedBy {
    /// Every word of a ground on which a decision could not be narrowed, in the order of the page.
    pub const ALL: [Self; 8] = [
        Self::Input,
        Self::Unparsed,
        Self::Unread,
        Self::Recorded,
        Self::Stage,
        Self::Ceiling,
        Self::Unrecorded,
        Self::Asked,
    ];

    /// Returns the word, as a record spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Unparsed => "unparsed",
            Self::Unread => "unread",
            Self::Recorded => "recorded",
            Self::Stage => "stage",
            Self::Ceiling => "ceiling",
            Self::Unrecorded => "unrecorded",
            Self::Asked => "asked",
        }
    }

    /// Returns the word that `name` spells, or `None` for a name that is no such word.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|by| by.name() == name)
    }
}
