// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file sets aside of a rule beside it: each `[[exceptions]]`, which masks the imports that it names on that rule's view, and each `[[accept]]`, which takes on the breaches that it names as debt (section 9 of `docs/spec/documents.md`, section 16 of `docs/spec/rules.md`).
//!
//! `read.rs` reads each of a file into an [`Aside`]; `placed.rs` finds on a
//! head the rule that each sets aside, where its file may set that rule
//! aside, and each rule that a template limits past its limit.

mod placed;
mod read;

pub(crate) use placed::{Homes, homed, placed};
pub use placed::{Limited, Placed};
pub(crate) use read::asides;
pub use read::{Aside, Mark, Taken};
