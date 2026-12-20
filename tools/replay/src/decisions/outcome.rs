// SPDX-License-Identifier: MIT OR Apache-2.0
//! The taxonomy of a comparison of decisions, a closed sum of three, with what each alternative holds, and why a comparison gives no outcome.

use formats::RecordingGiven;

use super::explained::Explanation;
use super::read::Change;

/// One thing that the records select beyond the oracle, with the explanation that covers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explained {
    /// The decision.
    pub change: Change,
    /// The test's path, or none where the records decide everything and the oracle narrows.
    pub test: Option<String>,
    /// The reason that the explanation gives.
    pub reason: String,
}

/// One difference between the two sides that no explanation covers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Difference {
    /// The oracle decides the change, and no record does.
    Missing(Change),
    /// The records read another change than the oracle: their `changed` is not the oracle's.
    Changed(Change),
    /// The oracle decides everything, and the records narrow.
    Narrowed(Change),
    /// The oracle's narrowed decision owes a test that the records' narrowed decision lacks.
    Lacks {
        /// The decision.
        change: Change,
        /// The test's path.
        test: String,
    },
    /// The records decide everything where the oracle narrows, and no explanation of the decision covers it.
    Everything(Change),
    /// The records' narrowed decision owes a test that the oracle's does not, and no explanation covers it.
    Extra {
        /// The decision.
        change: Change,
        /// The test's path.
        test: String,
    },
    /// An explanation covers nothing that the records select beyond the oracle.
    Unused(Explanation),
    /// An explanation names where the records say less than the oracle, which no explanation covers.
    Overreach(Explanation),
}

/// What the comparison of the records' decisions with the oracle's is: one of three.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The records decide what the oracle decides, at every decision compared.
    Equal,
    /// The records select what the oracle selects and more, and each extra is explained.
    ExplainedSuperset {
        /// Each extra, with its explanation.
        explained: Vec<Explained>,
    },
    /// Some difference is not explained: the records select less than the oracle, or more where no explanation covers it, or an explanation stands for nothing.
    Unexplained {
        /// Each difference that no explanation covers.
        differences: Vec<Difference>,
        /// Each extra that an explanation covers.
        explained: Vec<Explained>,
    },
}

impl Outcome {
    /// Returns the outcome's name, as the report spells it.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Equal => "equal",
            Self::ExplainedSuperset { .. } => "explained superset",
            Self::Unexplained { .. } => "unexplained",
        }
    }

    /// Returns the exit of the outcome: `0` for equal and for an explained superset, and `1` for unexplained.
    #[must_use]
    pub const fn exit(&self) -> u8 {
        match self {
            Self::Equal | Self::ExplainedSuperset { .. } => 0,
            Self::Unexplained { .. } => 1,
        }
    }
}

/// What the comparer judged, and how much it compared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    /// The outcome.
    pub outcome: Outcome,
    /// How many decisions of the oracle the records answer, each of which was compared.
    pub compared: usize,
    /// How many of them are equal.
    pub equal: usize,
    /// How many of them are explained supersets.
    pub supersets: usize,
    /// How many of them are unexplained.
    pub unexplained: usize,
    /// How many decisions the oracle alone makes: each is a difference.
    pub oracle_alone: usize,
    /// How many decisions the records alone make, which change no outcome.
    pub records_alone: usize,
    /// How many tests the oracle's narrowed decisions owe, at the decisions compared.
    pub tests: usize,
}

/// One decision whose two sides were given other recordings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recordings {
    /// The decision.
    pub change: Change,
    /// The recording that the oracle was given, or none.
    pub oracle: Option<RecordingGiven>,
    /// The recording that the records were given, or none.
    pub records: Option<RecordingGiven>,
}

/// Why a comparison of decisions gives no outcome: its exit is `2`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The oracle could not make these decisions, each with what it said, in the order of their changes.
    Unmade(Vec<(Change, String)>),
    /// The two sides were given other recordings at these decisions, in the order of their changes: they answer other questions.
    Recordings(Vec<Recordings>),
    /// A side decided the working tree over the commit at these decisions, in the order of their changes: the commit names no head that the other side read.
    Working(Vec<Change>),
    /// No decision of the oracle's is answered by a record, so nothing is compared.
    NothingCompared,
}

impl Failure {
    /// The exit of a comparison that gives no outcome.
    pub const EXIT: u8 = 2;
}
