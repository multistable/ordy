// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command tree: each leaf as a command, the leaves nearest to a name, and the next actions that the tree offers.

mod command;
mod nearest;
mod next;

#[cfg(test)]
mod stand_in;
#[cfg(test)]
mod tests;

pub use command::{
    Asking, Command, DESCRIBE, HELP, HUMAN, Noted, OPTIONS, Ran, Resolve, Run, Tree, VERSION,
};
#[cfg(test)]
pub(crate) use stand_in::stand_in;
