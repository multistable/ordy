// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the output, a file for each behaviour: the line as written, the line as read, the registry, the committed schemas, what the generator owes each file, what a change to a schema breaks for a reader and for a file that a person writes, the closed sets, the pairing of alternatives, the formats that a folder publishes, an output judged against a release's schemas, how much of a caller's text a line carries and how a refusal's line keeps its bound, and a caller's text quoted as the line writes it.

mod bound;
mod breaks;
mod closed;
mod line;
mod narrowed;
mod owed;
mod pairing;
mod published;
mod read;
mod registry;
mod released;
mod schema;
mod text;
