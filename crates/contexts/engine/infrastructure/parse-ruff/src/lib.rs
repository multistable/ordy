// SPDX-License-Identifier: MIT OR Apache-2.0
//! The parser's one way in: a file's syntax read into facts.
//!
//! [`extract`] reads one file's bytes with Ruff's parser, under the grammar
//! of Python 3.15, and returns what the file says in the types of the crate
//! `facts`: its parse status, each body and guard that something stands
//! in, each definition at the top level or in a class's body, each import
//! with the innermost body or guard that its statement stands in, and each
//! statement that changes `__all__` or `__lazy_modules__`. [`EXTRACTOR`] is
//! the version that the facts state, and [`DEPTH`] the nesting past which
//! a statement is not read: the parser reads on the thread that calls it,
//! whose stack the caller gives as [`Ruff`] states it, which holds a
//! statement at that bound, so that no input outruns it.
//! [`Ruff`] is the same reading as the engine asks for a parser, under the
//! trait of `ports`. The crate owns no word of its own: it translates a
//! syntax tree, and nothing of the parser's own types leaves it.

mod encoding;
mod extract;
mod folded;
mod installs;
mod parser;
mod syntax;
mod text;
mod walk;

#[cfg(test)]
mod pinned;
#[cfg(test)]
mod tests;

pub use extract::{EXTRACTOR, extract};
pub use parser::Ruff;
pub use syntax::DEPTH;
