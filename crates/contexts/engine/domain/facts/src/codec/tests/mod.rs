// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the codec, a file for each behaviour: the bytes written out
//! by hand, of minor 0 and of what minors 1 to 6 append, the index of every
//! alternative, the versions, the law that facts are pure, and its seeded
//! fuzz, with the census of what it drew and the random facts that it reads
//! under `fuzz/`, the files that they read, and the facts of a file whose
//! text was not read.

mod alternatives;
mod appended;
mod called;
mod catching;
mod conftest;
mod folded;
mod fuzz;
mod golden;
mod guarded;
mod placed;
mod plugin;
mod purity;
mod silenced;
mod versions;
