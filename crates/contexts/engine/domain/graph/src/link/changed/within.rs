// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which dotted names a table of names reads: every name, or those that a change may move with every name above them and beneath them.

use std::collections::BTreeSet;
use std::ops::Bound;

/// Which dotted names a table of names reads.
#[derive(Clone, Copy, Debug, Default)]
pub enum Within<'moved> {
    /// Every name, as a whole link reads them.
    #[default]
    Every,
    /// Each name of these, as [`names_moved`](super::names_moved) gives
    /// them, each name above one of them and each name beneath one.
    Moved(&'moved BTreeSet<String>),
}

impl Within<'_> {
    /// Returns whether the table reads `name`: always for every name; else
    /// where `name` is one of the names moved, a name above one, as `a` is
    /// above `a.b`, or a name beneath one.
    #[must_use]
    pub fn holds(self, name: &str) -> bool {
        let Self::Moved(moved) = self else {
            return true;
        };
        let mut at = name;
        loop {
            if moved.contains(at) {
                return true;
            }
            let Some((shorter, _)) = at.rsplit_once('.') else {
                break;
            };
            at = shorter;
        }
        let below = format!("{name}.");
        moved
            .range::<str, _>((Bound::Included(below.as_str()), Bound::Unbounded))
            .next()
            .is_some_and(|longer| longer.starts_with(&below))
    }
}
