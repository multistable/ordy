// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that an implementation judges: a case drawn again until its rules are of them.

use crate::rules::Rule;

use super::super::implementation::Implementation;
use super::super::random::Random;

/// How many times [`until`] draws at most before it gives the last draw.
const DRAWS: usize = 1000;

/// Returns the first rule that `draw` gives which `implementation` judges,
/// as [`until`] draws it.
pub fn judged(
    random: &mut Random,
    implementation: &dyn Implementation,
    draw: impl FnMut(&mut Random) -> Rule,
) -> Rule {
    until(random, |rule| implementation.judges(rule), draw)
}

/// Returns the first thing that `draw` gives of which `taken` holds,
/// drawing again until it gives one; the thousandth drawn where none is, so
/// that a law asks it and fails rather than draw forever. Where `taken`
/// holds of every draw, as it does for the model, which judges every rule,
/// this is `draw`'s first, and the draws that follow are those of a law
/// that calls `draw` alone.
pub fn until<T>(
    random: &mut Random,
    taken: impl Fn(&T) -> bool,
    mut draw: impl FnMut(&mut Random) -> T,
) -> T {
    let mut drawn = draw(random);
    for _ in 1..DRAWS {
        if taken(&drawn) {
            break;
        }
        drawn = draw(random);
    }
    drawn
}
