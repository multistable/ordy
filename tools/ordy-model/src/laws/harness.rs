// SPDX-License-Identifier: MIT OR Apache-2.0
//! The harness: a property run over a range of seeds, held like a guard, so that no outcome but a law that held reads as a pass.

use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};

use super::random::Random;

/// The share of the cases that met a premise of a law which must be
/// telling, one in this many, or the run is thin and no pass.
pub const SHARE: u64 = 10;

/// What one case of a property gives when the law is not broken: whether
/// it met a premise of the law, and, apart from that, whether an answer
/// that broke the law would have been seen in it. A case can fail only
/// where it meets a premise, so a case that says it could fail and met none
/// is a miscount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Case {
    /// The case met a premise of the law.
    pub met: bool,
    /// An answer that broke the law would have been seen in the case.
    pub could_fail: bool,
}

impl Case {
    /// A case that met a premise of the law and could have failed.
    pub const TELLING: Self = Self {
        met: true,
        could_fail: true,
    };
    /// A case that met a premise of the law, but in which no wrong answer
    /// could have shown, as when the graph compared is the graph itself.
    pub const MET: Self = Self {
        met: true,
        could_fail: false,
    };
    /// A case that met no premise of the law, so it judged nothing.
    pub const VACUOUS: Self = Self {
        met: false,
        could_fail: false,
    };
}

/// What a run of a property over a range of seeds gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Every case held or was vacuous, one at least met a premise, and at
    /// least one in [`SHARE`] of those could have failed.
    Held {
        /// How many cases ran.
        cases: u64,
        /// How many of them met a premise of the law.
        met: u64,
        /// How many of those could have failed.
        telling: u64,
    },
    /// A case broke the law: the first such seed, and what it found.
    Broken {
        /// The seed of the case.
        seed: u64,
        /// What the case found, for a reader.
        found: String,
    },
    /// Every case held, but fewer than one in [`SHARE`] of those that met a
    /// premise could have failed: the run judged too little to pass.
    Thin {
        /// How many cases ran.
        cases: u64,
        /// How many of them met a premise of the law.
        met: u64,
        /// How many of those could have failed.
        telling: u64,
    },
    /// A case said that it could fail where it met no premise of the law: the
    /// law miscounts, a failed tool, never a pass.
    Miscounted {
        /// The seed of the case.
        seed: u64,
    },
    /// Every case ran and none met a premise of the law: nothing was judged.
    Vacuous {
        /// How many cases ran.
        cases: u64,
    },
    /// The range of seeds holds no seed, being empty or reversed: nothing ran.
    NoSeed {
        /// The first seed of the range.
        start: u64,
        /// The seed after the last.
        end: u64,
    },
    /// A case crashed, in the property or in the implementation it asks: a
    /// failed tool, never a pass.
    Crashed {
        /// The seed of the case.
        seed: u64,
        /// What the crash said, where it said a text.
        said: String,
    },
}

impl Outcome {
    /// Returns the exit of the outcome, in the repository's contract: `0`
    /// for a law that held, `1` for a law broken, `2` for a run that judged
    /// nothing or too little, miscounted, or crashed.
    #[must_use]
    pub const fn exit(&self) -> u8 {
        match self {
            Self::Held { .. } => 0,
            Self::Broken { .. } => 1,
            Self::Thin { .. }
            | Self::Miscounted { .. }
            | Self::Vacuous { .. }
            | Self::NoSeed { .. }
            | Self::Crashed { .. } => 2,
        }
    }

    /// Returns whether the outcome is a pass: a law that held, on enough
    /// cases that could have failed.
    #[must_use]
    pub const fn passes(&self) -> bool {
        self.exit() == 0
    }
}

/// Returns the outcome of `property` run once for each seed of `seeds`, each
/// case on its own [`Random`] of that seed, stopping at the first case that
/// breaks the law or crashes.
pub fn check(seeds: Range<u64>, property: impl Fn(&mut Random) -> Result<Case, String>) -> Outcome {
    if seeds.is_empty() {
        return Outcome::NoSeed {
            start: seeds.start,
            end: seeds.end,
        };
    }
    let (mut cases, mut met, mut telling) = (0, 0, 0);
    for seed in seeds {
        let mut random = Random::new(seed);
        cases += 1;
        match catch_unwind(AssertUnwindSafe(|| property(&mut random))) {
            Ok(Ok(case)) if case.could_fail && !case.met => return Outcome::Miscounted { seed },
            Ok(Ok(case)) => {
                met += u64::from(case.met);
                telling += u64::from(case.could_fail);
            }
            Ok(Err(found)) => return Outcome::Broken { seed, found },
            Err(payload) => {
                let said = payload
                    .downcast_ref::<&str>()
                    .map(|text| (*text).to_owned())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_default();
                return Outcome::Crashed { seed, said };
            }
        }
    }
    if met == 0 {
        Outcome::Vacuous { cases }
    } else if telling * SHARE < met {
        Outcome::Thin {
            cases,
            met,
            telling,
        }
    } else {
        Outcome::Held {
            cases,
            met,
            telling,
        }
    }
}
