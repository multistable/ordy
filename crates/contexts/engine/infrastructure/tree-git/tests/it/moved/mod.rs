// SPDX-License-Identifier: MIT OR Apache-2.0
//! What changed between two revisions of one repository, and between a revision and the working tree, each move as git's rename detection finds it: `oracle.rs` records the two trees and asks `git` itself which files it pairs; `shapes.rs` three moves of a project's history, each in a small tree; `rule.rs` what pairs and what does not; `names.rs` which files hold a name in its pass of the files of the same name; `measure.rs` its measure of likeness at its edges; `limit.rs` its rename limit; `submodule.rs` whether something moved in a submodule; `mode.rs` whether a file became one that may be run; `ends.rs` whether a file differs by more than the line ends that git wrote it with; and `asked.rs` what the three ask of a checkout.

mod asked;
mod ends;
mod limit;
mod measure;
mod mode;
mod names;
mod oracle;
mod rule;
mod shapes;
mod submodule;
