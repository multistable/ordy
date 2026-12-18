// SPDX-License-Identifier: MIT OR Apache-2.0
//! A selector: its text read and written in its canonical form, why a text writes none, the sets that selectors name, and its positions, each with the sign of its place.

mod among;
mod atoms;
mod canonical;
mod evaluate;
mod outline;
mod path;
mod positions;
mod read;
mod refusal;
mod selector;
mod set;
mod words;

#[cfg(test)]
mod tests;

pub use atoms::Atoms;
pub use evaluate::{Binding, Signs, Unbound};
pub use outline::Outline;
pub use positions::{Position, Sign};
pub use refusal::{Place, Reason, Refusal};
pub use selector::Selector;
pub use set::Set;
