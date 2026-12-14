// SPDX-License-Identifier: MIT OR Apache-2.0
//! Some of a graph's list, one bit a place.

use std::marker::PhantomData;

use crate::id::Id;

/// How many places one number holds.
const PLACES: usize = u64::BITS as usize;

/// Some of a graph's files, external packages or units: a bit for each place
/// of the list, so that a set's union, its intersection and its difference
/// are each one pass over numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row<I: Id> {
    /// The bits, the first place the lowest bit of the first number, and the
    /// last number not 0, so that two rows of the same places are equal.
    bits: Vec<u64>,
    /// The ids that the places are of.
    ids: PhantomData<fn() -> I>,
}

/// Returns the number that holds the place of `id`, and its bit there.
fn bit<I: Id>(id: I) -> (usize, u64) {
    let place = crate::snapshot::place(id.place());
    (place / PLACES, 1 << (place % PLACES))
}

impl<I: Id> Row<I> {
    /// Returns the row of no place.
    pub(crate) const fn none() -> Self {
        Self {
            bits: Vec::new(),
            ids: PhantomData,
        }
    }

    /// Puts `id` in the row, and returns whether it was not in it.
    pub(crate) fn insert(&mut self, id: I) -> bool {
        let (number, bit) = bit(id);
        if self.bits.len() <= number {
            self.bits.resize(number + 1, 0);
        }
        self.bits.get_mut(number).is_some_and(|held| {
            let new = *held & bit == 0;
            *held |= bit;
            new
        })
    }

    /// Returns whether `id` is in the row.
    pub(crate) fn contains(&self, id: I) -> bool {
        let (number, bit) = bit(id);
        self.bits.get(number).is_some_and(|held| held & bit != 0)
    }

    /// Returns the number of ids that the row holds, from its words alone.
    pub(crate) fn len(&self) -> usize {
        self.bits
            .iter()
            .map(|bits| bits.count_ones() as usize)
            .sum()
    }

    /// Returns the ids of the row, in their order: it passes over a word
    /// that holds none, and over each bit of a word that is not held, so
    /// that it costs the row's words and its ids.
    pub(crate) fn iter(&self) -> impl Iterator<Item = I> {
        (0_u32..)
            .zip(&self.bits)
            .filter(|(_, bits)| **bits != 0)
            .flat_map(|(number, &bits)| {
                std::iter::successors(Some(bits), |left| {
                    Some(left & (left - 1)).filter(|left| *left != 0)
                })
                .map(move |left| I::at(number * u64::BITS + left.trailing_zeros()))
            })
    }

    /// Returns what is in this row or in `other`.
    pub(crate) fn union(mut self, other: &Self) -> Self {
        if self.bits.len() < other.bits.len() {
            self.bits.resize(other.bits.len(), 0);
        }
        for (held, more) in self.bits.iter_mut().zip(&other.bits) {
            *held |= more;
        }
        self
    }

    /// Returns what is in this row and in `other`.
    pub(crate) fn intersection(mut self, other: &Self) -> Self {
        self.bits.truncate(other.bits.len());
        for (held, kept) in self.bits.iter_mut().zip(&other.bits) {
            *held &= kept;
        }
        self.trimmed()
    }

    /// Returns what is in this row and not in `other`.
    pub(crate) fn difference(mut self, other: &Self) -> Self {
        for (held, less) in self.bits.iter_mut().zip(&other.bits) {
            *held &= !less;
        }
        self.trimmed()
    }

    /// Returns the row with no number 0 at its end.
    fn trimmed(mut self) -> Self {
        while self.bits.last() == Some(&0) {
            self.bits.pop();
        }
        self
    }
}

impl<I: Id> FromIterator<I> for Row<I> {
    fn from_iter<T: IntoIterator<Item = I>>(ids: T) -> Self {
        let mut row = Self::none();
        for id in ids {
            row.insert(id);
        }
        row
    }
}

#[cfg(test)]
mod tests;
