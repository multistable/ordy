// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change can reach: what its head and each of its bases hold, and what the domain's decision says of the two graphs (`docs/spec/impact.md`).
//!
//! [`answer`] holds the answer and its refusals in the engine's own words;
//! [`touched`] the files that the change touches; [`asked`] the one test
//! that a question names; and [`joined`] the tests owed, joined.

mod answer;
mod asked;
mod joined;
mod touched;

#[cfg(test)]
mod tests;

pub use answer::{
    Asking, Cause, End, Ground, Impacted, Link, Owed, Owing, Sought, Unimpacted, Unrecorded,
};
pub(crate) use asked::path;
pub(crate) use joined::{Against, Given, impacted};
pub(crate) use touched::{touched, touches};
