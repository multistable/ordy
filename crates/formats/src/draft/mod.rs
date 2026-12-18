// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `init` returns: the units of a draft, each with how many grants it holds, and the configuration that declares them, as `docs/spec/init.md` states them.
//!
//! [`result`] holds the result and [`schema`] its committed schema.

mod result;
mod schema;

#[cfg(test)]
mod tests;

pub use result::{DRAFT_VERSION, Draft, DraftedUnit};
pub use schema::{DRAFT_SCHEMA, draft_schema};
