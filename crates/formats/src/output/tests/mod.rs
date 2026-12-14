// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the output, a file for each behaviour: the line as written, the line as read, the registry, the committed schemas, what a change to a schema breaks, the closed sets, the pairing of alternatives, the formats that a folder publishes, and how much of a caller's text a line carries and how a refusal's line keeps its bound.

mod bound;
mod breaks;
mod closed;
mod line;
mod pairing;
mod published;
mod read;
mod registry;
mod schema;
