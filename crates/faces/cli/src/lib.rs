// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command tree: its leaves, the reading of a command line, and the rendering for a person. It returns the output, and never prints.
//!
//! [`tree()`] gives the program's tree over an engine of the application
//! `run`, which the caller gives, each leaf a [`Command`]. [`answer`]
//! reads a command line against it, runs the leaf that the command line names, and returns
//! an [`Answered`]: the one [`formats::Output`], the [`Form`] that the caller
//! asked for, the text to write, the [`Stream`] to write it to and the exit
//! status. A host writes that text and returns that status; nothing here
//! reads the process or writes to it. The program's version is the host's
//! to give: this crate states none.
//!
//! [`profile()`] gives the leaf `profile` as a command over that engine,
//! as the tree lists it, for a test that plants it on a tree of its own,
//! and [`why()`], [`reach()`] and [`dependents()`] the leaves that ask the
//! questions of `docs/spec/questions.md` likewise; [`check()`] and
//! [`impact()`], those that ask about a change.
//!
//! # Examples
//!
//! ```
//! use std::sync::Arc;
//!
//! let tree = ordy_cli::tree(Arc::new(run::InMemory::new()));
//! let words = ["describe".to_owned(), "nope".to_owned()];
//! let answered = ordy_cli::answer(&tree, &words, None, "1.2.3");
//! assert!(answered.text().starts_with(r#"{"format_version":1,"ok":false,"command":"ordy describe","args":{"name":"nope"},"error":{"code":"not_found","reason":"unknown_name","#));
//! assert_eq!(answered.exit(), 3);
//! ```

mod answer;
mod check;
mod dependents;
mod describe;
mod freeze;
mod human;
mod impact;
mod init;
mod line;
mod migrate;
mod profile;
mod query;
mod question;
mod reach;
mod tree;
mod why;

pub use answer::{Answered, Form, OUTPUT, Stream, answer, tree};
pub use check::command as check;
pub use dependents::command as dependents;
pub use freeze::command as freeze;
pub use human::render;
pub use impact::command as impact;
pub use init::command as init;
pub use line::ECHO;
pub use migrate::command as migrate;
pub use profile::command as profile;
pub use query::command as query;
pub use reach::command as reach;
pub use tree::{
    Asking, Command, DESCRIBE, HELP, HUMAN, Noted, OPTIONS, Ran, Resolve, Run, Tree, VERSION,
};
pub use why::command as why;
