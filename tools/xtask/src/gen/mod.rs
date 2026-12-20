// SPDX-License-Identifier: MIT OR Apache-2.0
//! The generated files: `cargo xtask gen`, which writes every one of them,
//! and `cargo xtask gen --check`, which writes nothing and finds each stale
//! one ([`command`]).
//!
//! A generator is one item of [`GENERATORS`]: an example of a crate of the
//! workspace that writes files the repository commits, run at the root as
//! `cargo run -p <crate> --example <example> -- <mode>`. Its contract:
//!
//! - with no mode it writes its files, or it refuses a change that it judges
//!   a break and writes nothing;
//! - with `--check` it writes nothing;
//! - a generator that judges a folder ([`Generator::judges`]) takes
//!   `--base <folder>` after its mode, and judges the files that it writes
//!   against those of that folder, the base's ([`before::against`]); it
//!   takes `--against <committed> <changed>` too, writes nothing, and judges
//!   the files of the folder `changed` against those of the folder
//!   `committed`; each takes `--retired <format>` after it, for a format
//!   whose removal the change declares;
//! - it prints on standard output one line for each file it wrote or found,
//!   `wrote <path>`, `stale <path>`, `break <path>: <how>` for a reader of
//!   what ordy prints, or `refuse <path>: <how>` for a file that a person
//!   wrote and ordy reads, each path from the root, and exits 1 when it
//!   printed any but `wrote`, else 0.
//!
//! | Id | What it holds |
//! |---|---|
//! | `[gen]` | a generated file is what its generator writes from the sources as they stand |
//! | `OUT-003` | an output only grows from the release that publishes its format: a generator refuses a change that an older reader could not read, and each golden output meets the schemas of the newest release; and the schema of a file that a person writes takes all that the one before the change took |
//!
//! `gen` runs every generator, and a crate's own test holds each committed
//! file to what its generator writes. The one stage of `verify` that reads
//! the list, `schemas` ([`stage`]), runs a generator that judges a folder
//! with `--against`, where a change touches the folder, against the folder
//! as the commit that the change is measured from holds it, once the base
//! holds at `releases` anything but names that open with `.`, each schema
//! of it whose format the newest release publishes ([`before::held`]);
//! `gen` gives it the same folder with `--base`, so that a schema that a
//! branch reworks is judged against the base's and never against its own
//! earlier change.
//! The stage `released` ([`released`]) runs the command line's example of
//! that name, no generator, which judges every golden output against the
//! schemas of the newest release, as its tag holds them.
//! A hub's generated lines are held by the stage `guides` (`GUIDE-003`),
//! which reads the rendering that the hubs' generator writes, and
//! `CHANGELOG.md` by the stage `changelog` (`CHANGE-003`), which reads the
//! text that the changelog's generator writes.

pub mod before;
pub mod command;
mod generator;
pub mod released;
pub mod report;
pub mod stage;

#[cfg(test)]
mod tests;

pub use generator::{GENERATORS, Generator, LINT, MEND_KEYS, OWN};
