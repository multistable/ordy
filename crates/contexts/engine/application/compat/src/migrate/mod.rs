// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract file migrated: each contract that the compatible reading judges written as native declarations over the repository's own paths, which keep its verdict, each ignored import as an exception or an accept beside its rule by its label, and each rule in the file of the folder that it speaks for.
//!
//! `migration.rs` holds what a migration gives and its two ways in;
//! `read.rs` reads the contracts as compat reads them, with the comments
//! above each section and each ignored import, and their labels;
//! `places.rs` names each module by the paths of its files, and gives the
//! folders that every rule judges, what compat's walk leaves out of them,
//! each folder's children and the units of a match, and, in
//! `places/standing.rs`, what the tree itself holds of an external
//! package's name; `drafts.rs` holds the drafts and runs a migration from
//! the file read to the documents written; `sets.rs` writes module expressions as sets and spells ids;
//! in `drafts/`, `pairs.rs` reads from two expressions' texts what they can
//! share, `forbids.rs`, `layered.rs` and `siblings.rs` draft each type's
//! rules, and `through.rs` finds the contracts that no rule says since a
//! basedir gave an import, or since what they forbid shares a folder with a
//! root package;
//! `asides.rs` drafts each ignored import's exceptions and accepts;
//! `homes.rs` places each rule and names each unit; `written.rs` writes
//! the drafts as documents, `tables.rs` their units and `document.rs` each
//! table at its line; `judged.rs` reads them back as a check reads them and
//! folds the native verdicts per contract; `both.rs` judges each rule on
//! what it names and on compat's walk, and leaves out what parts the two;
//! and `taken.rs` keeps the exceptions that mask something and writes the
//! accepts of what the debts hide, dropping what sets nothing aside.

mod asides;
mod both;
mod document;
mod drafts;
mod homes;
mod judged;
mod migration;
mod places;
mod read;
mod sets;
mod tables;
mod taken;
mod written;

#[cfg(test)]
mod tests;

pub(crate) use judged::set;
pub use judged::{Folded, folded};
pub use migration::{
    Cause, Ignores, Left, Migrated, Migration, State, Written, migrate, migrate_modules,
};
pub(crate) use sets::spelled;
