// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's computed strings folded, with `ordy-fold`, under the names that
//! the file binds plainly, before the walk reads the file: `gather.rs` goes
//! through its statements, and `gather/expressions.rs` through each expression,
//! for its scopes (`scopes.rs`), its bindings, its computed strings
//! (`candidate.rs`) and what lets it bind names unseen (`unseen.rs`);
//! `forms.rs` folds each, with `template.rs` for `%` and `.format` and
//! `anchor.rs` for the names that the file's place gives; `fuel.rs` bounds
//! what a file's folding makes; `kept.rs` says what the facts keep;
//! `called.rs` names the calls that import modules by their names and the
//! argument of each that names them; `forms/argv.rs` reads a list written
//! as a program's arguments, and `programs.rs` what each program that the
//! file runs loads; and `folds.rs` folds a file's computed strings in the
//! order of its text, then those arguments and programs.
//!
//! Each value admits every string that its expression can be as the
//! file's own text sets the names that it reads. Not seen: a write to a
//! module's name from another file, or through a module or a frame that
//! the text reaches otherwise than `unseen.rs` reads; a type's own `+`; and
//! the names that a metaclass's `__prepare__` gives a class's body before
//! it runs.

mod anchor;
mod builtins;
mod called;
mod candidate;
mod folds;
mod forms;
mod fuel;
mod gather;
mod kept;
mod programs;
mod scopes;
mod template;
mod unseen;

#[cfg(test)]
mod tests;

pub(crate) use anchor::Start;
pub(crate) use called::{callee, written};
pub(crate) use folds::{Argued, Folds, folds};
pub(crate) use forms::opens_a_program;
