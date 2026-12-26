// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two graphs aligned: the files of a base and of a head paired by their paths and across the moves of a change, the one bridge between the ids of the two; their external packages paired by their names; and their difference, the edges that each holds and the other does not.
//!
//! `paired.rs` pairs the files, `carried.rs` gives the base's files that
//! its moves pair by their paths on the head, `packages.rs` pairs the
//! external packages, and `difference.rs` reads the difference from the
//! alignment.
//!
//! What it keeps to, each with what holds it:
//!
//! - A file of the base and a file of the head are paired where their paths
//!   are the same, or where a move given takes the one to the other (7.11
//!   of `docs/spec/rules.md`), and never otherwise; an id never crosses
//!   from one graph to the other but through the pairing. Held by the
//!   types, by `tests/it/overlays/aligned.rs` against the paths of drawn
//!   graphs, and by `aligned/tests.rs` for the moves that pair and those
//!   that pair nothing.
//! - A base given the files that the moves carry names, by a path or a
//!   glob that names no file of its own, the files that the alignment
//!   pairs with the head's files that it names, and by one that names a
//!   file what it names (7.1 of `docs/spec/rules.md`). Held by
//!   `aligned/tests/carried.rs`, by hand and on drawn graphs.
//! - The difference reads the files by their paths alone, so that a move
//!   changes nothing of it. Held by `aligned/tests.rs`.
//! - A package of the base and one of the head are paired where their
//!   names are the same, or where one extends the other by dotted parts and
//!   neither graph names the other's (7.10 of `docs/spec/rules.md`). Held
//!   by `aligned/tests.rs`, and by the law of
//!   `crates/contexts/engine/domain/rules/tests/it/laws.rs` against the
//!   model's pairing on drawn graphs.
//! - The difference is the edges of the one that the other does not hold,
//!   each told by its two files' paths, its label, its hop word and its
//!   certainty, as a reading of both graphs whole tells them, so that the
//!   difference asked of a graph and its overlay is what a full
//!   recomputation gives. Held by `tests/it/overlays/aligned.rs` on drawn graphs,
//!   overlaid and not.
//! - Its time is linear in the two graphs' files, edge rows and target
//!   sets' files, and in the edges of the files whose edge rows differ: each
//!   target set is paired once, and a file whose edge rows read the same,
//!   by their manners and their targets, is not read edge by edge. Held by
//!   nothing yet.

mod carried;
mod difference;
mod packages;
mod paired;

#[cfg(test)]
mod tests;

pub use carried::Carried;
pub use difference::Difference;
pub use packages::Packages;
pub use paired::Alignment;
