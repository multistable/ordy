// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `impact` returns: the tests that a change can reach, as the page `docs/spec/impact.md` states them.
//!
//! [`result`] holds the result, [`widened`] its part of the same name, and [`schema`] its committed schema. The
//! words of why a test is owed, and of why a decision is not narrowed, are
//! those of a decision's record.

mod result;
mod schema;
mod widened;

#[cfg(test)]
mod tests;

pub(crate) use result::RECORDED;
pub use result::{
    Ground, GroundBy, IMPACT_VERSION, Impact, Link, Pull, Reachable, ReachableBy, RecordingRead,
    Suite,
};
pub use schema::{IMPACT_SCHEMA, impact_schema};
pub use widened::{OpenCall, Widened, WideningFile};
