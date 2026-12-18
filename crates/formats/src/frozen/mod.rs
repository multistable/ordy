// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `rules freeze` returns: the flat file that it wrote, how many contracts the file holds, and what of the declarations it left out, widened or narrowed, as `docs/spec/migrate.md` states them.
//!
//! [`result`] holds the result and [`schema`] its committed schema.

mod result;
mod schema;

#[cfg(test)]
mod tests;

pub use result::{FROZEN_VERSION, Frozen, ListedRule};
pub use schema::{FROZEN_SCHEMA, frozen_schema};
