// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `describe`: the tree, or one leaf of it, as its description declares it.

mod args;
mod leaf;
mod run;

#[cfg(test)]
mod tests;

pub(crate) use leaf::command;
pub(crate) use run::{help, run};
