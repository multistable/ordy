// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract file migrated: each contract that the compatible reading judges written as native declarations over the repository's own paths, which keep its verdict, each ignored import as an exception or an accept beside its rule by its label, and each rule in the file of the folder that it speaks for.
//!
//! `migration.rs` holds what a migration gives and its two ways in;
//! `read.rs` reads the contracts as compat reads them, with the comments
//! above each section and each ignored import, and their labels;
//! `places.rs` names each module by the paths of its files and the
//! universe that compat's walk gives; `ids.rs` spells ids; `forbids.rs`,
//! `layered.rs` and `siblings.rs` draft each type's rules; `asides.rs`
//! drafts each ignored import's exceptions and accepts; `homes.rs` places
//! each rule (R17), `written.rs` writes the drafts as documents, and
//! `judged.rs` reads them back as a check reads them, drops what sets
//! nothing aside, and folds the native verdicts per contract.

mod asides;
mod drafts;
mod forbids;
mod homes;
mod judged;
mod layered;
mod migration;
mod places;
mod read;
mod sets;
mod siblings;
mod taken;
mod written;

#[cfg(test)]
mod tests;

pub use judged::{Folded, folded};
pub use migration::{
    Cause, Ignores, Left, Migrated, Migration, State, Written, migrate, migrate_modules,
};
