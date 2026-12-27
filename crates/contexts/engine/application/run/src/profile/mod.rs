// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile in the engine's own words: how many files of each kind a graph holds, its roots, what its statements name outside it, its cycles at import, and what was not read whole.
//!
//! `cycle.rs` holds one cycle; `found.rs` the roots, the projects
//! passed over and each project with its own roots, and what the
//! statements name outside the graph; and
//! `answer.rs` the profile with the revision that it was read from, its
//! digest, its counts of files, what was not read whole and the calls whose
//! names it did not work out, and how a profile counts.
//! Each holds its own order, so that no profile depends on the order that
//! it was made in.

mod answer;
mod cycle;
mod found;

#[cfg(test)]
mod tests;

pub(crate) use answer::counted;
pub use answer::{Assumed, Files, LeftOut, NotThrough, Profile, Unread, UnresolvedCall};
pub use cycle::Cycle;
pub use found::{Dropped, Imports, Package, Passed, Project, Root, Roots, Source, Why};
