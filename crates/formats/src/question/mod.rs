// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answers of the questions: what `why` returns, the witness that one set reaches another, and what `reach`, `dependents` and `query` return, a set's members with how surely, as the page `docs/spec/questions.md` states them.
//!
//! [`chain`] holds the result of `why`, [`members`] that of `reach` and
//! `dependents`, and [`schema`] their committed schemas.

mod chain;
mod members;
mod schema;

#[cfg(test)]
mod tests;

pub use chain::{CHAIN_VERSION, Chain, Witness};
pub use members::{Member, Members, SET_VERSION, Selection};
pub use schema::{CHAIN_SCHEMA, SET_SCHEMA, chain_schema, set_schema};
