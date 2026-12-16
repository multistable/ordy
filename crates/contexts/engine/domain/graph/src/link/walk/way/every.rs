// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that every order of a way loads, read through one door: so that a test counts each reading of them, and no code reads them past the count.

use std::sync::Arc;

#[cfg(test)]
use super::super::super::order::counted;

/// The files that every order of a way loads, in their order: one for
/// each prefix that gives a file on every order, so that a file that two
/// prefixes give stands twice. Shared, not copied, by the ways made
/// from one.
#[derive(Clone, Debug, Default)]
pub(in crate::link) struct Every(Arc<[usize]>);

impl Every {
    /// Returns the files, each reading counted in a test as one way's
    /// files read.
    pub(in crate::link) fn files(&self) -> &[usize] {
        #[cfg(test)]
        counted::look();
        &self.0
    }
}

impl From<Vec<usize>> for Every {
    fn from(files: Vec<usize>) -> Self {
        Self(files.into())
    }
}

impl From<&[usize]> for Every {
    fn from(files: &[usize]) -> Self {
        Self(files.into())
    }
}
