// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two graphs compared under a rule (section 7 of `docs/spec/rules.md`).
//!
//! `states.rs` tells each breach of the head new or owed, and what of the
//! base is paid (7.1 to 7.7 and 7.17); `paired.rs` pairs the external
//! packages of the two graphs (7.10); `moved.rs` their files, by their
//! paths and across the moves of a change (7.11), and names a breach in the
//! other graph's files (7.12); `cause.rs` the cause of a new breach (7.8
//! and 7.9); `straight.rs` the straight hops of a forbid's breach (7.17).

mod cause;
mod moved;
mod paired;
mod states;
mod straight;

pub use cause::{Step, cause, joined, steps};
pub use moved::{Moved, Moves, moved, named};
pub use paired::{Paired, paired};
pub use states::{Compared, State, Stated, added, compare, compared, is_paid, state};
pub use straight::straight;
