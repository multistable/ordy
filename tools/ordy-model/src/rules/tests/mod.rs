// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the rules, each against a statement of `docs/spec/rules.md`: `forms.rs` the three forms, their breaches and proofs; `judged.rs` the files that a rule judges, and a forbid with `direct = true`; `universes.rs` a universe that a rule names; `declared.rs` what of a declaration matches nothing; `signs.rs` the sign of a rule; `verdicts.rs` the readings, the verdicts and the unit graph; `compare/` two graphs compared, what a head pays, the cause of a new breach, the packages paired and the moves of a change; `wider.rs` a rule whose sets hold folders, globs, units, files and sets to avoid; `packages.rs` a forbid of an external package; `missing.rs` a forbid into missing names, and where they are refused; `avoiding.rs` a forbid with a set to avoid; `cuts.rs` a rule judged with a cut; `given.rs` the graphs and rules they share.

mod avoiding;
mod compare;
mod cuts;
mod declared;
mod forms;
mod given;
mod judged;
mod missing;
mod packages;
mod signs;
mod universes;
mod verdicts;
mod wider;
