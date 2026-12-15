// SPDX-License-Identifier: MIT OR Apache-2.0
//! The templates of a root file, `[templates.<name>]`: what each gives the units of a `[[units]]` that applies it, and the rules that it gives each of them (section 3 of `docs/spec/documents.md`, section 14 of `docs/spec/rules.md`).
//!
//! `read.rs` reads each template and applies it to the `[[units]]` that
//! name it, and `tighter.rs` finds what a `[[units]]` states beside it that
//! loosens it; `given.rs` reads a template's rules, and makes one of each for
//! a unit; `parts.rs` finds what of a template names nothing in every unit
//! that applies it.

mod given;
mod parts;
mod read;
mod tighter;

pub use given::{Given, Instances, Judges, Sets};
pub(crate) use given::{given, instances, record};
pub(crate) use parts::of_template;
pub(crate) use read::applied;
pub use read::{Inherited, Limits, Template};
