// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions `why`, `reach` and `dependents`: what is asked, what is answered, and the answer asked of a frozen graph, each in the engine's own words (`docs/spec/questions.md`).
//!
//! `asked.rs` holds a question's words and why one is not answered,
//! `unanswered.rs` why the folder asked of gives no graph, from what its tree refused, `answer.rs` the answers, `read.rs` the words read into a point and
//! selectors, and `ask.rs` the answer asked of a graph.

mod answer;
mod ask;
mod asked;
mod read;
mod unanswered;

#[cfg(test)]
mod tests;

pub use answer::{Chain, Counted, Found, Given, Hop, HopWord, Members, Posed, Sure, Witness};
pub(crate) use ask::{hop, nearest, reached, sure, why, word};
pub use asked::{Part, Question, Unasked};
pub(crate) use read::{Read, point, strict};
pub use unanswered::Unanswered;
pub(crate) use unanswered::unanswered;
