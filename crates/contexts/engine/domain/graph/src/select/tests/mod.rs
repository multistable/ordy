// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a selector read and written, of its refusals, of sets and of the sets that it names, each against a statement of `docs/spec/selector.md`: `among.rs` the files that a path atom looks at, `atoms.rs` what a graph's atoms keep of universes and say of positions, `asked.rs` the sets that selectors name on a graph, `missing.rs` missing names, `positions.rs` a selector's positions and the sign of each place, `paths.rs` what a path, a glob and a dotted name stand for, `reading.rs` the selectors that texts write and their canonical forms, `refusals.rs` each refusal, its byte and its text, `sets.rs` the sets, and `outlines.rs` what a selector is at its top.

mod among;
mod asked;
mod atoms;
mod missing;
mod outlines;
mod paths;
mod positions;
mod reading;
mod refusals;
mod sets;
