// SPDX-License-Identifier: MIT OR Apache-2.0
//! A configuration's declarations frozen to one flat contract file in import-linter's INI form, read on the head's graph for its module names: on what a migration writes, its inverse; on any other declarations, what has a flat form written and the rest listed, left out, widened or narrowed, each with why (`docs/spec/migrate.md`).

mod acyclic;
mod forbids;
mod freezing;
mod frozen;
mod groups;
mod ignores;
mod imports;
mod names;
mod roots;
mod sets;
mod settings;
#[cfg(test)]
mod tests;
mod units;
mod written;

pub use freezing::freeze;
pub use frozen::{Flat, Frozen, Listed, Listing};
