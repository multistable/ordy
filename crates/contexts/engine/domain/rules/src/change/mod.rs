// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a head changes of a rule set's breaches against its base, counted before any breach is built (section 7 of `docs/spec/rules.md`).
//!
//! `whole.rs` holds [`Changes`]: each rule judged on the head and on each
//! graph of the base, its breaches counted new, owed and paid, and each
//! breach that is asked for built with its proof and its cause, as
//! `built.rs` builds it.
//! `tangled.rs` counts the breaches of an acyclic rule at the grain of
//! files by the components that its members share, in both readings, which
//! `groups.rs` finds, so that a cycle of many files costs its files and not
//! its pairs; `mutual.rs` those of every other acyclic rule, at the grain
//! of units or with a set to avoid, by the members that each member reaches
//! and is reached by on each reading, each member taken whole, which
//! `sides.rs` reads as `judge`'s `Acyclic` does, from the components of the
//! view joined at each member's files and split at the set to avoid, or
//! from one closure of it, held as the squares of bits of the crate's
//! `rows.rs`, and what its base pays in `paid.rs`, so that a tangle
//! of many members costs its members and not its pairs, but where two
//! graphs of the base name one member file apart, where the paid breaches
//! of every graph of the base are counted a pair at a time; `listed.rs`
//! counts those of a forbid by their identities and certainties, as the
//! judgment of a check finds them, each chain found only where it is
//! asked for.

mod aside;
mod built;
mod groups;
mod listed;
mod mutual;
mod paid;
mod sides;
mod tangled;
mod whole;

pub use aside::{Accept, Aside};
pub use built::Built;
pub use whole::{Changes, Handle, Split, Standing};
