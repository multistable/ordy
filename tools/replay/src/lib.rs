// SPDX-License-Identifier: MIT OR Apache-2.0
//! The comparers that hold the engine's answers against recorded ones, the verdicts of import-linter first, and the runner of the specification's cases.
//!
//! Each side is read into one form, [`Answers`]: for each commit, each
//! rule's verdict, the fingerprints of its breaches and the proofs listed
//! for them, or that the side failed there. [`import_linter`] reads the oracle's verdicts,
//! [`compatible`] compat's own answers and folds the engine's records of a
//! migration's rules into the contracts that it wrote them for, and
//! [`records`] a file of records of `docs/spec/record.md`, the engine's,
//! each name read as the module it names under the codebase's roots; [`explained`] reads the
//! explanations that a person gives for what the engine says beyond the
//! oracle. [`compare`](mod@compare) judges the two sides over the oracle's
//! commits, as section 8 of the page states, and its [`Outcome`] is one of
//! three: equal, an explained superset, or unexplained; a superset is the
//! engine saying more, never less. [`decisions`] holds the decisions of
//! changes against an oracle's in the same three outcomes, as section 10
//! of the page states. [`command`] reads the command line,
//! the files and the comparison into what the program prints and its exit.
//!
//! | Exit | Meaning |
//! |---|---|
//! | `0` | equal, or an explained superset; and the usage, for `--help` or `-h` |
//! | `1` | unexplained: each difference on standard output, one a line |
//! | `2` | the comparer failed: a file it cannot read or that is not whole, a side that failed at any commit or decision, a side that answers no commit or decision, or decisions given other recordings; one line on standard error |
//!
//! [`cases`] reads a case of the specification, `docs/spec/cases/`, into
//! its two layers, which the integration tests judge on the reference model
//! and hand through bash and zsh to the stand-in program `words`.

pub mod answers;
pub mod cases;
pub mod command;
pub mod compare;
pub mod compatible;
pub mod decisions;
pub mod explained;
pub mod import_linter;
pub mod records;

#[cfg(test)]
mod written;

pub use answers::{Answer, Answers, Commit, Judged, Proof, Unread, under};
pub use compare::{Comparison, Difference, Explained, Failure, Outcome, compare};
