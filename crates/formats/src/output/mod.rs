// SPDX-License-Identifier: MIT OR Apache-2.0
//! The output: the one line that a command prints, with everything it can carry.
//!
//! [`line`] holds the line and how it is written, [`read`] how it is read,
//! [`refusal`] what it carries when it refuses, [`reason`] the registry of
//! reasons, with [`details`] the keys of the details that a leaf's own
//! parts give, [`code`] the codes and the exit classes, [`describe`] what
//! `describe` returns, [`schema`] the committed schemas and the registry as
//! data, [`breaks`] what a change to a schema breaks for an older reader,
//! with [`pairing`] for the alternatives of a list and [`published`] for the
//! formats of a folder and an output judged against the schemas that a
//! release published, [`text`] the characters that a line never carries
//! raw, [`bound`] how much of a caller's text a line carries and how many
//! bytes a refusal's line holds, and [`quoting`] the program's words that
//! quote a text, as a detail carries them.

mod bound;
mod breaks;
mod code;
mod describe;
mod details;
mod line;
mod pairing;
mod published;
mod quoting;
mod read;
mod reason;
mod refusal;
mod schema;
mod text;

#[cfg(test)]
mod tests;

pub use bound::{ECHO, LINE, QUOTE, cut, echo};
pub use breaks::{breaks, opened, outside};
pub use code::{Code, ExitClass};
pub use describe::{Description, Effect, Leaf, Tree, TreeEntry, TreeOption};
pub use line::{FORMAT_VERSION, NextAction, Outcome, Output, PROGRAM};
pub use published::{Released, narrowings, published, released, schemas};
pub use quoting::Quoting;
pub use read::ReadError;
pub use reason::Reason;
pub use refusal::Refusal;
pub(crate) use schema::DIALECT;
pub use schema::{
    Before, DESCRIPTION_SCHEMA, Generated, OUTPUT_SCHEMA, Owed, REGISTRY, REGISTRY_SCHEMA,
    description_schema, generated, output_schema, owed, registry, registry_schema,
};
pub use text::{plain, quoted};
