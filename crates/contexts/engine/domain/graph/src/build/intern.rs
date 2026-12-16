// SPDX-License-Identifier: MIT OR Apache-2.0
//! Keeps each text that a builder is given once, under a number.

use std::collections::HashMap;
use std::fmt;

/// The most texts that are kept: as many as there are numbers of 4 bytes
/// below the last one, which stands for "none" in a snapshot and so
/// numbers no text.
const MOST: usize = 0xFFFF_FFFF;

/// The texts given so far, each once, numbered in the order in which each
/// first arrived. The table is only ever looked up, never walked, so no
/// answer depends on its order.
#[derive(Clone)]
pub(super) struct Interner {
    /// The number of each text.
    numbers: HashMap<Box<str>, u32>,
    /// The texts, each at its number.
    texts: Vec<Box<str>>,
    /// The most texts that are kept.
    most: usize,
}

/// Prints the texts in the order in which each first arrived, and never
/// the table that numbers them, whose order differs from one interner to
/// the next.
impl fmt::Debug for Interner {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(&self.texts).finish()
    }
}

impl Default for Interner {
    fn default() -> Self {
        Self {
            numbers: HashMap::new(),
            texts: Vec::new(),
            most: MOST,
        }
    }
}

impl Interner {
    /// Returns an interner that keeps `most` texts at most, where the
    /// tests hold what a builder does at its last text.
    #[cfg(test)]
    pub(super) fn keeping(most: usize) -> Self {
        Self {
            most,
            ..Self::default()
        }
    }

    /// Returns the number of `text`, which it keeps from its first
    /// arrival; none where as many texts are kept already as an interner
    /// keeps.
    pub(super) fn number(&mut self, text: &str) -> Option<u32> {
        if let Some(number) = self.numbers.get(text) {
            return Some(*number);
        }
        if self.texts.len() >= self.most {
            return None;
        }
        let number = u32::try_from(self.texts.len()).ok()?;
        self.numbers.insert(text.into(), number);
        self.texts.push(text.into());
        Some(number)
    }

    /// Returns the number of `text`, where it is kept.
    pub(super) fn get(&self, text: &str) -> Option<u32> {
        self.numbers.get(text).copied()
    }

    /// Returns how many texts are kept.
    pub(super) const fn len(&self) -> usize {
        self.texts.len()
    }

    /// Returns the text at `number`; the empty text where none is kept
    /// there.
    pub(super) fn text(&self, number: u32) -> &str {
        usize::try_from(number)
            .ok()
            .and_then(|at| self.texts.get(at))
            .map_or("", |text| text)
    }

    /// Returns for each number its text's place among the texts in order,
    /// counting only the texts whose number `counted` admits; none for a
    /// number that it does not admit.
    pub(super) fn ranks(&self, counted: impl Fn(u32) -> bool) -> Vec<Option<u32>> {
        let mut order: Vec<u32> = (0..u32::try_from(self.texts.len()).unwrap_or(u32::MAX))
            .filter(|number| counted(*number))
            .collect();
        order.sort_unstable_by_key(|number| self.text(*number));
        let mut ranks = vec![None; self.texts.len()];
        for (rank, number) in order.into_iter().enumerate() {
            let slot = usize::try_from(number)
                .ok()
                .and_then(|at| ranks.get_mut(at));
            if let Some(slot) = slot {
                *slot = u32::try_from(rank).ok();
            }
        }
        ranks
    }
}
