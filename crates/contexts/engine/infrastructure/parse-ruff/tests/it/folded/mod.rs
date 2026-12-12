// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folded strings: each computed string's value, folded under the names
//! that its file binds plainly, and kept where it may name a module or a
//! package; one file for the forms, the templates, the scopes, the anchors,
//! what lets a file bind names unseen, and what is kept, and where; the
//! calls whose argument names modules, read so (`called.rs`), and by what
//! binds a function's name (`bound.rs`), and once the fuel is spent
//! (`spent.rs`); the programs that a file runs (`programs.rs`) and their code (`executed.rs`); the names
//! that loops bind over constants and listings give (`loops.rs`); and Python's
//! own answers, recorded; `stated.rs` states them.

mod anchors;
mod bound;
mod called;
mod executed;
mod forms;
mod kept;
mod loops;
mod programs;
mod recorded;
mod scopes;
mod spent;
mod stated;
mod templates;
mod unseen;

pub(crate) use stated::{known, open, stated, values};
