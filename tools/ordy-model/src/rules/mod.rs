// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules of `docs/spec/rules.md`: the three forms, their breaches and proofs, the sign of each rule, the three verdicts, the unit graph, two graphs compared with what is paid and the cause of each new breach, and what of a declaration matches nothing.
//!
//! `rule.rs` holds a [`Rule`]; `universe.rs` its [`Universe`], and the
//! [`Plain`] selector that names one; `cut.rs` the edges that a rule judged
//! with a [`Cut`] does not follow; `breach.rs` a [`Breach`] with its
//! [`Identity`] and [`Proof`]; `route.rs` the [`Route`] of an acyclic rule's
//! breach; `read.rs` what one reading of a graph finds;
//! `sign.rs` the sign of a rule; `verdict.rs` the two readings and the
//! [`Judgment`]; `units.rs` what the unit graph shows; `compare/` a head's
//! breaches against a base's, what of the base is paid, the external
//! packages of the two paired, their files paired by their paths and across
//! the [`Moves`] of a change, and the cause of a new breach; `declared.rs`
//! what of a rule's declaration
//! matches nothing on a head, [`Unmatched`]; `fault.rs`, for the tests alone, the faults
//! that the model can be made to carry.

mod breach;
mod compare;
mod cut;
mod declared;
#[cfg(test)]
pub(crate) mod fault;
mod read;
mod refused;
mod route;
mod rule;
mod sign;
mod units;
mod universe;
mod verdict;

#[cfg(test)]
mod tests;

pub use breach::{Breach, Identity, Member, Proof};
pub use compare::{
    Compared, Moved, Moves, Paired, State, Stated, Step, added, cause, compare, compared, is_paid,
    joined, moved, named, paired, state, steps, straight,
};
pub use cut::Cut;
pub use declared::{Declared, Unmatched, declared};
pub use read::{read, read_without};
pub use refused::Misplaced;
pub use route::Route;
pub use rule::{Forbids, Form, Grain, Grant, Rule, Side, Subject};
pub use sign::{Holds, Sign, holds};
pub use units::{OnUnits, on_units};
pub use universe::{Plain, Universe};
pub use verdict::{Judgment, Verdict, judge, judge_without, judgment, lenient, strict};
