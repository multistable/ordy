// SPDX-License-Identifier: MIT OR Apache-2.0
//! What runs pieces of work that depend on none of each other: the threads that a caller gives, since nothing of the domain starts one, or none.

/// Runs pieces of work that depend on none of each other, each once, on
/// whatever thread it chooses, and gives what each gave at its place, so
/// that no answer depends on which ran first.
pub trait Spread: Sync {
    /// Returns how many pieces it runs at once: one where it runs them in
    /// turn.
    fn width(&self) -> usize;

    /// Returns what `one` gives of each of `items`, in their order.
    fn each<T: Sync, U: Send>(&self, items: &[T], one: &(dyn Fn(&T) -> U + Sync)) -> Vec<U>;
}

/// Runs each piece in turn, on the thread that asks.
///
/// # Examples
///
/// ```
/// use ordy_graph::{InTurn, Spread};
///
/// assert_eq!(InTurn.each(&[1, 2, 3], &|number| number * 2), [2, 4, 6]);
/// assert_eq!(InTurn.width(), 1);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InTurn;

impl Spread for InTurn {
    fn width(&self) -> usize {
        1
    }

    fn each<T: Sync, U: Send>(&self, items: &[T], one: &(dyn Fn(&T) -> U + Sync)) -> Vec<U> {
        items.iter().map(one).collect()
    }
}
