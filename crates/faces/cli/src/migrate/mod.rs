// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `rules migrate`: import-linter's contracts written as ordy's rules, in the configuration at the top and the local files beneath it, as `docs/spec/migrate.md` states it.

mod leaf;
mod out;
mod run;

pub use leaf::command;
pub(crate) use out::{Unwritten, write};
