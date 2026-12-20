// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two rule files that the engine reads, the configuration at the top and a local file, in the published language: each key that their readers know, with what it holds and its meaning (section 10 of `docs/spec/documents.md`).
//!
//! `keys.rs` gives the two files and the keys of the declarations' tables;
//! `policy.rs` those of the table `impact`.

mod keys;
mod policy;

pub use keys::rule_files;
