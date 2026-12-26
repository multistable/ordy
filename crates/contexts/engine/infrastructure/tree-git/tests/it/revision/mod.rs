// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree at a fixed revision, read from the repository's objects with
//! no checkout: `held.rs` what it holds, whatever stands on disk, and by
//! which ids; `named.rs` how a name is read through tags and with no
//! replacement; `odd.rs` the names that git records and no checkout of
//! every system can hold, and those that it refuses; `guarded.rs` those
//! that the program's own list refuses beyond what git refuses on every
//! machine; `merged.rs` the commits that a check is asked between; `made.rs` when a commit was made; `refused.rs` the
//! histories that are cut, the names that name nothing, the objects
//! that a repository does not hold, and which refusal is given where a
//! revision both lacks an object and records a refused path; `walked.rs`
//! the walk back along the first parents. `objects.rs` writes the objects that
//! `git` itself would not.

mod guarded;
mod held;
mod made;
mod merged;
mod named;
mod objects;
mod odd;
mod refused;
mod walked;

pub(crate) use objects::{recorded, tree_of, written};
