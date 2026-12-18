// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract read into native rules, each with the sides that its breaches are named by in import-linter's terms, and the cut that its ignored imports make (section 4 of `docs/spec/compat.md`).

mod forbidden;
mod layers;
mod protected;
mod translated;

#[cfg(test)]
mod tests;

pub(crate) use translated::{
    Among, Paired, Session, Side, Translated, absent, expanded, forbid, forbid_of, overlap,
    selector, translated, union, within,
};
