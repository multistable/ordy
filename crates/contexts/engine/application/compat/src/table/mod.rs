// SPDX-License-Identifier: MIT OR Apache-2.0
//! grimp 3.20's modules, read from the graph's files: `finder.rs` finds each root package on the roots' path and names the modules of its folders as grimp's finder does, keeping apart the files that it leaves out for want of an `__init__.py`; `resolve.rs` reads a name that a statement names as grimp's scanner does; `basedirs.rs` gives the name that a statement wrote for a file that pytest's path gave it; `built.rs` makes the graph of those modules that the contracts are judged on; `found.rs` says which files those modules are and which roots find a root package that is missing; `packages.rs` the folders of the root packages, and the files that may be among their modules, wherever a root finds them; `unseen.rs` what the tree holds of a module that grimp names nowhere (2.7, 2.11, 3.5 to 3.7 and 5.5 of `docs/spec/compat.md`).

mod basedirs;
mod built;
mod finder;
mod found;
mod packages;
mod resolve;
mod unseen;

#[cfg(test)]
mod tests;

pub(crate) use basedirs::{Through, through_basedirs};
pub(crate) use built::{built, selves};
pub use finder::Unbuilt;
pub(crate) use finder::{Table, walked};
pub use found::{Roots, read_files, roots_that_find};
pub use packages::Packages;
pub(crate) use resolve::Reader;
pub(crate) use unseen::{Held, Lookup};
