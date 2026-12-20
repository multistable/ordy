// SPDX-License-Identifier: MIT OR Apache-2.0
//! A decision's record, as the selection reads it: which change it decided, and the test files that it owes.

use std::collections::BTreeMap;

use formats::Decided;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// A decision's record, as Python holds it: `ordy._native.Decision`.
///
/// The class is frozen and holds no attribute that Python may set, as the
/// graph's: what it gives is what the record said.
#[pyclass(frozen, module = "ordy._native", name = "Decision")]
pub struct Decision {
    /// The record that the line holds.
    record: formats::Decision,
}

#[pymethods]
impl Decision {
    /// The revision that the change is measured from: the first commit of
    /// the record's `base.commits`, its first merge base, which the reader
    /// never gives empty.
    #[getter]
    fn base(&self) -> &str {
        self.record.base.commits.first().map_or("", String::as_str)
    }

    /// The revision that the change ends at.
    #[getter]
    fn commit(&self) -> &str {
        &self.record.commit
    }

    /// Whether the head is the working tree's files over the commit.
    #[getter]
    const fn working(&self) -> bool {
        self.record.working
    }

    /// Each path that differs between the base and the head, in the order of the paths.
    #[getter]
    fn changed(&self) -> Vec<String> {
        self.record.changed.clone()
    }

    /// Each path of `changed` at which the head's answer read bytes, with
    /// the SHA-256 of those bytes, its 32 bytes; `None` where the record
    /// gives none.
    #[getter]
    fn digests(&self) -> Option<BTreeMap<&str, &[u8]>> {
        self.record.digests.as_ref().map(|digests| {
            digests
                .iter()
                .map(|(path, digest)| (path.as_str(), digest.as_slice()))
                .collect()
        })
    }

    /// The test files that the decision chose among, in the order of their
    /// paths; `None` where the record does not say.
    #[getter]
    fn suite(&self) -> Option<Vec<String>> {
        self.record.suite.clone()
    }

    /// The paths of the test files that the change owes, in their order,
    /// where the decision is narrowed; `None` where it is everything.
    #[getter]
    fn tests(&self) -> Option<Vec<String>> {
        match &self.record.decided {
            Decided::Narrowed(tests) => Some(tests.iter().map(|test| test.path.clone()).collect()),
            Decided::Everything { .. } => None,
        }
    }

    /// Each ground on which the decision could not be narrowed, as its word
    /// and the paths that it is about, in the order of their words and then
    /// of what they say; none where the decision is narrowed.
    #[getter]
    fn grounds(&self) -> Vec<(&'static str, Vec<String>)> {
        match &self.record.decided {
            Decided::Narrowed(_) => Vec::new(),
            Decided::Everything { grounds, .. } => grounds
                .iter()
                .map(|ground| (ground.by.name(), ground.paths.clone()))
                .collect(),
        }
    }
}

/// Returns the decision that `line` holds, read by the one reader of the
/// record, `formats`' `Decision::read`.
///
/// # Errors
///
/// A `ValueError` whose one argument is the reader's sentence, which says
/// what the line is and what to give instead, where it holds no decision
/// that this build reads.
pub fn decision(line: &str) -> PyResult<Decision> {
    formats::Decision::read(line)
        .map(|record| Decision { record })
        .map_err(|refused| PyValueError::new_err(refused.to_string()))
}
