// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints on a hub's words, read from its `## Language`: `WORD-002` and `WORD-003`.
//!
//! [`owner`] is `WORD-003`, a `## Language` states what it owns in one
//! form, and [`names`] is `WORD-002`, a name under `## Language` is the
//! code's. Both read what
//! [`read`] reads of a hub: a `## Language` section says what its part
//! owns in one form, read from the section's blocks as they render
//! ([`blocks`](crate::stages::guides::markdown::blocks)):
//!
//! - a paragraph that is `Owns:` and nothing else, and directly after it a
//!   list, each item of which opens with the owned word in bold and a `:`
//!   after it; or
//! - a paragraph that is `Owns: no word.`, which owns nothing.
//!
//! A section may hold several such statements, one for each `###` block. Any
//! other paragraph that opens with `Owns`, an `Owns:` that no list follows,
//! an item that does not open with a bold word and a colon, a bold word that
//! holds a code span, a section with no such statement at all, and a list
//! that has an `Owns` list's form, each of its items opening with bold text
//! and a colon, under any other paragraph than `Owns:`, are forms that the
//! lint cannot read: each is reported. One form owns nothing by rule, and
//! is not reported: an item nested under an item of the list, which says
//! more of the word above it. An owned word is kept in small letters, with
//! each run of white space as one space.
//!
//! A code span of the section stands in a statement, which says what the
//! part does with the name ([`Stands`]): the paragraph that opens with
//! `Owns`, `Reads from`, `Translates at`, `Never says` or `Synonyms to
//! avoid`, and the list after it; under no statement, a span is read as the
//! part's own.

mod language;
pub mod names;
pub mod owner;

#[cfg(test)]
mod tests;

pub use language::{Language, SECTION, Stands, Unread, compared, read};
