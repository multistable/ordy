// SPDX-License-Identifier: MIT OR Apache-2.0
//! A square of bits over the names of a rule's members, for each name a set of names, joined a word at a time.

/// How many bits a word holds.
const WORD: usize = u64::BITS as usize;

/// A square of bits over the names of a rule's members: for each name, a
/// set of names.
#[derive(Clone, Debug)]
pub(super) struct Rows {
    /// How many names there are.
    pub(super) names: usize,
    /// How many words a row takes.
    words: usize,
    /// The rows, `words` words each, by the place of their name.
    bits: Vec<u64>,
}

impl Rows {
    /// Returns the rows of `names` names, each empty.
    pub(super) fn new(names: usize) -> Self {
        let words = names.div_ceil(WORD);
        Self {
            names,
            words,
            bits: vec![0; names.saturating_mul(words)],
        }
    }

    /// Returns the row of the name at `at`.
    pub(super) fn row(&self, at: usize) -> &[u64] {
        let start = at.saturating_mul(self.words);
        self.bits
            .get(start..start.saturating_add(self.words))
            .unwrap_or_default()
    }

    /// Puts the name at `other` in the row of the name at `at`.
    pub(super) fn set(&mut self, at: usize, other: usize) {
        let word = at.saturating_mul(self.words).saturating_add(other / WORD);
        if let Some(word) = self.bits.get_mut(word) {
            *word |= 1 << (other % WORD);
        }
    }

    /// Returns whether the row of the name at `at` holds the name at
    /// `other`.
    pub(super) fn holds(&self, at: usize, other: usize) -> bool {
        let word = self.row(at).get(other / WORD);
        word.is_some_and(|word| word & (1 << (other % WORD)) != 0)
    }

    /// Returns the places of the names that the row of the name at `at`
    /// holds, in their order.
    pub(super) fn ones(&self, at: usize) -> impl Iterator<Item = usize> + '_ {
        ones(self.row(at))
    }

    /// Returns whether no row holds a name.
    pub(super) fn is_empty(&self) -> bool {
        self.bits.iter().all(|word| *word == 0)
    }

    /// Returns how many pairs of names the rows hold, each pair held by
    /// both of its rows.
    pub(super) fn pairs(&self) -> usize {
        let ones: usize = self
            .bits
            .iter()
            .map(|word| word.count_ones() as usize)
            .sum();
        ones / 2
    }

    /// Returns the rows that `join` makes of these and `other`, word by
    /// word.
    pub(super) fn with(&self, other: &Self, join: impl Fn(u64, u64) -> u64) -> Self {
        let bits = self.bits.iter().zip(&other.bits);
        Self {
            names: self.names,
            words: self.words,
            bits: bits.map(|(one, other)| join(*one, *other)).collect(),
        }
    }

    /// Returns the rows of each name that these hold and that hold it,
    /// itself left out: of the names that each name reaches, those that
    /// reach it too.
    pub(super) fn mutual(&self) -> Self {
        let mut back = Self::new(self.names);
        for at in 0..self.names {
            for other in self.ones(at) {
                back.set(other, at);
            }
        }
        let mut both = self.with(&back, |one, other| one & other);
        for at in 0..self.names {
            let word = at.saturating_mul(both.words).saturating_add(at / WORD);
            if let Some(word) = both.bits.get_mut(word) {
                *word &= !(1 << (at % WORD));
            }
        }
        both
    }
}

/// Returns the places of the bits that `words` hold, in their order.
fn ones(words: &[u64]) -> impl Iterator<Item = usize> + '_ {
    words.iter().enumerate().flat_map(|(at, word)| {
        std::iter::successors(Some(*word).filter(|bits| *bits != 0), |left| {
            Some(left & (left - 1)).filter(|left| *left != 0)
        })
        .map(move |left| at * WORD + left.trailing_zeros() as usize)
    })
}
