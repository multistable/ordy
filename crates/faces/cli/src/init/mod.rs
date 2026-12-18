// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `init`: a repository that declares no rule given its first units, each of whose rules it keeps, in the configuration at the top, as `docs/spec/init.md` states it.

mod leaf;
mod run;

pub use leaf::command;
