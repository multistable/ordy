// SPDX-License-Identifier: MIT OR Apache-2.0
//! What runs the pieces of a check that depend on none of each other: each contract read into rules, and each contract's pairs, chains and nominated imports found from its rules' judgments.

/// Runs pieces of work that depend on none of each other, each once, on
/// whatever thread it chooses, and gives what each gave at its place, so
/// that no answer depends on which ran first.
pub trait Spread: Sync {
    /// Returns what `one` gives of each of `items`, in their order.
    fn each<T: Sync, U: Send>(&self, items: &[T], one: &(dyn Fn(&T) -> U + Sync)) -> Vec<U>;
}

/// Runs each piece in turn, on the thread that asks.
///
/// # Examples
///
/// ```
/// use ordy_compat::{InTurn, Spread};
///
/// assert_eq!(InTurn.each(&[1, 2, 3], &|number| number * 2), [2, 4, 6]);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InTurn;

impl Spread for InTurn {
    fn each<T: Sync, U: Send>(&self, items: &[T], one: &(dyn Fn(&T) -> U + Sync)) -> Vec<U> {
        items.iter().map(one).collect()
    }
}
