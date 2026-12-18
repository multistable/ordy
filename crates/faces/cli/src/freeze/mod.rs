// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `rules freeze`: a repository's rules written as one flat file of import-linter's contracts, as `docs/spec/migrate.md` states it.

mod inside;
mod leaf;
mod run;

pub use leaf::command;
