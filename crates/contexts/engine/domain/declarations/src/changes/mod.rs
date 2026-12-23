// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change did to what the base's rule files declare: each place of a rule file that it removed, changed, declined or added to, read from the base's documents and the head's, with no direction claimed (3.12 of `docs/spec/check.md`).
//!
//! [`RuleFiles`], in `files.rs`, are a tree's rule files: the
//! configuration's document and each local file's, with what they declare.
//! [`rule_changes`], in `listed.rs`, compares each tree of the base with the
//! head place by place, in `compared.rs`, each value in its normal form, in
//! `normal.rs`, a key that one side leaves out at its default, in
//! `defaulted.rs`, and lists a [`RuleChange`], in `change.rs`, where any
//! tree of the base gives it: an exception, an accept and a local file's
//! grant added only where what [`Stood`] in the tree, in `stood.rs`, says
//! that it loosens what stood.

mod change;
mod compared;
mod defaulted;
mod files;
mod held;
mod listed;
mod normal;
mod stood;

pub use change::{Added, Altered, Part, RuleChange};
pub use files::RuleFiles;
pub use listed::rule_changes;
pub use stood::{Carried, Stood};
