// SPDX-License-Identifier: MIT OR Apache-2.0
//! The taxonomy of a comparison, a closed sum of three, with what each alternative holds, and why a comparison gives no outcome.

use formats::Verdict;

use crate::explained::Explanation;

/// One thing that the engine says beyond the oracle, with the explanation that covers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explained {
    /// The commit.
    pub commit: String,
    /// The rule's id.
    pub rule: String,
    /// The breach's fingerprint, or none, for the rule as a whole.
    pub fingerprint: Option<Vec<String>>,
    /// The reason that the explanation gives.
    pub reason: String,
}

/// One difference between the two sides that no explanation covers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Difference {
    /// The oracle answers for a commit, and the engine does not: no explanation covers it.
    MissingCommit {
        /// The commit.
        commit: String,
    },
    /// The oracle answers for a rule at a commit, and the engine does not.
    MissingRule {
        /// The commit.
        commit: String,
        /// The rule's id.
        rule: String,
    },
    /// The engine answers for a rule at a commit, and the oracle does not.
    ExtraRule {
        /// The commit.
        commit: String,
        /// The rule's id.
        rule: String,
    },
    /// One side judged the rule and the other did not.
    NotJudged {
        /// The commit.
        commit: String,
        /// The rule's id.
        rule: String,
        /// The oracle's verdict.
        oracle: Verdict,
        /// The engine's verdict.
        engine: Verdict,
    },
    /// The oracle finds a breach that the engine does not.
    MissingBreach {
        /// The commit.
        commit: String,
        /// The rule's id.
        rule: String,
        /// The breach's fingerprint.
        fingerprint: Vec<String>,
    },
    /// The oracle lists a direct import as a proof of a breach, and no finding of the engine's has that one import as its chain.
    MissingImport {
        /// The commit.
        commit: String,
        /// The rule's id.
        rule: String,
        /// The fingerprint of the breach that the import proves: the oracle's pair.
        pair: Vec<String>,
        /// The import: the module that it stands in, then the module that it names.
        import: Vec<String>,
    },
    /// A finding of the engine's carries hops that are no chain between its two names.
    BrokenChain {
        /// The commit.
        commit: String,
        /// The rule's id.
        rule: String,
        /// The finding's fingerprint.
        fingerprint: Vec<String>,
    },
    /// The shortest proof under a pair of the oracle's is not as long on both sides.
    Length {
        /// The commit.
        commit: String,
        /// The rule's id.
        rule: String,
        /// The oracle's pair.
        pair: Vec<String>,
        /// How many imports the shortest proof that the oracle lists for the pair holds.
        oracle: usize,
        /// How many hops the shortest valid chain of a finding under the pair holds, or none where no such finding carries one.
        engine: Option<usize>,
    },
    /// A finding of the engine's under a pair is proved by one import that the oracle does not list.
    ExtraImport {
        /// The commit.
        commit: String,
        /// The rule's id.
        rule: String,
        /// The finding's fingerprint.
        fingerprint: Vec<String>,
        /// The import: the module that it stands in, then the module that it names.
        import: Vec<String>,
    },
    /// The engine finds a breach that the oracle does not.
    ExtraBreach {
        /// The commit.
        commit: String,
        /// The rule's id.
        rule: String,
        /// The breach's fingerprint.
        fingerprint: Vec<String>,
    },
    /// The verdicts differ, and no breach that the engine adds accounts for it.
    Verdict {
        /// The commit.
        commit: String,
        /// The rule's id.
        rule: String,
        /// The oracle's verdict.
        oracle: Verdict,
        /// The engine's verdict.
        engine: Verdict,
    },
    /// An explanation covers nothing that the engine finds beyond the oracle.
    Unused(Explanation),
    /// An explanation names a place where the engine says less than the oracle, or a rule that a side did not judge, which no explanation covers.
    Overreach(Explanation),
}

/// What the comparison of the engine's answers with the oracle's is: one of three.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The engine answers what the oracle answers, at every commit compared.
    Equal,
    /// The engine's answers hold the oracle's and more, and each extra is explained: the engine says more, never less.
    ExplainedSuperset {
        /// Each extra, with its explanation.
        explained: Vec<Explained>,
    },
    /// Some difference is not explained: the engine lacks something of the oracle's, or adds something that no explanation covers.
    Unexplained {
        /// Each difference that no explanation covers.
        differences: Vec<Difference>,
        /// Each extra that an explanation covers.
        explained: Vec<Explained>,
    },
}

impl Outcome {
    /// Returns the outcome made unexplained, keeping what it explained, for a difference that is told beside it: equal or an explained superset becomes unexplained, with no difference of its own.
    #[must_use]
    pub fn unexplained(self) -> Self {
        match self {
            Self::Equal => Self::Unexplained {
                differences: Vec::new(),
                explained: Vec::new(),
            },
            Self::ExplainedSuperset { explained } => Self::Unexplained {
                differences: Vec::new(),
                explained,
            },
            unexplained @ Self::Unexplained { .. } => unexplained,
        }
    }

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
    /// How many commits of the oracle the engine answers for, each of which was compared.
    pub commits: usize,
    /// How many rules were compared, counted once at each commit.
    pub rules: usize,
    /// How many breaches the oracle finds at the commits compared, each rule's counted at each commit.
    pub breaches: usize,
    /// How many findings the engine holds at the commits compared, each rule's counted at each commit, and those that name one pair of modules once.
    pub findings: usize,
    /// How many commits the oracle alone answers for: each is a difference.
    pub oracle_alone: usize,
    /// How many commits the engine alone answers for, which change no outcome.
    pub engine_alone: usize,
}

/// The side of a comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The recorded answers that the engine is held against.
    Oracle,
    /// The engine's answers.
    Engine,
}

/// Why the comparer gives no outcome: its exit is `2`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The oracle gives no rule a verdict at a commit that both sides answer, so nothing is compared.
    NothingCompared,
    /// Two explanations explain one pair of a rule, each in one order, at a commit where the oracle says that the rule is acyclic: one breach explained twice.
    ExplainedTwice {
        /// The commit.
        commit: String,
        /// The second of the two explanations.
        given: Explanation,
    },
    /// A side failed at a commit, or on a rule of it, whether or not the other side answers that commit, or the engine gives one breach twice, or names a member by a unit's name where the oracle lists direct imports: each failure, the oracle's commits first, each side in the order of its commits.
    Failed(Vec<Failed>),
}

/// One failure of a side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failed {
    /// The side that failed.
    pub side: Side,
    /// The commit.
    pub commit: String,
    /// The rule's id, when the side failed on one rule.
    pub rule: Option<String>,
    /// What the side said.
    pub said: String,
}

impl Failure {
    /// The exit of a comparison that gives no outcome.
    pub const EXIT: u8 = 2;
}
