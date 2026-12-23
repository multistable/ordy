// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change can reach, in the engine's own words.

pub use crate::impact::{
    Asking, Cause, Deprecation, End, Ground, Impacted, Impacting, Link, Owed, Owing, RecordingRead,
    Sought, Unimpacted, Unrecorded, Widened, Widening,
};
pub use crate::resolve::{BaseAsked, Side, Unresolved};
pub use ports::Deprecated;
