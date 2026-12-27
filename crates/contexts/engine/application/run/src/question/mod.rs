// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions `why`, `reach`, `dependents` and `query` (`docs/spec/questions.md`), and `select`, which asks what `query` does of a graph opened again alone (7.3 of `docs/spec/python.md`): what is asked, what is answered, and the answer asked of a frozen graph, each in the engine's own words.
//!
//! `asked.rs` holds a question's words and why one is not answered,
//! `unanswered.rs` why the folder asked of gives no graph, from what its tree refused, `answer.rs` the answers, `read.rs` the words read into a point and
//! selectors, `ask.rs` the answer asked of a graph, `reached.rs` the members of a reach or dependents there, and `select.rs` the set
//! that one selector names there.

mod answer;
mod ask;
mod asked;
mod reached;
mod read;
mod select;
mod unanswered;

#[cfg(test)]
mod tests;

pub use answer::{Chain, Counted, Found, Given, Hop, HopWord, Members, Posed, Sure, Witness};
pub(crate) use ask::{cut, hop, nearest, sure, why, word};
pub use asked::{Part, Question, Unasked};
pub(crate) use reached::reached;
pub(crate) use read::{Read, point, strict};
pub(crate) use select::{listable, selected};
pub use unanswered::Unanswered;
pub(crate) use unanswered::unanswered;
