// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change can reach: what its head and each of its bases hold, and what the domain's decision says of the two graphs (`docs/spec/impact.md`).
//!
//! [`answer`] holds the answer and its refusals in the engine's own words;
//! [`touched`] the files that the change touches, and their digests; [`asked`] the one test
//! that a question names; [`policy`] the repository's policy of selection,
//! read from its configuration, and [`keys`] its keys; and [`joined`] the tests owed, joined.

mod answer;
mod asked;
mod joined;
mod keys;
mod policy;
mod touched;

#[cfg(test)]
mod tests;

pub use answer::{
    Asking, Cause, Deprecation, End, Ground, Impacted, Impacting, Input, Link, Owed, Owing,
    RecordingRead, Sought, Unimpacted, Unrecorded, Widened, Widening,
};
pub(crate) use asked::path;
pub(crate) use joined::{Against, Given, impacted};
pub(crate) use keys::{KEY, KEYS, PolicyRow, Takes, unknown};
pub(crate) use policy::{
    DAY, HOUR, LONGEST, SHARE, STANDS, policy, unmatched, unmatched_declarations,
};
pub(crate) use touched::{digests, folders, nested, touched, touches, without};
