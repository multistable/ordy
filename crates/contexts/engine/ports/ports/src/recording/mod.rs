// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording of a run, as the engine asks for it to be read: what one recorded run of the suite was seen to use, from a file that a caller names (section 6 of `docs/spec/impact.md`).
//!
//! `port.rs` holds the trait and what it gives of a file, `error.rs` why a
//! recording is not read, and `memory.rs` its in-memory form. A recording
//! is the impact's own [`Recording`](impact::Recording), asked by path.

mod error;
mod memory;
mod port;

pub use error::RecordingsError;
pub use memory::MemoryRecordings;
pub use port::{Deprecated, RecordingFile, Recordings};
