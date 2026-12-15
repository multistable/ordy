// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bounds of a reading: `limits.rs` holds the bound on nesting at its
//! edge, in each way of nesting; `caps.rs` what a cap leaves out, and the
//! reading that goes on after it; `flat.rs` the forms that the parser reads
//! in a loop and what each weighs; `shapes.rs` and `lines.rs` the texts
//! that are not well formed, which no count of tokens follows;
//! `cost.rs` the time that a reading takes, which grows with the file and
//! never with its square; and `stack.rs` the stack that a reading at the
//! bound takes, on the thread that calls the extractor.

mod caps;
mod cost;
mod flat;
mod limits;
mod lines;
mod shapes;
mod stack;
