// SPDX-License-Identifier: MIT OR Apache-2.0
//! What leads an answer: `empty.rs`, a change that touches no file that git lists; `first.rs`, the tests that a change surely reaches, the nearest first; and `widened.rs`, those owed for a load alone, with the files that hold them; and `plugged.rs`, the files that they change (2.10, 3.7 and 3.8 of `docs/spec/impact.md`).

mod empty;
mod first;
mod plugged;
mod widened;
