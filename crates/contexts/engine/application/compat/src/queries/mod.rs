// SPDX-License-Identifier: MIT OR Apache-2.0
//! grimp 3.20's read-only queries of a codebase's modules, asked of the graph that the compatible reading judges contracts on: the module table of the packages named, and the imports between its modules, each followed as certain (section 7 of `docs/spec/compat.md`). `read.rs` reads the module graph; `hierarchy.rs` answers what stands below a module, `imports.rs` its imports and what it reaches, `chains.rs` its chains, `layers.rs` the dependencies that layers forbid, and `breakers.rs` the imports nominated to break cycles.

mod breakers;
mod chains;
mod hierarchy;
mod imports;
mod layers;
mod read;

pub use layers::{Dependency, Layer, Route};
pub use read::{Externals, ModuleGraph, TypeChecking, Unqueried};
