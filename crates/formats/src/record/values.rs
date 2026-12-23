// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sets of values that a record gives a field: a rule's mode and verdict, a finding's state, and an edge.

/// What a rule does with its breaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mode {
    /// The rule records its breaches, and refuses nothing.
    Report,
    /// The rule records its breaches, and refuses the change where 5.1 of `docs/spec/check.md` says: a new possible breach refuses nothing.
    Hold,
}

impl Mode {
    /// Every mode, in the order of the page.
    pub const ALL: [Self; 2] = [Self::Report, Self::Hold];

    /// Returns the mode's name, as a record spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Report => "report",
            Self::Hold => "hold",
        }
    }

    /// Returns the mode that `name` spells, or `None` for a name that is no mode.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.name() == name)
    }
}

/// Whether a rule held: one of its three verdicts, or that the run could not judge it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Verdict {
    /// No reading of the graph finds a breach.
    Kept,
    /// The strict reading finds a breach, and the lenient one none.
    PossiblyBroken,
    /// The lenient reading finds a breach.
    Broken,
    /// The run could not judge the rule.
    NotJudged,
}

impl Verdict {
    /// Every verdict, in the order of the page.
    pub const ALL: [Self; 4] = [
        Self::Kept,
        Self::PossiblyBroken,
        Self::Broken,
        Self::NotJudged,
    ];

    /// Returns the verdict's name, as a record spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Kept => "kept",
            Self::PossiblyBroken => "possibly_broken",
            Self::Broken => "broken",
            Self::NotJudged => "not_judged",
        }
    }

    /// Returns the verdict that `name` spells, or `None` for a name that is no verdict.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|verdict| verdict.name() == name)
    }
}

/// Where a breach stands against the base.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum State {
    /// The base has no breach of its identity.
    New,
    /// The base has a breach of its identity.
    Owed,
    /// A declaration takes it on, with a reason, to be cleared later.
    Accepted,
    /// A declaration says that its route is the architecture.
    Design,
}

impl State {
    /// Every state, in the order of the page.
    pub const ALL: [Self; 4] = [Self::New, Self::Owed, Self::Accepted, Self::Design];

    /// Returns the state's name, as a record spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Owed => "owed",
            Self::Accepted => "accepted",
            Self::Design => "design",
        }
    }

    /// Returns the state that `name` spells, or `None` for a name that is no state.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.name() == name)
    }
}

/// What a rule change says that a change did to a place of the base's rule
/// files: a closed set, which claims no direction (2.5 of
/// `docs/spec/record.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Altered {
    /// The base declares a rule, a `[[units]]` or a template, and the head
    /// does not.
    Removed,
    /// The head declines a default rule that the base does not.
    Declined,
    /// Both declare it, and a key of it holds another value on the head.
    Changed,
    /// The head holds a grant, an exception or an accept that the base
    /// lacks.
    Added,
}

impl Altered {
    /// Every word, in the order of the page, which a list keeps.
    pub const ALL: [Self; 4] = [Self::Removed, Self::Declined, Self::Changed, Self::Added];

    /// Returns the word, as a record spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Removed => "removed",
            Self::Changed => "changed",
            Self::Declined => "declined",
            Self::Added => "added",
        }
    }

    /// Returns the word that `name` spells, or `None` for a name that is
    /// none.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|word| word.name() == name)
    }
}

/// Whether an edge of a chain is surely there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Edge {
    /// The edge is surely there.
    Certain,
    /// The edge may be there.
    Possible,
}

impl Edge {
    /// Both kinds of edge, in the order of the page.
    pub const ALL: [Self; 2] = [Self::Certain, Self::Possible];

    /// Returns the kind's name, as a record spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Certain => "certain",
            Self::Possible => "possible",
        }
    }

    /// Returns the kind that `name` spells, or `None` for a name that is no kind of edge.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|edge| edge.name() == name)
    }
}

/// When the target of an edge of a chain loads, by its hop word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HopWord {
    /// At import.
    AtImport,
    /// Later.
    Later,
    /// For types only.
    ForTypes,
}

impl HopWord {
    /// The three hop words, in the order of the page.
    pub const ALL: [Self; 3] = [Self::AtImport, Self::Later, Self::ForTypes];

    /// Returns the hop word as an answer spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::AtImport => "at import",
            Self::Later => "later",
            Self::ForTypes => "for types only",
        }
    }

    /// Returns the hop word that `name` spells, or `None` for a name that is no hop word.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|word| word.name() == name)
    }
}
