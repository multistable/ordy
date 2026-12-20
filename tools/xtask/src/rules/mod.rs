// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the sizes and names of a crate's files and folders, its inheritance of the workspace's lints, and a test's time allowance.
//!
//! These are what every crate is written to and neither the compiler nor
//! Clippy can hold:
//!
//! | Id | What it holds | Where |
//! |---|---|---|
//! | `STRUCT-001` | a Rust file holds at most 500 lines | [`size`] |
//! | `STRUCT-006` | a folder holds at most 15 Rust files directly | [`size`] |
//! | `STRUCT-009` | no folder holds a `mod.rs` and nothing else | [`lone`] |
//! | `NAME-004` | no Rust file and no folder of a crate carries a catch-all name | [`name`] |
//! | `LINTS-001` | a crate's own `lints` inherit the workspace's | [`inherit`] |
//! | `TEST-027` | a test runs 4 seconds at most, timed again alone before it is a finding | [`time`] |
//! | `TREE-001` | git ignores no tracked file | [`tracked`] |
//! | `TREE-002` | no part of a tracked path opens with `-` | [`tracked`] |
//!
//! Two stages hold the first five, over the crates that the change affects:
//! `sizes` ([`size::Sizes`]) reads one listing of each crate's files and
//! folders ([`listing`]), and `inheritance` ([`inherit::Inheritance`]) each
//! crate's manifest. The time allowance is no stage of its own: the stages
//! `nextest` and `pytest` apply it, each to the report it reads. A function's
//! 80 lines are Clippy's `too_many_lines`, with its threshold in
//! `clippy.toml`.
//!
//! The last two are of the tracked files, which a third stage, `tracked`
//! ([`tracked::Tracked`]), judges over the whole tree for any change.

pub mod inherit;
pub mod listing;
pub mod lone;
pub mod name;
pub mod size;
pub mod time;
pub mod tracked;
