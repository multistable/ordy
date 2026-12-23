// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a tree's own types. A tree here is the in-memory form, and
//! each expected value is written out from the rules that the types' docs
//! state: `path.rs` holds how a path is taken, refused and written,
//! `changes.rs` the plain comparison of two trees and what is made of its
//! answer, `ends.rs` which files differ by more than their line ends,
//! `memory.rs` what the in-memory form refuses, `history.rs` what a
//! history in memory answers of its commits, `texts.rs` each
//! refusal's text, `through.rs` a tree's entries with its links read
//! through, `stamp.rs` the bytes that a stamp is written in, and
//! `given.rs` what the tests build their trees with.

mod changes;
mod ends;
mod given;
mod history;
mod memory;
mod path;
mod stamp;
mod texts;
mod through;
