// SPDX-License-Identifier: MIT OR Apache-2.0
//! How many unresolved calls could change an answer, and in how many files (2.86 of `docs/spec/graph.md`, 4.1 of `docs/spec/check.md`, 2.2 and 3.2 of `docs/spec/questions.md`).

use std::collections::BTreeSet;

use graph::UnresolvedCall;

/// How many unresolved calls stand where a load that one might make could
/// change an answer, and in how many files.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnresolvedCalls {
    /// How many calls.
    pub calls: usize,
    /// How many files hold them.
    pub files: usize,
}

impl UnresolvedCalls {
    /// Returns how many of `calls` stand in a file whose path `holds`
    /// keeps, and in how many files.
    pub(crate) fn of(calls: &[UnresolvedCall], holds: impl Fn(&str) -> bool) -> Self {
        let kept: Vec<&UnresolvedCall> = calls.iter().filter(|call| holds(&call.file)).collect();
        let files: BTreeSet<&str> = kept.iter().map(|call| call.file.as_str()).collect();
        Self {
            calls: kept.len(),
            files: files.len(),
        }
    }
}
