// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `rules migrate` returns: the contract file that it read, each file that it wrote, what each contract became, how its ignored imports were written, and what it did not write as it stood, as `docs/spec/migrate.md` states them.
//!
//! [`result`] holds the result and [`schema`] its committed schema.

mod result;
mod schema;

#[cfg(test)]
mod tests;

pub use result::{
    Became, IgnoredImports, MIGRATION_VERSION, MigratedContract, Migration, NotWritten,
    NotWrittenCause, WrittenFile,
};
pub use schema::{MIGRATION_SCHEMA, migration_schema};
