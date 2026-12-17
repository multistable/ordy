// SPDX-License-Identifier: MIT OR Apache-2.0
//! The map lint: holds every crate to `crates/map.toml`, by what its manifest
//! declares and never by its source.
//!
//! It reads the map ([`read`] into the types of [`table`], held together by
//! [`whole`]), cargo's own description of the members and of the dependencies
//! each declares, the entries of `members` in the root `Cargo.toml`, and the
//! crates on disk ([`workspace`]). A crate's folder gives its place
//! ([`place`]), and each dependency it declares on another member is judged
//! against the places of both crates ([`judge`], with what the map gives in
//! [`gives`]):
//!
//! | Id | What it holds |
//! |---|---|
//! | `MAP-001` | a crate depends only on what its row and its layer may, on a crate of its own layer only where the map names it, on another context only as the map of contexts says, on a crate that names its only dependents only as one of them, and in its tests on its context's suites too |
//! | `MAP-002` | every crate sits in a row's folder, a context's crate in a layer, a tool in `tools/` as the map lists it; a crate of the product is named `ordy-` and its folder's name, the program `ordy` alone, a tool by its folder's name, alone or after `ordy-`; `members` names each crate once, by its folder; a tool depends only on what the map lists, and nothing depends on a tool, save in tests on one that states so, and then no example or bench beside them |
//! | `MAP-003` | of a context, a face depends on a crate of its application alone, and of the engine's on `run` alone |
//! | `MAP-004` | `facts` depends on no crate of the workspace |
//! | `MAP-005` | `formats`, and every crate of `mechanisms` and of `utils`, depends on no crate of the workspace: each sits in a row whose list is empty |
//! | `MAP-007` | only a host depends on `infrastructure`, save the tests that may depend on `parse-ruff` |
//! | `MAP-012` | a suite is only ever a test's dependency, and never that of a crate with an example or a bench, which Cargo gives the tests' dependencies |
//!
//! A crate is named in its findings by its word ([`workspace::word`]): the
//! name its manifest states less `ordy-`, which is its folder's name. In
//! the map it is named by its place, so that a section applies to one crate.
//! A dependency is matched to a member by its folder, and by its name where
//! its manifest gives a version and no path: to a crate under `crates/` then,
//! and never to the crate that declares it.
//!
//! A map with a fault is a `[map]` finding, and no crate is judged by it.

pub mod broken;
pub mod gives;
pub mod hosts;
pub mod judge;
pub mod place;
pub mod read;
mod reader;
mod stage;
pub mod table;
pub mod tools;
pub mod whole;
pub mod workspace;

#[cfg(test)]
mod tests;

pub use stage::{Map, watched};
