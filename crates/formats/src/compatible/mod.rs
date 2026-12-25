// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `check` returns in the compatible reading: each of import-linter's contracts in a file, with its verdict, the pairs of modules that break it and their chains, the imports nominated to break a cycle, and import-linter's exit, as section 5 of `docs/spec/compat.md` states them.
//!
//! [`result`] holds the result and [`schema`] its committed schema.

mod result;
mod schema;

#[cfg(test)]
mod tests;

pub use result::{COMPATIBLE_VERSION, Compatible, Cycle, Judged, Judgment, Pair, Unseen};
pub use schema::{COMPATIBLE_SCHEMA, compatible_schema};
