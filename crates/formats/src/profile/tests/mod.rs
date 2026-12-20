// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the profile, a file for each behaviour: the value that a line carries and its committed schema, a list of files, the reader, the reader across lists, a package's mark, the path judged for a root dropped, the list by project, in itself and against the other lists of the roots, the two totals of the standard library, and, in `links.rs`, `links/through.rs` and `shown.rs`, the links left out with the mark of a reading cut at the bound, what stands at paths through links, what a truncated list of the roots still shows, and, in `parts.rs` and `parts/unresolved.rs`, the parts of a profile, among them the graph's digest and the calls whose names their files do not work out, with the page's example profile that each reads.

mod across;
mod entry;
mod example;
mod flat;
mod judged;
mod library;
mod links;
mod listed;
mod marked;
mod parts;
mod projects;
mod read;
mod shown;
mod written;
