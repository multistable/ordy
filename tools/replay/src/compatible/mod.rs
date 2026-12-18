// SPDX-License-Identifier: MIT OR Apache-2.0
//! compat's own answers, the second oracle's, read into the comparer's one form, and the engine's records of a migration's rules folded into the contracts that the migration wrote them for.
//!
//! compat speaks of contracts, as import-linter does: here a contract is
//! read as a rule, its id as the rule's, and each pair as a breach's
//! fingerprint ([`read`]). A migration writes each contract as rules of
//! the engine's, and says which ([`translation`]); [`fold`] reads each
//! record of those rules back into one rule for each contract, so that
//! section 8 of `docs/spec/record.md` compares the two sides unchanged. A
//! contract about cycles is compared by its verdict alone, its pairs
//! counted on each side.

mod fold;
mod read;
mod translation;

pub(crate) use fold::NOT_EXHAUSTIVE;
pub use fold::{Counts, Cycles, Fault, Folded, Masks, Unmigrated, fold};
pub use read::{Oracle, read};
pub use translation::{Migration, Translation, translation};
