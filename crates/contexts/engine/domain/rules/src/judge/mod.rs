// SPDX-License-Identifier: MIT OR Apache-2.0
//! The evaluator: a rule set judged on one graph, each set asked once and one closure for each view, the strict reading first and the lenient one only for the rules that it finds broken (sections 1 to 6 of `docs/spec/rules.md`).
//!
//! `asked.rs` asks each set once; `plan.rs` reads what each rule asks
//! and groups the rules by their view; `reaching.rs` judges a group of
//! forbids and acyclic rules on one closure of their view, and proves
//! each breach by its chain; `cycles.rs` judges its acyclic rules from the
//! view's components instead, each member taken whole, and proves each
//! breach by its routes; `naming.rs` judges
//! a forbid with `direct = true` by the edges into its second set; `alone.rs` judges a
//! forbid with a set to avoid, and a rule with a cut, on its own view;
//! `chained.rs` finds the chain from one member to each of many;
//! `counted.rs` judges a rule set as a check counts it, the breaches of
//! its forbids on reaching from one closure of each view on the nodes of
//! their second sets, which `columns.rs` reads, each chain found only
//! where it is asked for;
//! `units.rs` asks the
//! unit graph where its cost bound says that it pays; `steps.rs` finds
//! which of an exception's imports are breaches or steps of one, by the
//! walks of `steps/walks.rs` and, of an acyclic rule, `steps/cycles.rs`,
//! and `steps/straight.rs` the imports that are alone a route of a
//! forbid's breach on a head, which a comparison makes new where the base
//! holds none; `reading.rs` holds the two readings, and `whole.rs` judges
//! a rule set with them.

mod alone;
mod asked;
mod chained;
mod columns;
mod counted;
mod cycles;
mod naming;
mod plan;
mod reaching;
mod reading;
mod steps;
mod units;
mod whole;

#[cfg(test)]
mod tests;

pub(crate) use asked::{Asked, Held};
pub use asked::{universe_files, universe_set};
pub(crate) use columns::WORD;
pub(crate) use counted::{Counted, Tally, tallied};
pub(crate) use cycles::{Acyclic, cycle};
pub(crate) use reading::Reading;
pub(crate) use steps::straight::Straight;
pub use steps::{Imports, Stepping, steps};
pub use units::{OnUnits, on_units};
pub use whole::{judge, judge_all, judge_all_without};
