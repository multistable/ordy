// SPDX-License-Identifier: MIT OR Apache-2.0
//! A cache, as the engine asks for one: what an earlier run read of a tree,
//! kept for the next.
//!
//! `port.rs` holds the two traits, `kept.rs` what a run keeps of a file and
//! what its write did, `graph.rs` what a tree's graph is kept under, and
//! `memory.rs` the in-memory form. A cache refuses
//! nothing, so the folder holds no error: what cannot be read is read as
//! nothing kept, and a write that fails says why in what it returns.

mod graph;
mod kept;
mod memory;
mod port;

pub use graph::{Extent, GraphKey};
pub use kept::{Kept, Stored};
pub use memory::{MemoryCache, MemoryCaches};
pub use port::{Cache, Caches, REVISIONS_KEPT};
